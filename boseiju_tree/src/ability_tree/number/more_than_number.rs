use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A number that can be anything strictly above some value: "more than one".
///
/// The open-bounded sibling of [`super::OrMoreNumber`], and not the same number: "one or more"
/// admits one and "more than one" does not. Kept as its own node rather than folded into
/// `OrMoreNumber` with an incremented minimum, because the increment is arithmetic the text does
/// not write -- and could not be written at all when the bound is an [`super::XNumber`].
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoreThanNumber {
    /// The value the count has to exceed, which is itself excluded.
    pub exceeded: Box<crate::ability_tree::number::Number>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for MoreThanNumber {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::NumberMoreThanNumber
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(self.exceeded.as_ref() as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "more than:")?;
        out.push_final_branch()?;
        self.exceeded.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "more than number"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for MoreThanNumber {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl idris::Idris for MoreThanNumber {
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        "more than"
    }
}
