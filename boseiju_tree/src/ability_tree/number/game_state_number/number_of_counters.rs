use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// The number of counters of one kind sitting on an object.
///
/// This is the count behind both "the number of +1/+1 counters on it" and "for each oil
/// counter on this creature": the two wordings read the same thing off the board, so they
/// build the same node.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberOfCounters {
    pub counter: boseiju_lexer::terminal::Counter,
    /* Boxed because a permanent reference can itself hold a number, which closes a layout
     * cycle back onto [`crate::ability_tree::number::Number`]. */
    pub object: Box<crate::ability_tree::object::ActivePermanent>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for NumberOfCounters {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::NumberOfCounters
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.counter as &dyn Node);
        children.push(self.object.as_ref() as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "number of counters:")?;
        out.push_inter_branch()?;
        write!(out, "counter:")?;
        out.push_final_branch()?;
        self.counter.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "on:")?;
        out.push_final_branch()?;
        self.object.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "number of counters"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for NumberOfCounters {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for NumberOfCounters {
    fn default() -> Self {
        Self {
            counter: Default::default(),
            object: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
