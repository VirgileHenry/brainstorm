use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// The player the surrounding ability has just referred to, as in "target
/// opponent reveals **their** hand" or "that player puts it on top of **their**
/// library".
///
/// This is the player-side counterpart of
/// [`crate::ability_tree::object::PreviouslyMentionned`]: an anaphor, carrying
/// no description of its own, resolved against whichever player the ability
/// named before it. It is a sibling of [`crate::ability_tree::player::You`]
/// rather than a specifier, because "their" fills exactly the slot "your" does
/// and carries its count the same way. See D-020.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Them {
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for Them {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::Them
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        arrayvec::ArrayVec::new_const()
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "them")
    }

    fn node_tag(&self) -> &'static str {
        "them"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for Them {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl idris::Idris for Them {
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        std::any::type_name::<Self>()
    }
}

impl Default for Them {
    fn default() -> Self {
        Self {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
