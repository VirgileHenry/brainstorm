use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// The negated-quality specifiers: the "nonland" of "nonland permanent", the "noncreature" of
/// "noncreature spell", the "nontoken" of "nontoken creature".
///
/// Magic writes a negated quality as one word, and so does the lexer: "nonland" is a single
/// `boseiju_lexer::intermediate::NonKind` token, not "non" applied to "land". The quality it
/// negates may be a card type ("nonland", "noncreature"), a colour ("nonblack"), a supertype
/// ("nonbasic", "nonlegendary", "nonsnow") or a state ("nontoken", "nonattacking"), which is
/// why the specifier keeps the token rather than reducing it to one of those families.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonSpecifier {
    pub quality: boseiju_lexer::intermediate::NonKind,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for NonSpecifier {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::NonSpecifier
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.quality as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "is not:")?;
        out.push_final_branch()?;
        self.quality.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "non specifier"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for NonSpecifier {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for NonSpecifier {
    fn default() -> Self {
        Self {
            quality: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
