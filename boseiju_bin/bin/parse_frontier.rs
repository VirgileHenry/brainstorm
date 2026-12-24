//! How far the parser gets across the whole corpus, as one integer on stdout.
//!
//! `card_count` answers the real question -- how many cards parse end to end --
//! but it is a coarse progress signal. A card's Oracle text usually needs
//! several rules before it parses at all: fix the first blocker and the card
//! still fails, on the next one, so the count does not move. An iteration that
//! did real work then reads exactly like an iteration that did nothing, and the
//! loop's stall counter eventually halts a run that is making progress.
//!
//! This binary measures the frontier instead: for every card, how far into its
//! preprocessed text the pipeline got before giving up, summed over the corpus.
//! Fixing the first of three blockers on a card moves it strictly up.
//!
//! Per card, the contribution is:
//!   - parsed end to end  -> the whole preprocessed length (a parsed card must
//!                           never score below one that merely got far)
//!   - parser gave up     -> the character position it got stuck at
//!   - lexer gave up      -> the character position of the first word it could
//!                           not tokenise
//!   - no oracle text     -> nothing
//!
//! Treat it as a secondary signal only. It is a heuristic, and unlike
//! `card_count` it is derived from error values that live in agent-editable
//! code, so it must never be able to accept an iteration that the card ratchet
//! rejects. The loop uses it for the stall counter and nothing else.
//!
//! A `FailedToApplyRule` or an ambiguous/invalid table scores 0: those mean the
//! grammar matched and the rebuild failed, which is a different kind of problem
//! from "no rule covers this", and conflating the two would make the number
//! harder to read than no number at all.

use rayon::prelude::*;

fn main() {
    let cards = mtg_cardbase::AllCardsIter::hexxed_v1_cards();
    let cards_vec: Vec<_> = cards.iter().collect();

    let frontier: u64 = cards_vec.par_iter().map(|card| card_frontier(card)).sum();

    eprintln!("frontier over {} cards", cards_vec.len());
    println!("{frontier}");
}

/// How far into this card's preprocessed Oracle text the pipeline got.
fn card_frontier(card: &mtg_cardbase::Card) -> u64 {
    let oracle_text = match card.oracle_text.as_ref() {
        Some(text) => text,
        None => return 0,
    };

    let preprocessed = boseiju_lexer::preprocess(card.name.as_str(), oracle_text);

    let tokens = match boseiju_lexer::lex(&preprocessed) {
        Ok(tokens) => tokens,
        /* Stuck in the lexer: the first word with no token, in characters. */
        Err(boseiju_lexer::LexerError::NoTokenMatch { start, .. }) => return start as u64,
    };

    match boseiju_parser::parse_ability_tree(&tokens) {
        /* Fully parsed: score the whole text, so this is always the maximum. */
        Ok(_) => preprocessed.chars().count() as u64,
        Err(boseiju_parser::ParserError::UnexpectedToken { found, .. }) => found.position as u64,
        Err(_) => 0,
    }
}
