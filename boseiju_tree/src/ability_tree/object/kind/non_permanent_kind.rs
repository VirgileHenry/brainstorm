use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A card type that is not a permanent type: "instant" and "sorcery" [CR 205.2a].
///
/// The permanent types each have a whole specified-object family of their own -- a creature
/// carries creature specifiers, a land carries land specifiers -- and the kind enums reach them
/// through their `Permanent` variant. Instants and sorceries have no permanent family to borrow,
/// because they are never on the battlefield, so the only thing the type word contributes is the
/// type itself. That is what this node records, and it is why it holds the raw
/// `boseiju_lexer::terminal::CardType` token rather than a specified object: there is nothing
/// else to say about "instant" than that it is "instant".
///
/// It is the kind behind the noun in "target instant card", "whenever you cast a sorcery spell"
/// and, through the kind enums' own "<kind> or <kind>" rule, "target instant or sorcery card".
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonPermanentKind {
    pub card_type: boseiju_lexer::terminal::CardType,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for NonPermanentKind {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::NonPermanentKind
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.card_type as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "non permanent kind:")?;
        out.push_final_branch()?;
        self.card_type.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "non permanent kind"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for NonPermanentKind {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for NonPermanentKind {
    fn default() -> Self {
        Self {
            card_type: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
