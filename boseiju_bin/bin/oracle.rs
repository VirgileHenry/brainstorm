//! One corpus pass, one JSON file, every number the harness reports.
//!
//! Usage: `oracle [--out <path>] [--pretty] [--quiet]`
//!
//! This replaces six binaries that each made their own full pass over the
//! corpus. They asked three distinct questions between them and answered each
//! one two or three times:
//!
//! ```text
//! most_required_tokens    lex, whole text, per card            4s
//! parse_frontier          lex + parse, whole text, per card  158s
//! card_count              parse_card: layout + whole text    177s
//! card_coverage           parse_card again, staged table     180s
//! ability_count           lex + parse, per ability           188s
//! most_required_nodes     lex + parse per ability again      190s
//! ```
//!
//! `boseiju_parser::parse_card` is `preprocess -> lex -> parse_ability_tree`
//! plus the layout checks (see `card/layout/normal.rs`), which is the same call
//! `parse_frontier` makes -- so the whole-text parse was computed three times
//! per iteration and the per-ability parse twice. The harness paid about 15
//! minutes an iteration for it, the gate another 3, and `check.sh` 9 per call.
//!
//! Here each card is run once:
//!
//! - **the layout**, by cloning the card with `oracle_text = None` and sending
//!   that through `parse_card`. The layout checks (uuid, legalities, colors,
//!   mana cost, type line, layout kind) do not look at the Oracle text, so this
//!   reproduces the coverage ladder exactly without parsing the text a second
//!   time. A card is fully parsed iff its layout parses and its whole text
//!   parses, which is what `parse_card` means by `Ok`.
//! - **the whole text**, once: the card verdict, the frontier, and the word the
//!   lexer could not match.
//! - **each ability**, once: the ability count and the blocked-node groups.
//!
//! Everything else is a view. The per-card records go into the JSON and the
//! harness reads the three numbers, the coverage table and the node list out of
//! it with `jq` (`dev/harness/jq/`), so a new breakdown costs a query rather
//! than a 3-minute corpus pass.
//!
//! The one aggregate computed here rather than in `jq` is the missing-token
//! list: classifying a word as the blocked card's own name, another card's
//! name, or a real vocabulary gap is only answerable against every name in the
//! corpus, which is not a per-card fact.

use indicatif::ParallelProgressIterator;
use rayon::prelude::*;
use std::collections::HashMap;
use std::collections::HashSet;

/* ---------------------------------------------------------------- the shape */

/// What the pipeline did, as JSON. The mirror of `Outcome::render`.
///
/// `kind` is the discriminant every view switches on. The other fields are the
/// ones that kind carries, and are omitted otherwise, so a consumer that only
/// looks at `kind` never has to think about them.
#[derive(serde::Serialize)]
struct OutcomeJson {
    /// `none` | `ok` | `lex` | `parse` | `rule` | `table`
    kind: &'static str,
    /// Character the pipeline gave up at, for `lex` and `parse`.
    #[serde(skip_serializing_if = "Option::is_none")]
    at: Option<usize>,
    /// The run of words the lexer could not match, for `lex`.
    #[serde(skip_serializing_if = "Option::is_none")]
    words: Option<String>,
    /// The node the parse was sitting on, short form, for `parse`. This is the
    /// group the node list counts by.
    #[serde(skip_serializing_if = "Option::is_none")]
    group: Option<String>,
    /// The reduction's own message, for `rule`.
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<&'static str>,
}

impl OutcomeJson {
    /// A card with no Oracle text: nothing to parse, neither pass nor fail.
    fn none() -> Self {
        Self {
            kind: "none",
            at: None,
            words: None,
            group: None,
            message: None,
        }
    }

    fn of(outcome: &boseiju_bin::Outcome) -> Self {
        let mut json = Self::none();
        match outcome {
            boseiju_bin::Outcome::Parsed => json.kind = "ok",
            boseiju_bin::Outcome::NoToken { at, words } => {
                json.kind = "lex";
                json.at = Some(*at);
                json.words = Some(words.clone());
            }
            boseiju_bin::Outcome::NoRule { at, token } => {
                json.kind = "parse";
                json.at = Some(*at);
                json.group = Some(boseiju_bin::short_group_name(token).to_string());
            }
            boseiju_bin::Outcome::ReductionFailed { message } => {
                json.kind = "rule";
                json.message = Some(message);
            }
            boseiju_bin::Outcome::BadTable => json.kind = "table",
        }
        json
    }
}

