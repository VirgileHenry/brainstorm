mod enchanted_state;
mod tapped_state;
mod target_state;
mod untapped_state;

pub use enchanted_state::PermanentEnchantedState;
pub use tapped_state::PermanentTappedState;
pub use target_state::PermanentTargetedState;
pub use untapped_state::PermanentUntappedState;

/// States that only creatures can have.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "permanent state", label = "permanent state:")]
pub enum PermanentState {
    /// Tapped permanent state
    Tapped(PermanentTappedState),
    /// Untapped permanent state
    Untapped(PermanentUntappedState),
    /// Being the target of a stack object permanent state.
    Targeted(PermanentTargetedState),
    /// Having one or more Auras attached: "as long as this creature is enchanted".
    ///
    /// Appended last so that no existing permanent state id moves.
    Enchanted(PermanentEnchantedState),
}

impl Default for PermanentState {
    fn default() -> Self {
        Self::Tapped(Default::default())
    }
}
