use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// The number of cards matching an actively quantified card reference.
///
/// This is to [`super::NumberOfCards`] what
/// [`super::NumberOfActivePermanents`] is to [`super::NumberOfPermanents`]: the
/// bare-plural form says "the number of cards in your hand" and carries no
/// quantifier of its own, while this one counts a reference that brought its
/// own, as in "for each card in your hand" -- the "each" of "for each" lexes as
/// the active [`crate::ability_tree::quantifier::All`] and belongs to the card
/// reference, not to the count.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberOfActiveCards {
    pub card: crate::ability_tree::object::ActiveCard,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for NumberOfActiveCards {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::NumberOfActiveCards
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.card as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "number of cards:")?;
        out.push_final_branch()?;
        self.card.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "number of cards"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for NumberOfActiveCards {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for NumberOfActiveCards {
    fn default() -> Self {
        Self {
            card: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
