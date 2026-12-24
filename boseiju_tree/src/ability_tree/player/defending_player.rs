use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// The player a creature is attacking, or the controller of the planeswalker or
/// battle it is attacking.
///
/// Only meaningful while a creature is attacking, which is why oracle text only
/// uses it inside combat-restricted clauses: "this creature can't be blocked as
/// long as defending player controls an Island".
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefendingPlayer {
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for DefendingPlayer {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DefendingPlayer
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        arrayvec::ArrayVec::new_const()
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "defending player")
    }

    fn node_tag(&self) -> &'static str {
        "defending player"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for DefendingPlayer {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl idris::Idris for DefendingPlayer {
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        std::any::type_name::<Self>()
    }
}

impl Default for DefendingPlayer {
    fn default() -> Self {
        Self {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
