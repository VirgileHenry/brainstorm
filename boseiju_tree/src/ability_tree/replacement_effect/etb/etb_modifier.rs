mod etb_perform_action;
mod etb_with_counters;
mod etb_with_state;

pub use etb_perform_action::EtbPerformAction;
pub use etb_with_counters::EtbWithCounters;
pub use etb_with_state::EtbWithState;

#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "counter on permanent replacement", label = "enters the battlefield modifier:")]
pub enum EtbModifier {
    WithCounters(EtbWithCounters),
    WithState(EtbWithState),
    PerformAction(EtbPerformAction),
}

impl Default for EtbModifier {
    fn default() -> Self {
        Self::WithState(Default::default())
    }
}
