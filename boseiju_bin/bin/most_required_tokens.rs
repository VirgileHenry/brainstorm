//! Runs the lexer on all the cards, and keep track of the failures.
//! We can then extract which words caused the most failures.
//!
//! Usage: `most_required_tokens [count] [--min-cards N]`
//!
//! `--min-cards` drops every word blocking fewer than N cards. The default is 3,
//! and it is there because the tail of this list is noise that the harness was
//! pasting into every worker prompt: at the point this was written the list held
//! 26 entries, 22 of them card names from one set worth one or two cards each.
//! A worker reading that spends its turns on `gandalf` instead of on the parser.
//!
//! Each entry is also classified. Deciding whether a missing word is a card's
//! own name (an `epithets.rs` gap), another card's name (a `named_*.rs` table
//! entry) or a real vocabulary gap is the first thing AGENT.md asks a worker to
//! do, and the corpus answers it exactly -- so answer it here instead of making
//! every iteration work it out by hand from five oracle texts.

use rayon::prelude::*;
use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::Mutex;

#[derive(Default)]
struct MostRequiredToken {
    count: usize,
    /// (card name, oracle text) of the cards this word blocks.
    as_in: Vec<(String, String)>,
}

const DEFAULT_SHOWN_TOKENS: usize = 50;
const DEFAULT_MIN_CARDS: usize = 3;

/// What a missing word turned out to be, which decides where its fix goes.
enum Classification {
    /// The word is part of the name of the very card it blocks: `preprocess`
    /// should have replaced it with `~` and the epithet map is missing an entry.
    OwnName,
    /// The word names some other card, so the cards blocked by it say things
    /// like "conjure a card named Mox Ruby".
    OtherCardName,
    /// Not a name anywhere in the corpus: a genuine vocabulary gap.
    Vocabulary,
}

impl Classification {
    fn describe(&self) -> &'static str {
        match self {
            Self::OwnName => "the card's own name -> boseiju_lexer/src/epithets.rs",
            Self::OtherCardName => "another card's name -> boseiju_lexer/src/token/terminal/named_*.rs",
            Self::Vocabulary => "a vocabulary gap -> a token arm in intermediate/ or terminal/",
        }
    }
}

fn main() {
    let (shown_tokens, min_cards) = parse_args();

    /* Change to true for hand usage and pretty print */
    let writing_to_console = false;

    let cards = mtg_cardbase::AllCardsIter::hexxed_v1_cards();
    let cards_vec: Vec<_> = cards.iter().collect();

    /* Every word of every card name, lowercased. Built once and shared: the
     * classification below asks "is this word part of some card's name", which
     * is only answerable against the whole corpus. */
    let name_words: HashSet<String> = cards_vec
        .iter()
        .flat_map(|card| name_parts(card.name.as_str()))
        .collect();

    let num_threads = rayon::current_num_threads();
    let chunk_size = cards_vec.len().div_ceil(num_threads);

    let multi = indicatif::MultiProgress::new();
    let template = "Thread {prefix:>2} [{bar:40.yellow/white}] {pos:>6}/{len:6} ({percent}%)";
    let style = indicatif::ProgressStyle::with_template(template)
        .unwrap()
        .progress_chars("─● ");

    let chunks: Vec<_> = cards_vec.chunks(chunk_size).collect();
    let bars: Vec<indicatif::ProgressBar> = chunks
        .iter()
        .enumerate()
        .map(|(i, chunk)| {
            let pb = multi.add(indicatif::ProgressBar::new(chunk.len() as u64));
            pb.set_style(style.clone());
            pb.set_prefix(format!("{i}"));
            pb
        })
        .collect();

    let most_required_tokens: Mutex<HashMap<String, MostRequiredToken>> = Mutex::new(HashMap::new());

    chunks.par_iter().zip(bars.par_iter()).for_each(|(chunk, pb)| {
        let mut local: HashMap<String, MostRequiredToken> = HashMap::new();
        let total = chunk.len();
        let mut last_shown_percentage = 0usize;

        for (i, card) in chunk.iter().enumerate() {
            let progress = (i + 1) * 100 / total;
            if progress != last_shown_percentage {
                pb.set_position(((i + 1) as u64).min(total as u64));
                last_shown_percentage = progress;
            }

            let card_name = card.name.clone();
            let oracle_text = match card.oracle_text.as_ref() {
                Some(text) => text,
                None => continue,
            };
            let preprocessed = boseiju_lexer::preprocess(card_name.as_str(), oracle_text);
            let lexer_error = match boseiju_lexer::lex(&preprocessed) {
                Ok(_) => continue,
                Err(err) => err,
            };
            let token = match lexer_error {
                boseiju_lexer::LexerError::NoTokenMatch { tokens, .. } => match tokens.split(' ').next() {
                    Some(first) => first.to_string(),
                    None => tokens.to_string(),
                },
            };

            let entry = local.entry(token).or_default();
            entry.count += 1;
            entry.as_in.push((card_name, oracle_text.clone()));
        }

        let done_template = "Thread {prefix:>2} [{bar:40.green/white}] {pos:>6}/{len:6} ({percent}%)";
        let style = indicatif::ProgressStyle::with_template(done_template)
            .unwrap()
            .progress_chars("─● ");
        pb.set_style(style);
        pb.finish_with_message("done");

        // Single lock per thread: drain local counts into the shared map.
        let mut shared = most_required_tokens.lock().unwrap();
        for (key, count) in local {
            let entry = shared.entry(key).or_default();
            entry.count += count.count;
            entry.as_in.extend(count.as_in);
        }
    });

    let most_required_tokens = most_required_tokens.into_inner().unwrap();
    let total_groups = most_required_tokens.len();
    let mut most_required_tokens: Vec<_> = most_required_tokens
        .into_iter()
        .filter(|(_, token)| token.count >= min_cards)
        .collect();
    most_required_tokens.sort_by(|(_, a), (_, b)| b.count.cmp(&a.count));

    let underline_on: &str = if writing_to_console { "\x1b[4m" } else { "" };
    let underline_reset: &str = if writing_to_console { "\x1b[24m" } else { "" };

    if most_required_tokens.is_empty() {
        println!();
        println!("No word blocks {min_cards} cards or more: the lexer is not what is holding the corpus back.");
        println!("({total_groups} words fail on fewer cards than that. Re-run with --min-cards 1 to see them,");
        println!("but they are almost all card names worth one or two cards each.)");
        return;
    }

    println!();
    println!(
        "Most required tokens: (showing {} out of {} words blocking at least {} card(s), {} in total)",
        shown_tokens.min(most_required_tokens.len()),
        most_required_tokens.len(),
        min_cards,
        total_groups,
    );
    println!();
    for (token, entry) in most_required_tokens.iter().take(shown_tokens) {
        let class = classify(token, entry, &name_words);
        println!(
            "{underline_on}`{token}`{underline_reset} ({} cards) — {}, as in",
            entry.count,
            class.describe(),
        );
        for (name, as_in) in entry.as_in.iter().take(5) {
            println!(" - {name:?}: {as_in:?}");
        }
        println!();
    }
}

