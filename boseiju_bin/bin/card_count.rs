//! Perform the card coverage test, and outputs a markdown table with a recap.

use rayon::prelude::*;

fn main() -> std::io::Result<()> {
    /* Run the test coverage once, on all the cards */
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

    // Each thread produces its own Vec; we concatenate at the end.
    // No shared mutex needed — the result vec just preserves per-card order within a chunk.
    let total_cards_parsed: usize = chunks
        .par_iter()
        .zip(bars.par_iter())
        .map(|(chunk, pb)| {
            let total = chunk.len();
            let mut last_shown_percentage = 0usize;
            let mut local: usize = 0;

            for (i, card) in chunk.iter().enumerate() {
                let progress = (i + 1) * 100 / total;
                if progress != last_shown_percentage {
                    pb.set_position(((i + 1) as u64).min(total as u64));
                    last_shown_percentage = progress;
                }

                local += test_card(card);
            }

            let done_template = "Thread {prefix:>2} [{bar:40.green/white}] {pos:>6}/{len:6} ({percent}%)";
            let style = indicatif::ProgressStyle::with_template(done_template)
                .unwrap()
                .progress_chars("─● ");
            pb.set_style(style);
            pb.finish_with_message("done");

            local
        })
        .reduce(|| 0, |a, b| a + b);

    println!("{total_cards_parsed}");

    Ok(())
}

/// Returns 0 if the parsing of the card failed, 1 if it succeeded.
fn test_card(card: &mtg_cardbase::Card) -> usize {
    use boseiju_parser::CardParseError;
    use boseiju_parser::LayoutParseError;

    match boseiju_parser::parse_card(card) {
        Err(CardParseError::InvalidJson(_)) => 0,
        Err(CardParseError::InvalidLayout(LayoutParseError::InvalidColors(_))) => 0,
        Err(CardParseError::InvalidLayout(LayoutParseError::InvalidManaCost { .. })) => 0,
        Err(CardParseError::InvalidLayout(LayoutParseError::InvalidTypeLine { .. })) => 0,
        Err(CardParseError::InvalidLayout(LayoutParseError::UnknownLayout { .. })) => 0,
        Err(CardParseError::InvalidLayout(LayoutParseError::LexerError(_))) => 0,
        Err(CardParseError::InvalidLayout(LayoutParseError::ParserError(_))) => 0,
        Ok(_) => 1,
    }
}
