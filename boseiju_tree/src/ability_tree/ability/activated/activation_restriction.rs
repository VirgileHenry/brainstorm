/// An activation instruction, the "Activate only ..." sentence an activated
/// ability may carry after its effect.
///
/// From the comprehensive rules (CR 113.3b), an activated ability is written as
/// "\[Cost\]: \[Effect.\] \[Activation instructions (if any).\]". The activation
/// instructions say when, how often, or under which circumstances the ability may
/// be activated; they are not part of the cost and not part of the effect, which is
/// why they hang off the ability rather than off either of them.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "activation restriction", label = "activation restriction:")]
pub enum ActivationRestriction {
    /// "Activate only as a sorcery.", "Activate only as an instant."
    Timing(ActivationTimingRestriction),
    /// "Activate only once each turn."
    Frequency(ActivationFrequencyRestriction),
    /// "Activate only if you control a Swamp.", "Activate only during your turn."
    Conditional(crate::ability_tree::conditional::Conditional),
    /// Two or more restrictions written as one sentence, every one of which must hold:
    /// "Activate only during your turn and only once each turn.", "Activate only if you
    /// control an enchantment and only as a sorcery."
    ///
    /// The list is an [`crate::ability_tree::object::AllOf`] and not a
    /// [`crate::ability_tree::object::OneAmong`] because the clauses are conjunctive --
    /// the ability may be activated only at a moment that satisfies all of them -- which
    /// is the opposite of the alternative a trigger condition's "and" names, where either
    /// occasion fires the ability on its own.
    All(crate::ability_tree::object::AllOf<ActivationRestriction>),
}

impl Default for ActivationRestriction {
    fn default() -> Self {
        Self::Conditional(Default::default())
    }
}

/// "Activate only as a sorcery." -- the ability may only be activated at a time its
/// controller could cast a card of that type (CR 602.5d).
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "activation restriction", label = "only at the timing of")]
pub struct ActivationTimingRestriction {
    pub card_type: boseiju_lexer::terminal::CardType,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

/// "Activate only once each turn." -- the ability may be activated at most `count`
/// times during each turn (CR 602.5e).
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "activation restriction", label = "maximum activations each turn")]
pub struct ActivationFrequencyRestriction {
    pub count: crate::ability_tree::number::Number,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}
