use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A supertype used as a specifier on a card type: the "basic" of "basic land card", the
/// "legendary" of "legendary creature", the "snow" of "snow permanent".
///
/// A supertype is written before the card types on a type line [CR 205.4a] and Oracle text keeps
/// that order when it refers to an object, so a supertype word only ever restricts the noun that
/// follows it -- it is never the noun itself. That is the same shape as `TypeSpecifier`, the
/// difference being that the word lexes as `boseiju_lexer::terminal::Supertype` rather than as a
/// card type.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupertypeSpecifier {
    pub supertype: boseiju_lexer::terminal::Supertype,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for SupertypeSpecifier {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::SupertypeSpecifier
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.supertype as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "is also:")?;
        out.push_final_branch()?;
        self.supertype.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "supertype specifier"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for SupertypeSpecifier {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for SupertypeSpecifier {
    fn default() -> Self {
        Self {
            supertype: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
