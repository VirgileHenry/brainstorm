use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Permanent leaves the battlefield deed.
///
/// The mirror of [`super::etb::EntersTheBattlefield`], and the same shape: the
/// permanent is the only participant, and it can only ever be a passive
/// reference, because nothing in the game makes a permanent leave on purpose --
/// "when this creature leaves the battlefield" is the only voice the wording has
/// (D-126).
///
/// Where the permanent goes is deliberately not recorded. A
/// leave-the-battlefield wording never says: "when ~ leaves the battlefield" is
/// one event whether the permanent was destroyed, exiled, bounced or sacrificed
/// [CR 603.6c], which is exactly what makes it a separate wording from "when ~
/// dies" or "when ~ is put into a graveyard". A
/// [`super::move_card::MoveCard`] with an unsaid destination would have said
/// something the text does not.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeavesTheBattlefield {
    /// The permanent that leaves the battlefield.
    ///
    /// This can only ever be a passive reference.
    pub permanent: crate::ability_tree::object::PassivePermanent,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for LeavesTheBattlefield {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::LeavesTheBattlefield)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.permanent as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "leaves the battlefield:")?;
        out.push_final_branch()?;
        write!(out, "permanent:")?;
        out.push_final_branch()?;
        self.permanent.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "leaves the battlefield"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for LeavesTheBattlefield {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for LeavesTheBattlefield {
    fn default() -> Self {
        Self {
            permanent: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