#[derive(serde::Serialize)]
struct AbilityJson {
    /// Character this ability starts at in the card's preprocessed text.
    offset: usize,
    /// Characters of preprocessed text. The node list sorts its examples by
    /// this: a short ability is one a single rule can finish.
    length: usize,
    /// The preprocessed text of this one ability -- lowercased, the card's own
    /// name as `~`, reminder text stripped. What the parser saw, and what
    /// `outcome.at` indexes.
    text: String,
    /// The sequence of node ids these tokens reduce to, hashed. Two abilities
    /// with the same signature say the same thing about different nouns, so a
    /// view showing examples prints one of them and not six.
    ///
    /// A string because JSON numbers are doubles and this is a `u64`: `jq`
    /// would round it and collapse distinct wordings into one.
    signature: String,
    outcome: OutcomeJson,
}

#[derive(serde::Serialize)]
struct LegalJson {
    /// `legal` or `restricted`, which is what the coverage categories mean by
    /// "legal in this format".
    standard: bool,
    commander: bool,
}

#[derive(serde::Serialize)]
struct CardJson {
    name: String,
    set: String,
    rarity: String,
    /// Scryfall's layout, which is also the first thing the parser switches on:
    /// only `normal` and `token` are implemented, so this is the breakdown of
    /// the 1152 cards whose `layout_error` is `UnknownLayout`.
    layout: String,
    legal: LegalJson,
    /// How far up the coverage ladder this card got:
    /// `failed` (the JSON or the layout), `json` (the lexer stopped it),
    /// `lexed` (no rule covered it), `parsed` (end to end).
    stage: &'static str,
    /// Which layout check failed, for `stage: "failed"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    layout_error: Option<&'static str>,
    /// Characters of preprocessed Oracle text.
    length: usize,
    /// How far into that text the pipeline got. Summed over the corpus this is
    /// the parse frontier; see the module docs of the old `parse_frontier`.
    frontier: usize,
    /// The whole text at once, which is how `parse_card` judges a card.
    whole: OutcomeJson,
    /// One per ability, in order. Empty for a card with no Oracle text.
    abilities: Vec<AbilityJson>,
}

#[derive(serde::Serialize)]
struct TokenJson {
    /// The word, as the lexer reported it: punctuation still attached.
    word: String,
    /// Cards this word blocks.
    cards: usize,
    /// `own_name` | `other_card_name` | `vocabulary`
    classification: &'static str,
    /// Where the fix goes, in the same words `AGENT.md` uses.
    fix: &'static str,
    examples: Vec<ExampleJson>,
}

#[derive(serde::Serialize)]
struct ExampleJson {
    name: String,
    oracle_text: String,
}

#[derive(serde::Serialize)]
struct TotalsJson {
    cards: usize,
    cards_with_text: usize,
    cards_parsed: usize,
    abilities: usize,
    abilities_parsed: usize,
    /// Abilities that lexed and then had no rule to parse them: the
    /// denominator the node list's group counts are a share of.
    abilities_blocked: usize,
    frontier: usize,
}

#[derive(serde::Serialize)]
struct OracleJson {
    /// Bumped when a field changes meaning, so a view can refuse a file it
    /// does not understand instead of quietly reading the wrong number.
    schema: u32,
    /// Set when a flag left part of the pass out, so a report that cannot
    /// answer every question says so instead of answering zero. The views in
    /// dev/harness/jq refuse a report with this field set.
    #[serde(skip_serializing_if = "Option::is_none")]
    partial: Option<&'static str>,
    totals: TotalsJson,
    missing_tokens: Vec<TokenJson>,
    cards: Vec<CardJson>,
}

/* ------------------------------------------------------------------ the run */

