mod permanent_etb_action;

pub use permanent_etb_action::PermanentEtbAction;

/// An action a permanent can perform.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "creature action", label = "creature action:")]
pub enum PermanentAction {
    EntersTheBattlefield(PermanentEtbAction),
}

impl Default for PermanentAction {
    fn default() -> Self {
        Self::EntersTheBattlefield(Default::default())
    }
}
