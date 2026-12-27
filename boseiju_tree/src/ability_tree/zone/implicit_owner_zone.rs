/// An ownable zone written without whose it is, where the clause around it says whose:
/// "you have no cards in **hand**", "a player has no cards in **hand**".
///
/// This is the same three zones [`super::OwnedZone`] covers -- libraries, hands, graveyards --
/// said bare, as English does when the owner is the subject of the sentence it hangs off: "you
/// have no cards in hand" is your hand and "each opponent with no cards in hand" is theirs, and
/// the oracle text writes the possessive in neither.
///
/// Kept apart from [`super::AnyOwnerZone`], which is the other way of not naming an owner: "a
/// graveyard" and "any graveyard" leave *which* graveyard to the rules, so there is no owner to
/// recover, where this one has an owner the reader is expected to supply from the clause. The
/// owner is not a child because it is not written here; whoever reads this node reads it from the
/// node above, exactly as [`crate::ability_tree::number::ThatManyNumber`] reads its amount from
/// the clause before it.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "implicit owner zone", label = "implicit owner zone", kind = ZoneReferenceImplicitOwnerZone)]
pub struct ImplicitOwnerZone {
    pub zone: boseiju_lexer::terminal::OwnableZone,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl idris::Idris for ImplicitOwnerZone {
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        "implicit owner zone"
    }
}

impl Default for ImplicitOwnerZone {
    fn default() -> Self {
        Self {
            zone: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
