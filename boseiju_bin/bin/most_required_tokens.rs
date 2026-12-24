//! Runs the lexer on all the cards, and keep track of the failures.
//! We can then extract which words caused the most failures.

use rayon::prelude::*;
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Default)]
struct MostRequiredToken {
    count: usize,
    as_in: Vec<String>,
}

const DEFAULT_SHOWN_TOKENS: usize = 50;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let shown_tokens = match args.as_slice() {
        [_bin] => DEFAULT_SHOWN_TOKENS,
        [_bin, shown_tokens] => match shown_tokens.parse() {
            Ok(shown_tokens) => shown_tokens,
            Err(e) => {
                eprintln!("Invalid number of nodes to show: {e}");
                exit_with_usage();
            }
        },
        _other => exit_with_usage(),
    };

    /* Change to true for hand usage and pretty print */
    let writing_to_console = false;

    let cards = mtg_cardbase::AllCardsIter::hexxed_v1_cards();
    let cards_vec: Vec<_> = cards.iter().collect();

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
            entry.as_in.push(oracle_text.clone());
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
            entry.as_in.extend_from_slice(&count.as_in);
        }
    });

    let most_required_tokens = most_required_tokens.into_inner().unwrap();
    let mut most_required_tokens: Vec<_> = most_required_tokens.into_iter().collect();
    most_required_tokens.sort_by(|(_, a), (_, b)| b.count.cmp(&a.count));

    let underline_on: &str = if writing_to_console { "\x1b[4m" } else { "" };
    let underline_reset: &str = if writing_to_console { "\x1b[24m" } else { "" };

    if most_required_tokens.is_empty() {
        println!("You're all good my guy, no tokens required :)")
    } else {
        println!("");
        println!(
            "Most required tokens: (showing {} out of {})",
            shown_tokens.min(most_required_tokens.len()),
            most_required_tokens.len()
        );
        for (token, count) in most_required_tokens.iter().take(shown_tokens) {
            println!("{underline_on}`{token}`{underline_reset} ({} cards) as in", count.count);
            for as_in in count.as_in.iter().take(5) {
                println!(" - {as_in:?}");
            }
            println!();
        }
    }
}

fn exit_with_usage() -> ! {
    eprint!("Usage: most_required_nodes [number of shown nodes (defaults to 20)]");
    std::process::exit(-1);
}
