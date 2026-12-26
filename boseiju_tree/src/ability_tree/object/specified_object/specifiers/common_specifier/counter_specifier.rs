use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// "with a +1/+1 counter on it", "with three or more time counters on it".
///
/// Picks out the objects carrying counters, which is not a characteristic the object has
/// [CR 109.3] but a piece of game state sitting on it -- hence a specifier of its own rather
/// than a variant of the `*CharacteristicSpecifier` enums next door.
///
/// The amount is a whole [`crate::ability_tree::number::Number`] because the article in "with a
/// +1/+1 counter" is the same "one" the rest of the grammar reads: that makes "with two +1/+1
/// counters on it" and "with three or more time counters on it" the same specifier written with
/// a different count, instead of three unrelated shapes.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CounterSpecifier {
    pub amount: crate::ability_tree::number::Number,
    pub counter: boseiju_lexer::terminal::Counter,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for CounterSpecifier {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::CounterSpecifier
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.amount as &dyn Node);
        children.push(&self.counter as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "counter specifier:")?;
        out.push_inter_branch()?;
        write!(out, "amount:")?;
        out.push_final_branch()?;
        self.amount.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "counter:")?;
        out.push_final_branch()?;
        self.counter.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "counter specifier"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for CounterSpecifier {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for CounterSpecifier {
    fn default() -> Self {
        Self {
            amount: Default::default(),
            counter: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
