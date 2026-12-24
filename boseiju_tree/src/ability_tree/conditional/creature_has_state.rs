use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A condition that is met when a given creature currently has a given creature state.
///
/// For example, "as long as it's attacking" or "if that creature is blocking".
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConditionCreatureHasState {
    pub creature: crate::ability_tree::object::PassiveCreature,
    pub state: crate::ability_tree::state::CreatureState,
    pub has_state: bool,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for ConditionCreatureHasState {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ConditionCreatureHasState
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.creature as &dyn Node);
        children.push(&self.state as &dyn Node);
        children
    }

    fn data(&self) -> Option<crate::AbTreeNodeData> {
        Some(crate::AbTreeNodeData::Boolean { value: self.has_state })
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "creature has state:")?;
        out.push_inter_branch()?;
        self.creature.display(out)?;
        out.next_final_branch()?;
        self.state.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "creature has state"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ConditionCreatureHasState {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for ConditionCreatureHasState {
    fn default() -> Self {
        Self {
            creature: Default::default(),
            state: Default::default(),
            has_state: false,
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
