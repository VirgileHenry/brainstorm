use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A card type used as a specifier on another card type: the "artifact" of "artifact creature",
/// the "enchantment" of "enchantment creature", the "artifact" of "artifact land".
///
/// A permanent may have several card types at once [CR 205.2b], and Oracle text spells that by
/// stacking the type words: the last one is the noun the object reference is built on and the
/// ones before it restrict it. The restricting word lexes as the very same
/// `boseiju_lexer::terminal::CardType` token as the noun does, so what tells the two apart is
/// only the position, which is what this specifier records.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeSpecifier {
    pub card_type: boseiju_lexer::terminal::CardType,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for TypeSpecifier {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::TypeSpecifier
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.card_type as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "is also:")?;
        out.push_final_branch()?;
        self.card_type.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "type specifier"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for TypeSpecifier {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for TypeSpecifier {
    fn default() -> Self {
        Self {
            card_type: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