/// The lowercased words of a card name, plus the whole name.
///
/// Both forms matter: the lexer matches whole multi-word names, and the
/// epithet map exists because a card's text refers to itself by one word of its
/// own name ("Whenever **Gandalf** enters" on "Gandalf, Friend of the Shire").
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
fn classify(token: &str, entry: &MostRequiredToken, name_words: &HashSet<String>) -> Classification {
    /* The lexer reports the word with its punctuation attached ("recruit.",
     * "gandalf's"), which no name will ever match. The possessive is stripped
     * too: "gandalf's owner shuffles him" is the same epithet gap as "gandalf". */
    let word = token.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
    let word = word.strip_suffix("'s").unwrap_or(&word).to_string();

    let own = entry
        .as_in
        .iter()
        .filter(|(name, _)| name_parts(name).any(|part| part == word))
        .count();

    if own * 2 >= entry.as_in.len() && own > 0 {
        return Classification::OwnName;
    }

    let naming = entry
        .as_in
        .iter()
        .filter(|(_, text)| text.to_lowercase().contains("named"))
        .count();

    if name_words.contains(&word) && naming * 2 >= entry.as_in.len() && naming > 0 {
        Classification::OtherCardName
    } else {
        Classification::Vocabulary
    }
}

fn parse_args() -> (usize, usize) {
    let mut shown_tokens = DEFAULT_SHOWN_TOKENS;
    let mut min_cards = DEFAULT_MIN_CARDS;
    let mut args = std::env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--min-cards" => {
                let value = args.next().unwrap_or_else(|| {
                    eprintln!("--min-cards needs a number");
                    exit_with_usage()
                });
                min_cards = value.parse().unwrap_or_else(|e| {
                    eprintln!("Invalid --min-cards value: {e}");
                    exit_with_usage()
                });
            }
            other => {
                shown_tokens = other.parse().unwrap_or_else(|e| {
                    eprintln!("Invalid number of tokens to show: {e}");
                    exit_with_usage()
                });
            }
        }
    }

    (shown_tokens, min_cards.max(1))
}

fn exit_with_usage() -> ! {
    eprintln!("Usage: most_required_tokens [number of shown tokens (defaults to 50)] [--min-cards N (defaults to 3)]");
    std::process::exit(-1);
}
