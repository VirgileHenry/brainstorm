/// A condition that is met when a card reference has something to refer to, written as the
/// existential "there is <card>" / "there are <cards>".
///
/// For example "if there's another creature on the battlefield" (Shauku, Endbringer), "when there
/// are no cards in your graveyard" (Immortal Coil), "unless there is a mountain on the
/// battlefield" (Glacial Crasher) and "as long as there are seven or more cards in your
/// graveyard" (the threshold cards).
///
/// The subject-less sibling of [`super::ConditionPlayerHasCards`]. "there" names no player, so the
/// whole statement is the card reference itself, and everything that varies between those wordings
/// is already part of it: the count is the reference's own quantifier ("no", "a", "five or more",
/// "seven or more") and the place is its zone specifier ("in your graveyard", "on the
/// battlefield"). That is why a single rule reads all of them and why this node has no count and
/// no zone child of its own.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "condition", label = "there is a card")]
pub struct ConditionCardExists {
    pub card: crate::ability_tree::object::PassiveCard,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for ConditionCardExists {
    fn default() -> Self {
        Self {
            card: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
