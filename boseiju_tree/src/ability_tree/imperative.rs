use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// An imperative is an instruction a player must follow.
/// It represents something that shall be done.
///
/// At the structure level, an imperative is a deed with an active form.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imperative {
    pub action: crate::ability_tree::player_action::PlayerAction,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for Imperative {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::Imperative
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.action as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "imperative:")?;
        out.push_final_branch()?;
        write!(out, "action:")?;
        out.push_final_branch()?;
        self.action.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "imperative"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for Imperative {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for Imperative {
    fn default() -> Self {
        Self {
            action: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