fn main() {
    let options = parse_args();

    let cards = mtg_cardbase::AllCardsIter::hexxed_v1_cards();
    let cards_vec: Vec<_> = cards.iter().collect();

    /* Every word of every card name, lowercased, plus the whole name. Built
     * once and shared: the missing-token classification asks "is this word part
     * of some card's name", which is only answerable against the whole corpus. */
    let name_words: HashSet<String> = cards_vec
        .iter()
        .flat_map(|card| name_parts(card.name.as_str()))
        .collect();

    let bar = if options.quiet {
        indicatif::ProgressBar::hidden()
    } else {
        let style = indicatif::ProgressStyle::with_template(
            "[{bar:40.yellow/white}] {pos:>6}/{len:6} ({percent}%) {elapsed_precise}",
        )
        .unwrap()
        .progress_chars("─● ");
        let bar = indicatif::ProgressBar::new(cards_vec.len() as u64);
        bar.set_style(style);
        bar
    };

    let records: Vec<CardJson> = cards_vec
        .par_iter()
        .progress_with(bar.clone())
        .map(|card| run_card(card, options.whole_only))
        .collect();
    bar.finish_and_clear();

    if options.verify {
        verify(&cards_vec, &records);
    }

    let totals = totals(&records);
    let missing_tokens = missing_tokens(&cards_vec, &records, &name_words);

    let report = OracleJson {
        schema: SCHEMA,
        partial: options.whole_only.then_some("whole-only: the per-ability pass was skipped"),
        totals,
        missing_tokens,
        cards: records,
    };

    write(&report, &options);
}

/// The schema version written into every report.
const SCHEMA: u32 = 1;

/// Examples kept per missing word. The old binary printed five.
const KEPT_EXAMPLES: usize = 5;

/// Everything one card has to say, from one run of the pipeline.
fn run_card(card: &mtg_cardbase::Card, whole_only: bool) -> CardJson {
    let legal = LegalJson {
        standard: legal(&card.legalities.standard),
        commander: legal(&card.legalities.commander),
    };

    /* The layout, without the text.
     *
     * `parse_card` is the definition of "this card parses" and it has to stay
     * the definition -- it is the gate's ratchet. But it parses the Oracle text
     * on the way, which is the expensive half and which we are about to do
     * ourselves. None of the layout checks read `oracle_text`, so running them
     * on a copy with the text removed asks exactly the layout question and
     * nothing else, with no API to add to the agent-editable parser. */
    let mut layout_probe = (*card).clone();
    layout_probe.oracle_text = None;
    let layout_error = layout_error(&layout_probe);

    let Some(oracle_text) = card.oracle_text.as_ref() else {
        /* No text to parse: this card is as parsed as it will ever be, which is
         * how `parse_card` scores it. */
        return CardJson {
            name: card.name.clone(),
            set: card.set.clone(),
            rarity: card.rarity.clone(),
            layout: card.layout.clone(),
            legal,
            stage: if layout_error.is_some() { "failed" } else { "parsed" },
            layout_error,
            length: 0,
            frontier: 0,
            whole: OutcomeJson::none(),
            abilities: Vec::new(),
        };
    };

    let preprocessed = boseiju_lexer::preprocess(card.name.as_str(), oracle_text);
    let length = preprocessed.chars().count();

    /* The whole text at once. This is the parse `parse_card` would have made. */
    let whole = boseiju_bin::Outcome::of_preprocessed(&preprocessed);

    /* How far it got, the way `parse_frontier` scored it: a parsed card gets
     * the whole length so it always outranks one that merely got far, a lexer
     * or parser stop gets the character it stopped at, and a failed reduction
     * or an unusable table gets nothing -- those mean the grammar matched and
     * the rebuild failed, which is a different problem. */
    let frontier = match &whole {
        boseiju_bin::Outcome::Parsed => length,
        boseiju_bin::Outcome::NoToken { at, .. } => *at,
        boseiju_bin::Outcome::NoRule { at, .. } => *at,
        boseiju_bin::Outcome::ReductionFailed { .. } => 0,
        boseiju_bin::Outcome::BadTable => 0,
    };

    /* Then each ability on its own. Not derivable from the whole-text run:
     * `parse_ability_tree` takes the abilities together and needs a rule to
     * join them, so a card whose every ability parses can still fail as a
     * whole, and the per-ability answer is the finer signal the loop watches. */
    let abilities = if whole_only { Vec::new() } else { boseiju_bin::abilities(&preprocessed) }
        .into_iter()
        .map(|ability| {
            let (outcome, signature) = match boseiju_lexer::lex(&ability.text) {
                Ok(tokens) => (
                    boseiju_bin::Outcome::of_tokens(&tokens),
                    boseiju_bin::wording_signature(&tokens),
                ),
                Err(boseiju_lexer::LexerError::NoTokenMatch { start, tokens, .. }) => (
                    boseiju_bin::Outcome::NoToken {
                        at: start,
                        words: tokens,
                    },
                    0,
                ),
            };
            AbilityJson {
                offset: ability.offset,
                length: ability.text.chars().count(),
                text: ability.text,
                signature: format!("{signature:016x}"),
                outcome: OutcomeJson::of(&outcome),
            }
        })
        .collect();

    /* The coverage ladder, exactly as `card_coverage` built it: a bad layout
     * never reaches the text, a lexer stop counts as JSON parsed, and anything
     * the parser rejected counts as lexed. */
    let stage = match (&layout_error, &whole) {
        (Some(_), _) => "failed",
        (None, boseiju_bin::Outcome::NoToken { .. }) => "json",
        (None, boseiju_bin::Outcome::Parsed) => "parsed",
        (None, _) => "lexed",
    };

    CardJson {
        name: card.name.clone(),
        set: card.set.clone(),
        rarity: card.rarity.clone(),
        layout: card.layout.clone(),
        legal,
        stage,
        layout_error,
        length,
        frontier,
        whole: OutcomeJson::of(&whole),
        abilities,
    }
}

