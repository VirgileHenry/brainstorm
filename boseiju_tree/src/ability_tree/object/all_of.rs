use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A reference that refers to every one of several references at once.
///
/// This is the "and" counterpart of [`super::OneAmong`]: "target creature and
/// target land" names two objects and both of them are affected, where "target
/// creature or target land" names one of two and only the chosen one is. The
/// two readings never collapse — a coordinated subject such as "artifacts and
/// lands enter tapped" is the union of two sets, an alternative is a choice —
/// so they are two nodes rather than one.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllOf<T: Node> {
    pub references: crate::HeapArrayVec<T, MAX_CHILDREN_PER_NODE>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<T: Node> Node for AllOf<T> {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::AllOf
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        for reference in self.references.iter() {
            children.push(reference as &dyn Node);
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "all of:")?;
        for (i, reference) in self.references.iter().enumerate() {
            if i == self.references.len() - 1 {
                out.push_final_branch()?;
            } else {
                out.push_inter_branch()?;
            }
            reference.display(out)?;
            out.pop_branch();
        }
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "all of reference"
    }
}

#[cfg(feature = "spanned_tree")]
impl<T: Node> boseiju_span::Spanned for AllOf<T> {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<T: Node> Default for AllOf<T> {
    fn default() -> Self {
        Self {
            references: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
