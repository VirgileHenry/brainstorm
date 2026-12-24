use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A player action that is performed once for each object counted by
/// a game state number.
///
/// This is the "... for each <object>" tail that multiplies the clause it is
/// attached to: "you gain 1 life for each creature you control",
/// "add {G} for each Elf you control".
///
/// The counted objects are held as a [`crate::ability_tree::number::GameStateNumber`],
/// the same node "where X is the number of <object>" uses, since both wordings
/// count the very same thing.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForEachAction {
    pub action: Box<crate::ability_tree::player_action::PlayerAction>,
    pub count: crate::ability_tree::number::GameStateNumber,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for ForEachAction {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ForEachAction
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(self.action.as_ref() as &dyn Node);
        children.push(&self.count as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "for each:")?;
        out.push_inter_branch()?;
        write!(out, "action:")?;
        out.push_final_branch()?;
        self.action.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "count:")?;
        out.push_final_branch()?;
        self.count.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "for each"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ForEachAction {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for ForEachAction {
    fn default() -> Self {
        Self {
            action: Box::new(Default::default()),
            count: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
