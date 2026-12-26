use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// An ownable zone whose owner the text does not name: "a graveyard", "any graveyard".
///
/// This is the same three zones [`super::OwnedZone`] covers -- libraries, hands, graveyards --
/// said without whose they are. "exile target card from **a graveyard**" picks one graveyard out
/// of all of them and leaves the choice to the rules, so there is no player reference to hold;
/// that is a different statement from "that player's graveyard" and from the battlefield, which
/// has no owner to begin with.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnyOwnerZone {
    pub zone: boseiju_lexer::terminal::OwnableZone,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for AnyOwnerZone {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ZoneReferenceAnyOwnerZone
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.zone as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "any owner zone:")?;
        out.push_final_branch()?;
        write!(out, "zone: ")?;
        self.zone.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "any owner zone"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for AnyOwnerZone {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl idris::Idris for AnyOwnerZone {
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        "any owner zone"
    }
}

impl Default for AnyOwnerZone {
    fn default() -> Self {
        Self {
            zone: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
