use crate::ability_tree::object::OneAmong;
use crate::ability_tree::object::specified_object::SpecifiedCreature;
use crate::ability_tree::object::specified_object::SpecifiedPlaneswalker;
use crate::ability_tree::player::ActivePlayerKind;
use crate::ability_tree::player::ActivePlayerReference;

/// Any object that can receive damages.
///
/// For now, this is creatures, planewalkers, battles, players ?
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "damage receiver reference", label = "damage receiver reference:")]
pub enum DamageReceiverKind {
    Creature(SpecifiedCreature),
    OneAmong(OneAmong<Self>),
    Planeswalker(SpecifiedPlaneswalker),
    Player(ActivePlayerReference),
    /// A player with no count of its own, so that "player" and "opponent" can be
    /// alternatives under a quantifier the enumeration shares: "target player or
    /// planeswalker". [`Self::Player`] cannot, because the reference it holds
    /// carries its own count.
    ///
    /// Appended last so that no existing damage receiver kind id moves.
    PlayerKind(ActivePlayerKind),
}

impl Default for DamageReceiverKind {
    fn default() -> Self {
        Self::Creature(Default::default())
    }
}
