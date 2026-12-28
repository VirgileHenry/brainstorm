use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Which end of a zone a [`PositionInZone`] names.
///
/// Only an ordered zone has ends, and in practice that is a library (or a planar deck), so
/// these two words are the whole vocabulary: the corpus writes "the top of" and "the bottom
/// of" and nothing else. The lexer's `AdverbialPositional` also knows "back" and "just
/// beneath", but neither of those is a position *in a zone* -- "back" is where a card is put
/// face down and "just beneath" counts cards from the top -- so they are deliberately not
/// variants here.
#[derive(idris_derive::Idris)]
#[derive(idris_derive::ConstVariants)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZonePositionKind {
    Top {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    Bottom {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
}

impl Node for ZonePositionKind {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ZonePositionKindIdMarker
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let child_id = crate::NodeKind::ZonePositionKind(*self);
        let child = crate::dummy_terminal::TreeNodeDummyTerminal::new(child_id);

        let mut children = arrayvec::ArrayVec::new_const();
        children.push(child as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        match self {
            Self::Top { .. } => write!(out, "top"),
            Self::Bottom { .. } => write!(out, "bottom"),
        }
    }

    fn node_tag(&self) -> &'static str {
        "zone position kind"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ZonePositionKind {
    fn span(&self) -> boseiju_span::Span {
        match self {
            Self::Top { span } => *span,
            Self::Bottom { span } => *span,
        }
    }
}

impl Default for ZonePositionKind {
    fn default() -> Self {
        Self::Top {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// One end of an ordered zone, named where a zone is named: "put target artifact on **the
/// bottom of its owner's library**", "exile cards **from the top of your library**".
///
/// This is a [`super::ZoneReference`] rather than a child of the deeds that use it, because
/// English puts it exactly where a plain zone goes: every "put <card> into <zone>", "exile
/// <card> from <zone>" and "shuffle <zone>" rule reaches it for free, and a deed that only ever
/// takes a whole zone is none the worse for being able to take an end of one. The zone it
/// qualifies is a full `ZoneReference` and not an `OwnedZone`, so "the bottom of its owner's
/// library", "the top of that player's library" and "the top of their owners' libraries" are
/// one rule.
///
/// Boxed because `ZoneReference` reaches back to itself through this node.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PositionInZone {
    pub position: ZonePositionKind,
    pub zone: Box<super::ZoneReference>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for PositionInZone {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ZoneReferencePositionInZone
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.position as &dyn Node);
        children.push(self.zone.as_ref() as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "position in zone:")?;
        out.push_inter_branch()?;
        write!(out, "position: ")?;
        self.position.display(out)?;
        out.next_final_branch()?;
        write!(out, "zone:")?;
        out.push_final_branch()?;
        self.zone.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "position in zone"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for PositionInZone {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl idris::Idris for PositionInZone {
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        "position in zone"
    }
}

impl Default for PositionInZone {
    fn default() -> Self {
        Self {
            position: Default::default(),
            zone: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
