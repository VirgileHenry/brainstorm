use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// "the rest" -- the objects of a set the sentence before it introduced that the sentence before
/// it did *not* take.
///
/// "reveal the top four cards of your library. put all goblin cards revealed this way into your
/// hand and **the rest** on the bottom of your library in any order." names the four revealed
/// cards minus the goblin cards among them.
///
/// It is an anaphor, like [`super::PreviouslyMentionned`], and it carries nothing for the same
/// reason: both the set and the part already taken out of it are written by the sentences around
/// it, not here. What makes it its own node rather than that one is that the two point at
/// different things -- "those cards" is the whole antecedent and "the rest" is its complement --
/// and a reader of the tree has no way to recover the difference once it is gone.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[derive(Default)]
pub struct TheRest {
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for TheRest {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::TheRest
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        arrayvec::ArrayVec::new()
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "the rest")
    }

    fn node_tag(&self) -> &'static str {
        "the rest"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for TheRest {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

/* Needed so that this anaphor can sit in a tuple variant of an enum that derives `Idris`, the way
 * [`super::PreviouslyMentionned`] already does. */
impl idris::Idris for TheRest {
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        std::any::type_name::<Self>()
    }
}
