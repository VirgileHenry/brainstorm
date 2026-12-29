use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Permanent enters the battlfield deed.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
pub struct EntersTheBattlefield {
    /// The permanent that enters the battlfield.
    ///
    /// This can only ever be a passive reference.
    pub permanent: crate::ability_tree::object::PassivePermanent,
    /// Who the permanent enters under the control of, when the text says so: "a land enter the
    /// battlefield under your control", "an artifact enter the battlefield under their control".
    ///
    /// `None` for the plain "<permanent> enters the battlefield", which is every other spelling
    /// of the deed -- a permanent entering says nothing about whose it becomes unless the clause
    /// is written, exactly as on
    /// [`crate::ability_tree::deed::move_card::MoveCard::controller`].
    pub controller: Option<crate::ability_tree::player::ActivePlayerReference>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for EntersTheBattlefield {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::PayLife)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.permanent as &dyn Node);
        if let Some(controller) = &self.controller {
            children.push(controller as &dyn Node);
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "enters the battlefield:")?;
        match &self.controller {
            None => {
                out.push_final_branch()?;
                write!(out, "permanent:")?;
                out.push_final_branch()?;
                self.permanent.display(out)?;
                out.pop_branch();
                out.pop_branch();
            }
            Some(controller) => {
                out.push_inter_branch()?;
                write!(out, "permanent:")?;
                out.push_final_branch()?;
                self.permanent.display(out)?;
                out.pop_branch();
                out.next_final_branch()?;
                write!(out, "controller:")?;
                out.push_final_branch()?;
                controller.display(out)?;
                out.pop_branch();
                out.pop_branch();
            }
        }
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "enters the battlefield"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for EntersTheBattlefield {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}
