mod player_attacks_action;
mod player_casts_spell_action;

pub use player_attacks_action::PlayerAttacksAction;
pub use player_casts_spell_action::PlayerCastsSpellAction;

/// An action a player can perform.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "player action", label = "player action:")]
pub enum PlayerAction {
    Attacks(PlayerAttacksAction),
    CastsSpell(PlayerCastsSpellAction),
}

impl Default for PlayerAction {
    fn default() -> Self {
        Self::Attacks(Default::default())
    }
}
