use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// "the other" -- the single object of a two-object set the sentence before it introduced that the
/// sentence before it did *not* take.
///
/// "look at the top two cards of your library. put one of them into your hand and **the other** on
/// the bottom of your library." (Sleight of Hand) names the one of the two revealed cards that did
/// not go to hand.
///
/// It is an anaphor, like [`super::TheRest`], and it carries nothing for the same reason: both the
/// set and the part already taken out of it are written by the sentences around it, not here. What
/// makes it its own node rather than that one is the count: "the rest" is however many are left and
/// "the other" says exactly one is, which is a fact about the sentence a reader of the tree cannot
/// recover once the two are collapsed.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[derive(Default)]
pub struct TheOther {
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for TheOther {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::TheOther
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        arrayvec::ArrayVec::new()
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "the other")
    }

    fn node_tag(&self) -> &'static str {
        "the other"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for TheOther {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

/* Needed so that this anaphor can sit in a tuple variant of an enum that derives `Idris`, the way
 * [`super::TheRest`] already does. */
impl idris::Idris for TheOther {
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        std::any::type_name::<Self>()
    }
}
