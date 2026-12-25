/// A continuous effect forbidding a stack object from entering a state.
///
/// "This spell can't be countered." is the largest single "can't" wording in
/// the corpus, and it is not an object modification: nothing about the spell
/// changes, the game is simply not allowed to counter it. That is the shape of
/// [`super::CreatureCantDoAction`], so the family is `ModifyRuleEffect`.
///
/// The forbidden state is the same
/// [`crate::ability_tree::state::StackObjectState`] the condition "if that
/// spell was countered"
/// ([`crate::ability_tree::conditional::ConditionStackObjectHasState`]) tests
/// for. One state node, two readings: the condition asks whether it happened,
/// this forbids it from happening. The family therefore extends to "can't be
/// copied" the moment `StackObjectState` learns that state, with no second
/// effect node.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "modify rule effect", label = "stack object can't be state effect")]
pub struct StackObjectCantBeStateEffect {
    pub stack_obj: crate::ability_tree::object::PassiveSpell,
    pub state: crate::ability_tree::state::StackObjectState,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for StackObjectCantBeStateEffect {
    fn default() -> Self {
        Self {
            stack_obj: Default::default(),
            state: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
