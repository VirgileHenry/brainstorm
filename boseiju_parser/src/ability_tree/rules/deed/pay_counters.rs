//! "pay {E}{E}" said as an instruction rather than as a cost.
//!
//! "you get {E}{E}{E}, then you may pay any amount of {E}." (Wheel of Potential) -- paying the
//! counters a player has is normally part of a *cost*, and `rules/cost/counter_cost.rs` reads
//! exactly these words there, into [`ParserNode::PayCounters`]; this is the other place Oracle
//! text puts the same payment, as a deed the effect tells a player to do.
//!
//! Like the life twin in `pay_life.rs`, this is a lift of the cost node and not a second rule over
//! the same tokens: `PayCounters` is only ever built from "pay \<counters\>", so there is no
//! verbless reading of it to keep out, and writing the tokens twice would be two rules that have
//! to agree for no gain.

use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    std::iter::once(rule! {
        [
            ParserNode::PayCounters { deed },
        ] => ParserNode::DeedPayCountersActive { deed } => {
            Ok(ParserNode::DeedPayCountersActive { deed: deed.clone() })
        }
    })
}
