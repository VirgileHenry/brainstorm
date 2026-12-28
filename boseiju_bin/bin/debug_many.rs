//! Run many cards through preprocess + lex + parse, one line of verdict each.
//!
//! `debug` answers "what happens to this one card", in full, with the tree. This
//! answers "what happens to these forty", in one line each, because that is the
//! question a session actually has: it writes one rule and then wants to know
//! which of the wordings it was aiming at moved.
//!
//! It exists because that question used to cost one turn per card. Iteration 63
//! spent 19 of its 80 turns on separate `cargo run --bin debug` calls and
//! iteration 64 spent 12, and both were killed at the ceiling mid-change.
//!
//! ```text
//! debug_many --group Dot [N]        the N shortest corpus cards failing on that
//!                                   token (default 20), with their text. Picks
//!                                   them out of the last corpus pass's report
//!                                   when there is one, then re-runs each.
//! debug_many --file <path>          one "<name><TAB><oracle text>" per line;
//!                                   "-" reads stdin
//! debug_many "<name>" "<text>" …    pairs on the command line
//! ```
//!
//! Options: `--text` to print the oracle text in `--file` mode too, `--failing`
//! to print only the cards that do not parse.
//!
//! Each line is one of:
//!
//! ```text
//! ok                                parsed end to end
//! lex   @<char> "<words>"           the lexer found no token here
//! parse @<char> <TokenName>         no rule covers the token at this position
//! rule  <message>                   a rule matched and its reduction failed
//! table                             an ambiguous or invalid Earley table
//! ```
//!
//! `parse @<char> <TokenName>` is the same attribution the node list in
//! dev/state/missing_nodes.txt groups by, so a card listed under a group there
//! reads the same here.

use boseiju_bin::Outcome;
use rayon::prelude::*;

const DEFAULT_GROUP_CARDS: usize = 20;

/// Every ability of one card, each with its own verdict.
///
/// Per ability because the error lists are counted per ability, and a session
/// comparing the two needs them to agree. It is also the more useful answer:
/// `parse_ability_tree` takes a card's whole text at once, so a card with four
/// abilities reports one failure and says nothing about the other three, and
/// "this card still fails" is not the same information as "this card's third
/// ability still fails".
struct CardReport {
    name: String,
    /// The whole card, as the gate and `card_count` judge it.
    whole: Outcome,
    /// One per ability, in order: its preprocessed text and its verdict.
    abilities: Vec<(String, Outcome)>,
}

impl CardReport {
    fn of(name: &str, oracle_text: &str) -> Self {
        let preprocessed = boseiju_lexer::preprocess(name, oracle_text);
        let abilities = boseiju_bin::abilities(&preprocessed)
            .into_iter()
            .map(|ability| {
                let outcome = Outcome::of_preprocessed(&ability.text);
                (ability.text, outcome)
            })
            .collect();

        CardReport {
            name: name.to_string(),
            whole: Outcome::of_preprocessed(&preprocessed),
            abilities,
        }
    }

