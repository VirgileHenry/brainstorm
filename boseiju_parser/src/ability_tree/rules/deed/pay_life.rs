//! "pay <number> life" said as an instruction rather than as a cost.
//!
//! "as ~ enters, you may pay 3 life. if you don't, it enters tapped." (The Black Gate),
//! "you may pay 2 life. if you do, draw a card." Paying life is normally part of a *cost*, and
//! `rules/cost/life_cost.rs` reads exactly these words there, into
//! [`ParserNode::PayLife`]; what was missing is the other place Oracle text puts the same
//! payment, as a deed the effect tells a player to do.
//!
//! Unlike the mana twin in `pay_mana.rs`, this is a lift of the cost node and not a second rule
//! over the same tokens: `PayLife` is only ever built from "pay <number> life", so there is no
//! verbless reading of it to keep out, and writing the three tokens twice would be two rules that
//! have to agree for no gain.
//!
//! The payer is not carried: [`boseiju_tree::ability_tree::deed::pay_life::PayLife`] has no player
//! child, because the payment names its payer in the statement around it -- "you may pay 3 life"
//! names it in the "you may" -- and never in the payment itself.

use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    std::iter::once(rule! {
        [
            ParserNode::PayLife { deed },
        ] => ParserNode::DeedPayLifeActive { deed } => {
            Ok(ParserNode::DeedPayLifeActive { deed: deed.clone() })
        }
    })
}