/// Which layout check this card fails, if any.
///
/// Only the arms that cannot involve the Oracle text are reachable here, since
/// the card handed in has none: a `LexerError` or `ParserError` out of
/// `parse_card` would mean a layout parser reads the text after all, and the
/// stage ladder above would be wrong about it. Name them anyway rather than
/// collapsing them into the others -- if that ever changes, the field says so
/// instead of a count quietly shifting.
fn layout_error(without_text: &mtg_cardbase::Card) -> Option<&'static str> {
    use boseiju_parser::CardParseError;
    use boseiju_parser::LayoutParseError;

    match boseiju_parser::parse_card(without_text) {
        Ok(_) => None,
        Err(CardParseError::InvalidJson(_)) => Some("InvalidJson"),
        Err(CardParseError::InvalidLayout(error)) => Some(match error {
            LayoutParseError::InvalidColors(_) => "InvalidColors",
            LayoutParseError::InvalidManaCost { .. } => "InvalidManaCost",
            LayoutParseError::InvalidTypeLine { .. } => "InvalidTypeLine",
            LayoutParseError::UnknownLayout { .. } => "UnknownLayout",
            LayoutParseError::LexerError(_) => "LexerError",
            LayoutParseError::ParserError(_) => "ParserError",
        }),
    }
}

/// `legal` or `restricted`, which is what the coverage categories count.
fn legal(legality: &str) -> bool {
    legality == "legal" || legality == "restricted"
}

fn totals(records: &[CardJson]) -> TotalsJson {
    let mut totals = TotalsJson {
        cards: records.len(),
        cards_with_text: 0,
        cards_parsed: 0,
        abilities: 0,
        abilities_parsed: 0,
        abilities_blocked: 0,
        frontier: 0,
    };

    for card in records {
        if card.whole.kind != "none" {
            totals.cards_with_text += 1;
        }
        if card.stage == "parsed" {
            totals.cards_parsed += 1;
        }
        totals.frontier += card.frontier;
        totals.abilities += card.abilities.len();
        for ability in &card.abilities {
            match ability.outcome.kind {
                "ok" => totals.abilities_parsed += 1,
                "parse" => totals.abilities_blocked += 1,
                _ => {}
            }
        }
    }

    totals
}

/// Check the reconstruction against `parse_card` itself, card by card.
///
/// A second full pass, which is the thing this binary exists to avoid -- so it
/// is behind a flag and run by hand, not by the harness. Prints every
/// disagreement to stderr and exits non-zero if there is one.
fn verify(cards: &[&mtg_cardbase::Card], records: &[CardJson]) {
    let disagreements: Vec<String> = cards
        .par_iter()
        .zip(records.par_iter())
        .filter_map(|(card, record)| {
            let truth = boseiju_parser::parse_card(card).is_ok();
            let ours = record.stage == "parsed";
            (truth != ours).then(|| {
                format!(
                    "{:?}: parse_card says {}, the reconstruction says {} (stage {}, whole {})",
                    card.name,
                    if truth { "parsed" } else { "failed" },
                    if ours { "parsed" } else { "failed" },
                    record.stage,
                    record.whole.kind,
                )
            })
        })
        .collect();

    if disagreements.is_empty() {
        eprintln!("verify: the reconstruction agrees with parse_card on all {} cards", cards.len());
        return;
    }

    eprintln!("verify: {} cards disagree with parse_card:", disagreements.len());
    for line in disagreements.iter().take(40) {
        eprintln!("  {line}");
    }
    if disagreements.len() > 40 {
        eprintln!("  ... and {} more", disagreements.len() - 40);
    }
    std::process::exit(1);
}

