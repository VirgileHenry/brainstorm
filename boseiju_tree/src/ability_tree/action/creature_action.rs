mod creature_attacks_action;
mod creature_blocks_action;
mod creature_deals_damage_action;
mod creature_dies_action;

pub use creature_attacks_action::CreatureAttacksAction;
pub use creature_blocks_action::CreatureBlocksAction;
pub use creature_deals_damage_action::CreatureDealsDamageAction;
pub use creature_dies_action::CreatureDiesAction;

/// An action a creature can perform.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "creature action", label = "creature action:")]
pub enum CreatureAction {
    Attacks(CreatureAttacksAction),
    Blocks(CreatureBlocksAction),
    DealsDamage(CreatureDealsDamageAction),
    Dies(CreatureDiesAction),
}

impl Default for CreatureAction {
    fn default() -> Self {
        Self::Attacks(Default::default())
    }
}
