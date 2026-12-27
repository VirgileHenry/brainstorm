use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// The amount an earlier clause of the same ability named, written "that many" or "that much":
/// "whenever you gain life, draw that many cards.", "sacrifice any number of lands, then add
/// that much {c}."
///
/// The node has no children on purpose. The amount it stands for is not written again where
/// the words appear -- it is the amount of the ability's triggering event or of the clause
/// before it -- so there is nothing underneath to hold, exactly as for [`super::AnyNumber`].
/// What it refers back to is read from the ability around it.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThatManyNumber {
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for ThatManyNumber {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::NumberThatManyNumber
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        arrayvec::ArrayVec::new()
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "that many")
    }

    fn node_tag(&self) -> &'static str {
        "that many"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ThatManyNumber {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl idris::Idris for ThatManyNumber {
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        std::any::type_name::<Self>()
    }
}

impl Default for ThatManyNumber {
    fn default() -> Self {
        Self {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
