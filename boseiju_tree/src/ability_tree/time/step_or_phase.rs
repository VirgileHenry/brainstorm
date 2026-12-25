
/// Either a step or a phase, both discrete time elements.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "step or phase", label = "step or phase:")]
pub enum StepOrPhase {
    Step(boseiju_lexer::terminal::Step),
    Phase(boseiju_lexer::terminal::Phase),
}

impl Default for StepOrPhase {
    fn default() -> Self {
        Self::Step(Default::default())
    }
}
