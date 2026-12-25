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
//!                                   token (default 20), with their text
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
//! `parse @<char> <TokenName>` is the same attribution `most_required_nodes`
//! groups by, so a card listed under a group there reads the same here.

use rayon::prelude::*;

const DEFAULT_GROUP_CARDS: usize = 20;

/// How far one card got, in the terms the error lists use.
enum Outcome {
    Parsed,
    /// The lexer matched nothing at this character, for this run of words.
    NoToken { at: usize, words: String },
    /// No rule covers the token at this character. `token` is the group name.
    NoRule { at: usize, token: &'static str },
    /// A rule matched and its reduction returned Err, which fails the whole card.
    ReductionFailed { message: &'static str },
    /// Ambiguous completions, or a table the parser could not read.
    BadTable,
}

impl Outcome {
    fn of(card_name: &str, oracle_text: &str) -> (Self, String) {
        let preprocessed = boseiju_lexer::preprocess(card_name, oracle_text);

        let tokens = match boseiju_lexer::lex(&preprocessed) {
            Ok(tokens) => tokens,
            Err(boseiju_lexer::LexerError::NoTokenMatch { start, tokens, .. }) => {
                return (Self::NoToken { at: start, words: tokens }, preprocessed);
            }
        };

        let outcome = match boseiju_parser::parse_ability_tree(&tokens) {
            Ok(_) => Self::Parsed,
            Err(boseiju_parser::ParserError::UnexpectedToken { found, .. }) => Self::NoRule {
                at: found.position,
                token: found.name,
            },
            Err(boseiju_parser::ParserError::FailedToApplyRule { merge_error, .. }) => {
                Self::ReductionFailed { message: merge_error }
            }
            Err(boseiju_parser::ParserError::InvalidEarleyTable) => Self::BadTable,
            Err(boseiju_parser::ParserError::AmbiguousCandidates) => Self::BadTable,
        };

        (outcome, preprocessed)
    }

    fn parsed(&self) -> bool {
        matches!(self, Self::Parsed)
    }

    /// The fixed-width left column, so a column of these reads as a column.
    fn render(&self) -> String {
        match self {
            Self::Parsed => "ok                        ".to_string(),
            Self::NoToken { at, words } => {
                let words: String = words.chars().take(24).collect();
                format!("lex   @{at:<4} {:<18}", format!("{words:?}"))
            }
            Self::NoRule { at, token } => format!("parse @{at:<4} {token:<18}"),
            Self::ReductionFailed { message } => format!("rule  {message:<24}"),
            Self::BadTable => "table                     ".to_string(),
        }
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
    let results: Vec<_> = cards
        .par_iter()
        .map(|(name, text)| {
            let (outcome, preprocessed) = Outcome::of(name, text);
            (name, text, outcome, preprocessed)
        })
        .collect();

    let parsed = results.iter().filter(|(_, _, outcome, _)| outcome.parsed()).count();

    for (name, text, outcome, preprocessed) in &results {
        if failing_only && outcome.parsed() {
            continue;
        }
        println!("{} {name}", outcome.render());
        if show_text {
            /* The preprocessed form, not the raw text: the positions above are
             * characters into *this* string, and "~" for the card's own name is
             * where half the confusing dumps come from. */
            println!("{:>27}{preprocessed:?}", "");
            if preprocessed != *text {
                println!("{:>27}(raw: {text:?})", "");
            }
        }
    }

    println!();
    println!("{parsed}/{} parsed", results.len());
}

/// The `wanted` shortest corpus cards whose parse dies on `token`.
///
/// Shortest first on purpose. `most_required_nodes` prints the first five cards
/// it happened to see, which for a big group means five cards with four
/// abilities each that need ten rules between them. A one-line card that fails
/// on the same token is the one a single rule can actually fix.
fn group_cards(token: &str, wanted: usize) -> Vec<(String, String)> {
    let cards = mtg_cardbase::AllCardsIter::hexxed_v1_cards();
    let cards_vec: Vec<_> = cards.iter().collect();

    let mut failing: Vec<(usize, String, String)> = cards_vec
        .par_iter()
        .filter_map(|card| {
            let oracle_text = card.oracle_text.as_ref()?;
            let (outcome, preprocessed) = Outcome::of(card.name.as_str(), oracle_text);
            match outcome {
                Outcome::NoRule { token: found, .. } if found.eq_ignore_ascii_case(token) => {
                    Some((preprocessed.chars().count(), card.name.clone(), oracle_text.clone()))
                }
                _ => None,
            }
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
