use crate::ability_tree::number::Number;
use crate::ability_tree::power_toughness::PowerToughness;

/// A Level Up creature's level band.
///
/// From the comprehensive rules [CR 711.2]: a leveler card has two or more level
/// symbols, each of which is a static ability giving the creature a power, a
/// toughness and any abilities printed in that band for as long as its number of
/// level counters is in the band's range.
///
/// Oracle text writes the band across its own lines -- "LEVEL 1-3", then "4/4" --
/// with no closing period on either, so this node holds the two halves the header
/// itself says: the range of levels it covers and the power and toughness the
/// creature has while in it. The abilities a band also grants are written on the
/// lines after the power and toughness and are read as abilities of their own,
/// because each of them is a complete ability and the band only says from which
/// level it applies.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[derive(boseiju_derive::Node)]
#[node(tag = "ability", label = "level band ability")]
pub struct LevelBandAbility {
    #[node(label = "levels")]
    pub levels: LevelRange,
    #[node(label = "power and toughness")]
    pub power_toughness: PowerToughness,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

/// The range of level counter counts a [`LevelBandAbility`] applies to.
///
/// The last band of a leveler is open ended -- "LEVEL 4+" -- and every band
/// before it names both of its ends -- "LEVEL 1-3". The two are kept apart
/// rather than folded into one node with a missing upper bound, so that a band
/// never carries a highest level the card did not print.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "level range", label = "level range:")]
pub enum LevelRange {
    Bounded(LevelRangeBounded),
    OrMore(LevelRangeOrMore),
}

impl Default for LevelRange {
    fn default() -> Self {
        Self::Bounded(Default::default())
    }
}

/// A band naming both of its ends: "LEVEL 1-3".
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[derive(boseiju_derive::Node)]
#[node(tag = "level range", label = "levels")]
pub struct LevelRangeBounded {
    #[node(label = "lowest")]
    pub lowest: Number,
    #[node(label = "highest")]
    pub highest: Number,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

/// The open ended last band of a leveler: "LEVEL 4+".
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[derive(boseiju_derive::Node)]
#[node(tag = "level range", label = "levels or more")]
pub struct LevelRangeOrMore {
    #[node(label = "lowest")]
    pub lowest: Number,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}
