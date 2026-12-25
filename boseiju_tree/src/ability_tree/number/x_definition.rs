mod x_from_cost;
mod x_from_game_state;

pub use x_from_cost::XFromCost;
pub use x_from_game_state::XFromGameState;

#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "x definition", label = "x definition")]
pub enum XDefinition {
    FromCost(XFromCost),
    FromGameState(XFromGameState),
}

impl Default for XDefinition {
    fn default() -> Self {
        Self::FromGameState(Default::default())
    }
}
