mod all;
mod any;
mod count_quantifier;
mod next_quantifier;
mod target_quantifier;

pub use all::All;
pub use any::Any;
pub use count_quantifier::CountQuantifier;
pub use next_quantifier::NextQuantifier;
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
    /// "the next", as in "the next spell you cast this turn gains storm": an ordinal
    /// quantifier over objects that do not exist yet.
    ///
    /// Appended last so that no existing active quantifier id moves.
    Next(NextQuantifier),
    /// "a", "two", "up to three", as in "untap up to two lands" and "exile a card from a
    /// graveyard": a bare count over objects the text acts upon, where nothing says which
    /// ones and the player resolving the effect chooses.
    ///
    /// The passive twin of [`PassiveQuantifier::Count`].
    ///
    /// Appended last so that no existing active quantifier id moves.
    Count(CountQuantifier),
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
    /// "the next", as in "the next spell you cast this turn has convoke": the passive twin of
    /// [`ActiveQuantifier::Next`], for the wordings that only describe the object.
    ///
    /// Appended last so that no existing passive quantifier id moves.
    Next(NextQuantifier),
}

impl Quantifier for PassiveQuantifier {}

impl Default for PassiveQuantifier {
    fn default() -> Self {
        Self::Count(Default::default())
    }
}
