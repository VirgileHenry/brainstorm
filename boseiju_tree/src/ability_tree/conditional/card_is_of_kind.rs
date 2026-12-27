/// A condition that is met when a given card is of a given kind.
///
/// For example, "if it's a land card" (Explorer's Scope) or "if it's a creature card" (Call of
/// the Wild), the sentence that follows every "reveal the top card of your library".
///
/// Kept apart from [`super::ConditionCreatureMatchSpecifier`], which reads the same words about
/// a creature: that condition tests a creature against a bare
/// [`crate::ability_tree::object::specified_object::CreatureSpecifier`], because the only
/// predicate the grammar could build for "it's a Goblin" is the subtype specifier on its own.
/// A card names its type ("a land card", "a nonland card", "a creature card with mana value 3 or
/// less"), so the predicate is a whole
/// [`crate::ability_tree::object::specified_object::SpecifiedCard`] -- kind and specifiers
/// together -- which is also the noun phrase the sentence actually writes.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "condition", label = "card is of kind")]
pub struct ConditionCardIsOfKind {
    pub card: crate::ability_tree::object::PassiveCard,
    pub kind: crate::ability_tree::object::specified_object::SpecifiedCard,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for ConditionCardIsOfKind {
    fn default() -> Self {
        Self {
            card: Default::default(),
            kind: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