    /// How many of this card's abilities parse.
    fn parsed_abilities(&self) -> usize {
        self.abilities.iter().filter(|(_, outcome)| outcome.parsed()).count()
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    let show_text = args.contains(&"--text");
    let failing_only = args.contains(&"--failing");
    let positional: Vec<&str> = args
        .iter()
        .copied()
        .filter(|arg| *arg != "--text" && *arg != "--failing")
        .collect();

    let (cards, show_text) = match positional.as_slice() {
        ["--group", token, rest @ ..] => {
            let wanted = match rest {
                [] => DEFAULT_GROUP_CARDS,
                [count] => match count.parse() {
                    Ok(count) => count,
                    Err(e) => {
                        eprintln!("Invalid card count: {e}");
                        exit_with_usage()
                    }
                },
                _ => exit_with_usage(),
            };
            /* The text is the point in this mode: the question is which wording
             * is failing, and a list of names does not answer it. */
            (group_cards(token, wanted), true)
        }
        ["--file", path] => (read_pairs(path), show_text),
        [] => exit_with_usage(),
        pairs if pairs.len() % 2 == 0 => (
            pairs
                .chunks(2)
                .map(|pair| (pair[0].to_string(), pair[1].to_string()))
                .collect(),
            show_text,
        ),
        _ => {
            eprintln!("Cards are given as \"<name>\" \"<oracle text>\" pairs, so there must be an even number of them.");
            exit_with_usage()
        }
    };

    if cards.is_empty() {
        println!("No cards to run.");
        return;
    }

    /* Parsing is the slow part and the cards are independent, so do it up front
     * in parallel and print in order afterwards: interleaved output from a
     * parallel loop is unreadable, and the input order is meaningful -- it is
     * the order the caller listed the wordings it cares about. */
    let reports: Vec<CardReport> = cards
        .par_iter()
        .map(|(name, text)| CardReport::of(name, text))
        .collect();

    let cards_parsed = reports.iter().filter(|report| report.whole.parsed()).count();
    let abilities_parsed: usize = reports.iter().map(CardReport::parsed_abilities).sum();
    let abilities_total: usize = reports.iter().map(|report| report.abilities.len()).sum();

    for report in &reports {
        if failing_only && report.whole.parsed() {
            continue;
        }
        println!("{} {}", report.whole.render(), report.name);

        /* A single-ability card says the same thing twice if we print both, and
         * most cards given on the command line are single-ability. */
        let per_ability = report.abilities.len() > 1;
        if per_ability || show_text {
            for (text, outcome) in &report.abilities {
                if per_ability {
                    println!("  {} {text:?}", outcome.render());
                } else {
                    println!("{:>29}{text:?}", "");
                }
            }
        }
    }

    println!();
    println!("{cards_parsed}/{} cards, {abilities_parsed}/{abilities_total} abilities parsed", reports.len());
}

/// The `wanted` shortest cards with an ability that dies on `token`.
///
/// Shortest first on purpose. The node list prints the first few cards it
/// happened to see, which for a big group means cards with four abilities each
/// that need ten rules between them. A one-line card that fails on the same
/// token is the one a single rule can actually fix.
///
/// The candidates come from the last corpus pass's report when there is one, so
/// this costs a second instead of three minutes. Only the *selection* comes from
/// there: every card it names is re-run below, so the verdicts printed are this
/// build's, not the report's. A report written before your change can therefore
/// miss a card your change moved into the group -- which is why the fallback
/// exists, and why the one it loaded is named on stderr.
fn group_cards(token: &str, wanted: usize) -> Vec<(String, String)> {
    let cards = mtg_cardbase::AllCardsIter::hexxed_v1_cards();
    let cards_vec: Vec<_> = cards.iter().collect();

    if let Some(names) = group_from_report(token, wanted) {
        let wanted_names: std::collections::HashSet<&str> =
            names.iter().map(String::as_str).collect();
        let mut found: Vec<(usize, String, String)> = cards_vec
            .iter()
            .filter(|card| wanted_names.contains(card.name.as_str()))
            .filter_map(|card| {
                let oracle_text = card.oracle_text.as_ref()?;
                let preprocessed = boseiju_lexer::preprocess(card.name.as_str(), oracle_text);
                Some((
                    preprocessed.chars().count(),
                    card.name.clone(),
                    oracle_text.clone(),
                ))
            })
            .collect();
        found.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        return found
            .into_iter()
            .take(wanted)
            .map(|(_, name, text)| (name, text))
            .collect();
    }

    let mut failing: Vec<(usize, String, String)> = cards_vec
        .par_iter()
        .filter_map(|card| {
            let oracle_text = card.oracle_text.as_ref()?;
            /* Matched per ability, the way the node list counts it, so a card
             * listed under a group there is found by the same name here. */
            let preprocessed = boseiju_lexer::preprocess(card.name.as_str(), oracle_text);
            let hit = boseiju_bin::abilities(&preprocessed).into_iter().any(|ability| {
                match Outcome::of_preprocessed(&ability.text).group() {
                    Some(group) => boseiju_bin::short_group_name(group).eq_ignore_ascii_case(token),
                    None => false,
                }
            });
            hit.then(|| (preprocessed.chars().count(), card.name.clone(), oracle_text.clone()))
        })
        .collect();

    failing.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    if failing.is_empty() {
        eprintln!("No card fails on `{token}`. Check the spelling against the node list: it is a");
        eprintln!("ParserNode name such as `Dot`, `Comma`, `Be` or `PlayerActive`, not a rule name.");
    } else {
        eprintln!(
            "{} cards fail on `{token}`; showing the {} shortest.",
            failing.len(),
            wanted.min(failing.len()),
        );
    }

    failing
        .into_iter()
        .take(wanted)
        .map(|(_, name, text)| (name, text))
        .collect()
}

/// The names of the cards the last corpus pass put in this group.
///
/// `check.sh` leaves its report in $TMPDIR and the harness leaves one in
/// dev/state; the first is this build's and the second is the tree's as the
/// session started, so they are tried in that order. `None` if neither is
/// there, which sends the caller back to a full corpus pass.
fn group_from_report(token: &str, wanted: usize) -> Option<Vec<String>> {
    let temporary = std::env::var("TMPDIR").unwrap_or_else(|_| "/tmp".to_string());
    let candidates = [
        format!("{temporary}/boseiju_oracle.json"),
        "dev/state/oracle.json".to_string(),
    ];

    for path in candidates {
        let Ok(raw) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(report) = serde_json::from_str::<serde_json::Value>(&raw) else {
            eprintln!("{path} is not readable JSON, ignoring it.");
            continue;
        };

        let names: Vec<String> = report["cards"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default()
            .iter()
            .filter(|card| {
                card["abilities"]
                    .as_array()
                    .map(Vec::as_slice)
                    .unwrap_or_default()
                    .iter()
                    .any(|ability| {
                        ability["outcome"]["group"]
                            .as_str()
                            .is_some_and(|group| group.eq_ignore_ascii_case(token))
                    })
            })
            .filter_map(|card| Some(card["name"].as_str()?.to_string()))
            .collect();

        if names.is_empty() {
            eprintln!("No card fails on `{token}` in {path}. Check the spelling against the node");
            eprintln!("list: it is a ParserNode name such as `Dot`, `Where` or `Creature`, not a");
            eprintln!("rule name. (Delete that file to force a fresh corpus pass instead.)");
        } else {
            eprintln!(
                "{} cards fail on `{token}` in {path}; showing the {} shortest, re-run against this build.",
                names.len(),
                wanted.min(names.len()),
            );
        }
        return Some(names);
    }

    None
}

/// One `<name><TAB><oracle text>` per line. `-` reads stdin.
///
/// Tab-separated rather than anything cleverer because oracle text is full of
/// commas, colons, quotes and braces, and a session writing this file by hand
/// should not have to think about escaping. A literal newline in the text is
/// written `\n`, the same way the corpus writes it.
fn read_pairs(path: &str) -> Vec<(String, String)> {
    use std::io::Read;

    let mut raw = String::new();
    if path == "-" {
        if let Err(e) = std::io::stdin().read_to_string(&mut raw) {
            eprintln!("Could not read stdin: {e}");
            std::process::exit(-1);
        }
    } else {
        match std::fs::read_to_string(path) {
            Ok(contents) => raw = contents,
            Err(e) => {
                eprintln!("Could not read {path}: {e}");
                std::process::exit(-1);
            }
        }
    }

    let mut pairs = Vec::new();
    for (number, line) in raw.lines().enumerate() {
        let line = line.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match line.split_once('\t') {
            Some((name, text)) => pairs.push((name.trim().to_string(), text.replace("\\n", "\n"))),
            None => {
                eprintln!("{path}:{}: no tab on this line, skipping it: {line:?}", number + 1);
            }
        }
    }
    pairs
}

fn exit_with_usage() -> ! {
    eprintln!("Usage:");
    eprintln!("  debug_many --group <TokenName> [count]   the shortest corpus cards failing there");
    eprintln!("  debug_many --file <path>                 \"<name>\\t<oracle text>\" per line, - for stdin");
    eprintln!("  debug_many \"<name>\" \"<text>\" ...          pairs on the command line");
    eprintln!();
    eprintln!("  --text      print the preprocessed text under each card");
    eprintln!("  --failing   print only the cards that do not parse");
    std::process::exit(-1);
}
