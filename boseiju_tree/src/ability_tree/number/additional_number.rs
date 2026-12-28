use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A count said relative to the count that would otherwise apply: "an
/// **additional** +1/+1 counter", "draw an **additional** card", "two
/// **additional** cards".
///
/// "Additional" is not a quantity of its own -- it says that whatever happens
/// happens this many times *more* than it already would, which is why "each
/// other creature you control enters with an additional +1/+1 counter on it."
/// is not the same statement as "… enters with a +1/+1 counter on it." So it
/// belongs in [`super::Number`] beside [`super::OrMoreNumber`] and
/// [`super::UpToNumber`], which are the other two readings that bound or shift
/// a count rather than being one, and it wraps whatever number the text spelled
/// out after the word.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdditionalNumber {
    pub amount: Box<crate::ability_tree::number::Number>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for AdditionalNumber {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::NumberAdditionalNumber
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new();
        children.push(self.amount.as_ref() as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "additional:")?;
        out.push_final_branch()?;
        self.amount.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "additional number"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for AdditionalNumber {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl idris::Idris for AdditionalNumber {
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        "additional"
    }
}

impl Default for AdditionalNumber {
    fn default() -> Self {
        Self {
            amount: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
