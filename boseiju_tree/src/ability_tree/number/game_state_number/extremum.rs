use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Which end of a set of amounts a superlative picks: "the **greatest** power among creatures you
/// control", "the **least** power among creatures they control".
///
/// "highest" and "lowest" fold into the two variants below rather than getting variants of their
/// own. Oracle text picks between the two pairs by what is being compared — "greatest" for a
/// power or a mana value, "highest" for a life total — and the comparison itself is the same
/// one either way, in the same way `CardProperty::ManaValue` already covers both "mana value"
/// and the older "mana cost".
#[derive(idris_derive::Idris)]
#[derive(idris_derive::ConstVariants)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Extremum {
    /// "the greatest power among ...", "the highest life total among ...".
    Greatest {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    /// "the least power among ...", "the lowest life total among ...".
    Least {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
}

impl Node for Extremum {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ExtremumIdMarker
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let child_id = crate::NodeKind::Extremum(*self);
        let child = crate::dummy_terminal::TreeNodeDummyTerminal::new(child_id);

        let mut children = arrayvec::ArrayVec::new_const();
        children.push(child as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "extremum:")?;
        out.push_final_branch()?;
        match self {
            Self::Greatest { .. } => write!(out, "greatest")?,
            Self::Least { .. } => write!(out, "least")?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "extremum"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for Extremum {
    fn span(&self) -> boseiju_span::Span {
        match self {
            Self::Greatest { span } => *span,
            Self::Least { span } => *span,
        }
    }
}

impl Default for Extremum {
    fn default() -> Self {
        Self::Greatest {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
