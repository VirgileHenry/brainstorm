mod incoming_instant;
mod recurrent_instant;
mod step_or_phase;

pub use incoming_instant::*;
pub use recurrent_instant::*;
pub use step_or_phase::*;

/// Fixme: doc
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "instant", label = "instant:")]
pub enum Instant {
    Incoming(IncomingInstant),
    Reccurent(RecurrentInstant),
}

impl Default for Instant {
    fn default() -> Self {
        Self::Reccurent(Default::default())
    }
}
