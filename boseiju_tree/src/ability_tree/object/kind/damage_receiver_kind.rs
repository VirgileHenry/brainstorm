use crate::ability_tree::object::OneAmong;
use crate::ability_tree::object::specified_object::SpecifiedCreature;
use crate::ability_tree::object::specified_object::SpecifiedPlaneswalker;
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
}

impl Default for DamageReceiverKind {
    fn default() -> Self {
        Self::Creature(Default::default())
    }
}
