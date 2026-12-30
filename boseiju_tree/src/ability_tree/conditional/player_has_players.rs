/// A condition that is met when a given number of other players stand in a given relation to a
/// player.
///
/// For example, "this land enters tapped unless **you have two or more opponents**" (the ten
/// Commander duals) or "unless you have an opponent".
///
/// The player sibling of [`super::ConditionPlayerHasCards`], and built the same way: the count is
/// not a child of its own but the quantifier of the player reference the condition asks about, so
/// "two or more opponents", "an opponent" and "three or more opponents" are the same noun phrase
/// the rest of the grammar already reads.
///
/// What a player "has" here is not a possession but the shape of the game around them: an opponent
/// is a player in the same game who is not them [CR 102.2], so the condition counts the players the
/// game currently holds rather than anything on the battlefield. That is why it is its own
/// variant and not an [`super::ConditionPlayerControlsPermanent`] over a player.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "condition", label = "player has players")]
#[derive(Default)]
pub struct ConditionPlayerHasPlayers {
    pub player: crate::ability_tree::player::PassivePlayerReference,
    pub players: crate::ability_tree::player::PassivePlayerReference,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}
