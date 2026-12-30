use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Having one or more Auras attached: "as long as this creature **is enchanted**, it gets +2/+2"
/// (Thran Golem), "whenever ~ attacks, **if it's enchanted**, exile target permanent" (Krond the
/// Dawn-Clad).
///
/// Not a status the way tapped and untapped are [CR 110.5] -- what makes a permanent enchanted is
/// another object being attached to it [CR 303.4] -- but the text writes it in exactly the same
/// place and asks exactly the same kind of question, "is this permanent in this condition right
/// now", so it is the same node family rather than a reading of its own.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[derive(Default)]
pub struct PermanentEnchantedState {
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for PermanentEnchantedState {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::PermanentEnchantedState
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        arrayvec::ArrayVec::new()
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "enchanted state")
    }

    fn node_tag(&self) -> &'static str {
        "enchanted state"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for PermanentEnchantedState {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}
