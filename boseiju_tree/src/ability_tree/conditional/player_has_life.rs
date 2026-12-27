/// A condition that is met when a player's life total is a given number.
///
/// For example, "when you have 20 or more life, you lose the game" (Transcendence), "as long as
/// an opponent has 10 or less life" (Ruthless Cullblade) or "as long as you have 5 or less life".
///
/// Life is not a card and not a permanent, so it has neither a reference nor a quantifier to hang
/// the count off the way [`super::ConditionPlayerHasCards`] and
/// [`super::ConditionPlayerControlsPermanent`] do: a life total is a single number on the player
/// [CR 118.1]. The amount is therefore a child of its own, and a whole
/// [`crate::ability_tree::number::Number`] so that the bounds the wording is nearly always
/// written with -- "20 or more", "10 or less" -- are read by the rules that already build them.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "condition", label = "player has life")]
pub struct ConditionPlayerHasLife {
    pub player: crate::ability_tree::player::PassivePlayerReference,
    #[node(label = "life")]
    pub amount: crate::ability_tree::number::Number,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for ConditionPlayerHasLife {
    fn default() -> Self {
        Self {
            player: Default::default(),
            amount: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
