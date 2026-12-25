use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A condition that is met when a given event happens, with no timeframe attached.
///
/// This is the present tense sibling of [`super::ConditionEventOccured`]: where
/// "if a creature died this turn" asks whether something *already happened*,
/// "unless an opponent sacrifices a land" asks whether a player *does it now*,
/// as the effect resolves. The two readings are distinct, so they are distinct
/// conditions rather than one condition with an optional timeframe.
///
/// Examples are "unless an opponent sacrifices a land", "unless that player
/// discards a card" or "if you draw a card".
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConditionEventHappens {
    pub event: crate::ability_tree::event::Event,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for ConditionEventHappens {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ConditionEventHappens
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.event as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "event happens:")?;
        out.push_final_branch()?;
        self.event.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "event happens"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ConditionEventHappens {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for ConditionEventHappens {
    fn default() -> Self {
        Self {
            event: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
