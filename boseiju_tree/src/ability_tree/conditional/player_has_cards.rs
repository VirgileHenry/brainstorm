/// A condition that is met when a player holds a given number of cards somewhere.
///
/// For example, "if you have no cards in hand" (Idle Thoughts), "if you have seven or more cards
/// in hand" (Scroll of Origins) or "as long as an opponent has eight or more cards in their
/// graveyard".
///
/// The card-zone sibling of [`super::ConditionPlayerControlsPermanent`], and built the same way:
/// the count is not a child of its own but the quantifier of the card reference, because "no
/// cards in hand" and "seven or more cards in hand" are the same noun phrase the rest of the
/// grammar already reads, exactly as "no creatures" is in "you control no creatures". That is
/// also what lets the restricted wordings in ("four or more creature cards in your graveyard",
/// "no land cards in hand") with no rule of their own.
///
/// Where the zone is written bare -- which is how the corpus writes four fifths of them -- the
/// card's zone specifier holds a
/// [`crate::ability_tree::zone::ImplicitOwnerZone`], and the owner it does not name is this
/// condition's own `player`.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "condition", label = "player has cards")]
pub struct ConditionPlayerHasCards {
    pub player: crate::ability_tree::player::PassivePlayerReference,
    pub card: crate::ability_tree::object::PassiveCard,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for ConditionPlayerHasCards {
    fn default() -> Self {
        Self {
            player: Default::default(),
            card: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
