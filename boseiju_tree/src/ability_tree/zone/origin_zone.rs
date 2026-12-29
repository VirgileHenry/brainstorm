use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// The zone a moved object was in before the move, said with "back" and nothing else.
///
/// "look at the top three cards of your library, then put them **back** in any order." names no
/// destination: the cards go to the zone the sentence before took them out of. That is a real
/// destination, not an unsaid one, so it is its own zone reference rather than the
/// [`super::Anywhere`] that means "the text did not say".
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
pub struct OriginZone {
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for OriginZone {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ZoneReferenceOriginZone
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        arrayvec::ArrayVec::new()
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "the zone it came from")
    }

    fn node_tag(&self) -> &'static str {
        "zone of origin"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for OriginZone {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl idris::Idris for OriginZone {
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        std::any::type_name::<Self>()
    }
}
