use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// The number of permanents matching an actively quantified permanent reference.
///
/// This is the counted sibling of
/// [`super::NumberOfPermanents`]: the latter counts a passively quantified
/// reference, as in "the number of creatures you control", while this one counts
/// an actively quantified one, as in "each creature you control" — the quantifier
/// "each" lexes as the active [`crate::ability_tree::quantifier::All`].
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberOfActivePermanents {
    pub permanent: crate::ability_tree::object::ActivePermanent,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for NumberOfActivePermanents {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::NumberOfActivePermanents
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.permanent as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "number of permanents:")?;
        out.push_final_branch()?;
        self.permanent.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "number of permanents"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for NumberOfActivePermanents {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for NumberOfActivePermanents {
    fn default() -> Self {
        Self {
            permanent: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
