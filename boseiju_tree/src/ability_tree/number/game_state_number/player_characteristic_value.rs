/// "your life total", "that player's speed" — a numeric property read off a single player.
///
/// The player counterpart of [`super::ObjectCharacteristicValue`]: that one names an object and
/// reads one of its amounts, this one names a player. A player is not an object [CR 109.1], so
/// the two cannot share a node, in the way `NumberOfActivePlayers` already sits beside
/// `NumberOfActivePermanents` rather than inside it.
///
/// "your life total" is the overwhelming majority of the family and the player there is the
/// elided [`crate::ability_tree::player::You`]; the rest name the player outright, as in "each
/// player's life total" or "target opponent's maximum hand size". See `D-237`.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[derive(boseiju_derive::Node)]
#[node(tag = "number", label = "player's property:")]
pub struct PlayerCharacteristicValue {
    /* Boxed as the player reference can itself hold a number, exactly as
     * [`super::ObjectCharacteristicValue`] boxes its object for the same reason. */
    pub player: Box<crate::ability_tree::player::ActivePlayerReference>,
    pub characteristic: super::PlayerCharacteristicKind,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}
