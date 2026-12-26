mod all;
mod any;
mod count_quantifier;
mod target_quantifier;

pub use all::All;
pub use any::Any;
pub use count_quantifier::CountQuantifier;
pub use target_quantifier::TargetQuantifier;

use crate::Node;

/// The quantifier trait allows to be generic over which quantifier is used.
///
/// The only quantifiers are active and passive.
pub trait Quantifier: Node + std::fmt::Debug + Clone + Eq + PartialEq {}

/// The active quantifier is used to quantify objects we want to act uppon.
///
/// To quantify them, it is by either targetting them or selecting them all.
#[derive(idris_derive::Idris)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "active quantifier", label = "active quantifier:")]
pub enum ActiveQuantifier {
    All(All),
    Target(TargetQuantifier),
}

impl Quantifier for ActiveQuantifier {}

impl Default for ActiveQuantifier {
    fn default() -> Self {
        Self::All(Default::default())
    }
}

/// The passive quantifier is used to refer to objects to listen for events.
///
/// To quantify them, it is by either targetting them or selecting them all.
#[derive(idris_derive::Idris)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "passive quantifier", label = "passive quantifier:")]
pub enum PassiveQuantifier {
    Any(Any),
    Count(CountQuantifier),
    /// "each", as in "at the beginning of each player's upkeep": a described set
    /// taken one member at a time, which is the passive twin of
    /// [`ActiveQuantifier::All`].
    ///
    /// Appended last so that no existing passive quantifier id moves.
    All(All),
}

impl Quantifier for PassiveQuantifier {}

impl Default for PassiveQuantifier {
    fn default() -> Self {
        Self::Count(Default::default())
    }
}