/* ------------------------------------------------------- the missing tokens */

/// The words the lexer could not match, by how many cards each one blocks.
///
/// Every word is reported, with no `--min-cards` floor: the floor was there to
/// keep the tail out of the worker's prompt, and that is now the view's job --
/// `jq` can take the first N of these and the file can still answer "how many
/// words fail at all".
fn missing_tokens(
    cards: &[&mtg_cardbase::Card],
    records: &[CardJson],
    name_words: &HashSet<String>,
) -> Vec<TokenJson> {
    #[derive(Default)]
    struct Tally {
        count: usize,
        /// (card name, raw Oracle text) of the cards this word blocks. The raw
        /// text, not the preprocessed one: deciding whether the word is the
        /// card's own name is a question about what `preprocess` failed to do.
        as_in: Vec<(String, String)>,
    }

    let mut tally: HashMap<String, Tally> = HashMap::new();

    for (card, record) in cards.iter().zip(records) {
        if record.whole.kind != "lex" {
            continue;
        }
        let Some(words) = record.whole.words.as_deref() else {
            continue;
        };
        /* The lexer reports the whole run of words it could not match; the
         * first of them is the one with no token. */
        let word = words.split(' ').next().unwrap_or(words).to_string();
        let Some(oracle_text) = card.oracle_text.as_ref() else {
            continue;
        };

        let entry = tally.entry(word).or_default();
        entry.count += 1;
        entry.as_in.push((card.name.clone(), oracle_text.clone()));
    }

    let mut tokens: Vec<TokenJson> = tally
        .into_iter()
        .map(|(word, entry)| {
            let (classification, fix) = classify(&word, &entry.as_in, name_words);
            TokenJson {
                word,
                cards: entry.count,
                classification,
                fix,
                examples: entry
                    .as_in
                    .into_iter()
                    .take(KEPT_EXAMPLES)
                    .map(|(name, oracle_text)| ExampleJson { name, oracle_text })
                    .collect(),
            }
        })
        .collect();

    tokens.sort_by(|a, b| b.cards.cmp(&a.cards).then_with(|| a.word.cmp(&b.word)));
    tokens
}

/// The lowercased words of a card name, plus the whole name.
///
/// Both forms matter: the lexer matches whole multi-word names, and the epithet
/// map exists because a card's text refers to itself by one word of its own
/// name ("Whenever **Gandalf** enters" on "Gandalf, Friend of the Shire").
fn name_parts(name: &str) -> impl Iterator<Item = String> + '_ {
    let lowered = name.to_lowercase();
    let words: Vec<String> = lowered
        .split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '-')
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect();
    std::iter::once(lowered).chain(words)
}

/// Where this missing word's fix belongs.
///
/// "Is it this card's own name" is decided per blocked card and then by
/// majority, because a word can be both: `gandalf` is the own name of two cards
/// and is also referred to by others. The own-name case is the one that wants
/// `epithets.rs`, so it wins when it is the common case.
///
/// Matching a card name is *not* enough to call a word another card's name.
/// Plenty of ordinary vocabulary is also somebody's name -- `enduring` is a word
/// in a dozen card names and the cards it blocks are about an "enduring story",
/// which is a keyword, not a reference. AGENT.md states the real test: a name
/// belongs in a `named_*.rs` table only if another card's Oracle text can be
/// shown to refer to it, and in practice that text always says "named". So
/// require the word to be a name *and* the blocked cards to be naming something.
fn classify(
    word: &str,
    as_in: &[(String, String)],
    name_words: &HashSet<String>,
) -> (&'static str, &'static str) {
    /* The lexer reports the word with its punctuation attached ("recruit.",
     * "gandalf's"), which no name will ever match. The possessive is stripped
     * too: "gandalf's owner shuffles him" is the same epithet gap as "gandalf". */
    let bare = word.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
    let bare = bare.strip_suffix("'s").unwrap_or(&bare).to_string();

    let own = as_in
        .iter()
        .filter(|(name, _)| name_parts(name).any(|part| part == bare))
        .count();

    if own * 2 >= as_in.len() && own > 0 {
        return (
            "own_name",
            "the card's own name -> boseiju_lexer/src/epithets.rs",
        );
    }

    let naming = as_in
        .iter()
        .filter(|(_, text)| text.to_lowercase().contains("named"))
        .count();

    if name_words.contains(&bare) && naming * 2 >= as_in.len() && naming > 0 {
        (
            "other_card_name",
            "another card's name -> boseiju_lexer/src/token/terminal/named_*.rs",
        )
    } else {
        (
            "vocabulary",
            "a vocabulary gap -> a token arm in intermediate/ or terminal/",
        )
    }
}

