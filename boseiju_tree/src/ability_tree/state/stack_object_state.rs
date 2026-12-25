mod countered_state;
mod kicked_state;

pub use countered_state::CounteredState;
pub use kicked_state::KickedState;

/// States that only creatures can have.
///
/// Fixme: We should have separate structs ? like multi kicker and all
#[derive(idris_derive::Idris)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "stack object state", label = "stack object state:")]
pub enum StackObjectState {
    /// Countered spell state.
    Countered(CounteredState),
    /// Kicked spell state.
    Kicked(KickedState),
}

impl Default for StackObjectState {
    fn default() -> Self {
        Self::Countered(Default::default())
    }
}
