//! How many of the corpus's abilities parse, as two integers.
//!
//! `card_count` answers the question the project is actually asking -- how many
//! cards can be turned into a tree -- and it has to stay the gate's ratchet. But
//! it is a bad *working* signal, because it is all-or-nothing over a unit that
//! is usually several abilities: 34704 cards carry 64895 newline-separated
//! abilities between them, only 40% of cards are a single ability, and a card
//! with nine good abilities and one gap scores exactly like a card with ten
//! gaps.
//!
//! The effect compounds. With a mean of 1.87 abilities per card, a card count of
//! 18% is roughly a per-ability rate of 40% raised to the 1.87 -- so the number
//! everyone was watching moved like the square of the number the work was
//! actually changing, and most iterations read as stalls. It also wrecked the
//! blocker histogram, since a card is attributed to whichever token its *hardest*
//! ability dies on, which is why the top groups had converged on `Dot`, `Comma`
//! and `NewLine`.
//!
//! This counts abilities. stdout is the number that parse, for a shell to read;
//! stderr carries the denominator and the share.
//!
//! It is a progress signal and not the ratchet, for the reason stated on
//! `boseiju_bin::abilities`: the split into abilities is an approximation, and a
//! number derived from an approximation must never be able to accept an
//! iteration that `card_count` rejects.

use rayon::prelude::*;

fn main() {
    let cards = boseiju_bin::preprocessed_cards();

    let (parsed, total) = cards
        .par_iter()
        .map(|(_, preprocessed)| {
            let abilities = boseiju_bin::abilities(preprocessed);
            let parsed = abilities
                .iter()
                .filter(|ability| boseiju_bin::Outcome::of_preprocessed(&ability.text).parsed())
                .count();
            (parsed, abilities.len())
        })
        .reduce(|| (0, 0), |a, b| (a.0 + b.0, a.1 + b.1));

    eprintln!(
        "{parsed}/{total} abilities parsed ({:.1}%) over {} cards with Oracle text",
        parsed as f64 * 100.0 / total.max(1) as f64,
        cards.len(),
    );
    println!("{parsed}");
}