/* -------------------------------------------------------------- the writing */

struct Options {
    out: Option<String>,
    pretty: bool,
    quiet: bool,
    /// Run `parse_card` beside the reconstruction and report every card the two
    /// disagree about. The acceptance test for this binary: the layout probe
    /// plus the whole-text parse is *supposed* to be `parse_card` to the card,
    /// and if it ever is not, the gate's ratchet is measuring something else.
    verify: bool,
    /// Skip the per-ability pass. Only for answering "does parsing the
    /// abilities change the whole-text verdicts", which it must not -- it
    /// answered no when this was written, over the whole corpus, to the card
    /// and to the character. The report it writes is marked `partial`, and the
    /// views refuse one, because its ability count is zero rather than unknown.
    whole_only: bool,
}

/// Write the report, atomically when it goes to a file.
///
/// Through a temporary file and a rename: `check.sh`, `gate.sh` and the views
/// all read this path, and a reader that opens it mid-write gets a truncated
/// document rather than an error. A rename is atomic within a directory, so a
/// reader sees either the old report or the new one.
fn write(report: &OracleJson, options: &Options) {
    use std::io::Write;

    let Some(path) = options.out.as_deref() else {
        let stdout = std::io::stdout();
        let mut out = std::io::BufWriter::new(stdout.lock());
        serialize(report, &mut out, options.pretty);
        let _ = out.flush();
        return;
    };

    let temporary = format!("{path}.partial");
    {
        let file = std::fs::File::create(&temporary).unwrap_or_else(|e| {
            eprintln!("oracle: cannot write {temporary}: {e}");
            std::process::exit(1);
        });
        let mut out = std::io::BufWriter::new(file);
        serialize(report, &mut out, options.pretty);
        if let Err(e) = out.flush() {
            eprintln!("oracle: cannot write {temporary}: {e}");
            std::process::exit(1);
        }
    }
    if let Err(e) = std::fs::rename(&temporary, path) {
        eprintln!("oracle: cannot move {temporary} into place at {path}: {e}");
        std::process::exit(1);
    }

    if !options.quiet {
        let totals = &report.totals;
        eprintln!(
            "{}: {} of {} cards, {} of {} abilities, frontier {}",
            path,
            totals.cards_parsed,
            totals.cards,
            totals.abilities_parsed,
            totals.abilities,
            totals.frontier,
        );
    }
}

fn serialize<W: std::io::Write>(report: &OracleJson, out: &mut W, pretty: bool) {
    let result = if pretty {
        serde_json::to_writer_pretty(out, report)
    } else {
        serde_json::to_writer(out, report)
    };
    if let Err(e) = result {
        eprintln!("oracle: cannot serialise the report: {e}");
        std::process::exit(1);
    }
}

fn parse_args() -> Options {
    let mut options = Options {
        out: None,
        pretty: false,
        quiet: false,
        verify: false,
        whole_only: false,
    };
    let mut args = std::env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" | "-o" => {
                options.out = Some(args.next().unwrap_or_else(|| {
                    eprintln!("--out needs a path");
                    exit_with_usage()
                }));
            }
            "--pretty" => options.pretty = true,
            "--verify" => options.verify = true,
            "--whole-only" => options.whole_only = true,
            "--quiet" | "-q" => options.quiet = true,
            "-h" | "--help" => exit_with_usage(),
            other => {
                eprintln!("oracle: unknown argument {other:?}");
                exit_with_usage()
            }
        }
    }

    options
}

fn exit_with_usage() -> ! {
    eprintln!("Usage: oracle [--out <path>] [--pretty] [--quiet] [--verify] [--whole-only]");
    eprintln!();
    eprintln!("One pass over the corpus; every number the harness reports, as JSON.");
    eprintln!("Without --out it goes to stdout. The views that read it are in");
    eprintln!("dev/harness/jq/.");
    std::process::exit(-1);
}
