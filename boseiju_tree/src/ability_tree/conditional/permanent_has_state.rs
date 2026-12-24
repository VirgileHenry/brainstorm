use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A condition that is met when a given permanent currently has a given permanent state.
///
/// For example, "as long as it's untapped" or "if that artifact is tapped".
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConditionPermanentHasState {
    pub permanent: crate::ability_tree::object::PassivePermanent,
    pub state: crate::ability_tree::state::PermanentState,
    pub has_state: bool,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for ConditionPermanentHasState {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ConditionPermanentHasState
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.permanent as &dyn Node);
        children.push(&self.state as &dyn Node);
        children
    }

    fn data(&self) -> Option<crate::AbTreeNodeData> {
        Some(crate::AbTreeNodeData::Boolean { value: self.has_state })
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "permanent has state:")?;
        out.push_inter_branch()?;
        self.permanent.display(out)?;
        out.next_final_branch()?;
        self.state.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "permanent has state"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ConditionPermanentHasState {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for ConditionPermanentHasState {
    fn default() -> Self {
        Self {
            permanent: Default::default(),
            state: Default::default(),
            has_state: false,
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
