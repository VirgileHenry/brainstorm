mod creature_gains_state_event;
mod permanent_gains_state_event;
mod spell_gains_state_event;

pub use creature_gains_state_event::CreatureGainsStateEvent;
pub use permanent_gains_state_event::PermanentGainsStateEvent;
pub use spell_gains_state_event::SpellGainsStateEvent;

/// An event for when objects gains states.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "object gains state event", label = "object gains state event:")]
pub enum ObjectGainsStateEvent {
    CreatureGainsState(CreatureGainsStateEvent),
    PermanentGainsState(PermanentGainsStateEvent),
    SpellGainsState(SpellGainsStateEvent),
}

impl Default for ObjectGainsStateEvent {
    fn default() -> Self {
        Self::CreatureGainsState(Default::default())
    }
}
