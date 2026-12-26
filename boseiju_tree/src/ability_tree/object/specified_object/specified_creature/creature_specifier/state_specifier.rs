use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A combat state used as a specifier on a creature noun: the "attacking" of "attacking creature",
/// the "blocking" of "destroy target attacking or blocking creature".
///
/// This is `StateSpecifier`'s shape -- a status word written before the noun it restricts -- for
/// the states only a creature can be in [CR 506.3, CR 509.1], which is why it is a creature
/// specifier rather than a common one.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatureStateSpecifier {
    pub state: crate::ability_tree::state::CreatureState,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for CreatureStateSpecifier {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::CreatureStateSpecifier
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.state as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "is in state:")?;
        out.push_final_branch()?;
        self.state.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "creature state specifier"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for CreatureStateSpecifier {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for CreatureStateSpecifier {
    fn default() -> Self {
        Self {
            state: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
