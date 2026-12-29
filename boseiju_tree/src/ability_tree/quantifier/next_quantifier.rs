use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// "the next", as in "the next spell you cast this turn has convoke".
///
/// An ordinal quantifier: it does not count a set that already exists the way
/// [`crate::ability_tree::quantifier::CountQuantifier`] does, it picks the first object to come
/// after the ability resolves \[CR 611.2c\]. The set it draws from is empty when the effect is
/// created, which is why neither "all" nor a flat count of one can stand in for it.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
pub struct NextQuantifier {
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for NextQuantifier {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::QuantifierNext
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        arrayvec::ArrayVec::new_const()
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "the next")
    }

    fn node_tag(&self) -> &'static str {
        "the next"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for NextQuantifier {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl idris::Idris for NextQuantifier {
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        std::any::type_name::<Self>()
    }
}
