use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A condition that is met when a given permanent *carried* a given number of counters.
///
/// This is the past tense sibling of [`super::ConditionPermanentHasCounters`], and it exists for
/// the same reason [`super::ConditionEventOccured`] sits beside
/// [`super::ConditionEventHappens`]: a condition node carries no tense, so reading "had" with the
/// present rule would say that the permanent carries the counters *now*. The wording is the
/// dies-trigger idiom -- "when this creature dies, if it had a +1/+1 counter on it, draw a card",
/// "whenever a creature you control leaves the battlefield, if it had counters on it, put those
/// counters on ~" -- where the permanent is gone by the time the condition is checked and the
/// answer comes from its last known information [CR 608.2h].
///
/// The amount is a whole [`crate::ability_tree::number::Number`], as on the present sibling, so
/// "had a +1/+1 counter on it" and "had two or more +1/+1 counters on it" are the same condition
/// written with a different count.
///
/// The kind is a [`ConditionCounterKind`] rather than a bare
/// [`boseiju_lexer::terminal::Counter`], because this wording is the one the corpus writes
/// without naming a kind at all: "if it had counters on it" is the most common spelling of the
/// whole family. The present sibling still takes a bare counter, which is all its own wordings
/// ever name.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "condition", label = "permanent had counters")]
#[derive(Default)]
pub struct ConditionPermanentHadCounters {
    pub permanent: crate::ability_tree::object::PassivePermanent,
    pub amount: crate::ability_tree::number::Number,
    pub counter: ConditionCounterKind,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

/// The kind of counter a condition asks about: either a stated kind, as in "if it had a +1/+1
/// counter on it", or no kind at all, as in "if it had counters on it".
///
/// The same two readings
/// [`crate::ability_tree::deed::remove_counters::RemovableCounterKind`] carries on the removal
/// side, kept apart from it because that node is about which counters an effect takes off a
/// permanent and this one is about which counters a condition looks for.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConditionCounterKind {
    AnyCounter {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    NewCounter(boseiju_lexer::terminal::Counter),
}

impl Node for ConditionCounterKind {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ConditionCounterKind
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        match self {
            Self::AnyCounter { .. } => {
                let node_id = crate::NodeKind::AnyCounter;
                let child = crate::dummy_terminal::TreeNodeDummyTerminal::new(node_id);
                children.push(child as &dyn Node)
            }
            Self::NewCounter(counter) => children.push(counter as &dyn Node),
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "counter kind:")?;
        out.push_final_branch()?;
        match self {
            Self::AnyCounter { .. } => write!(out, "any kind of counter")?,
            Self::NewCounter(counter) => counter.display(out)?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "condition counter kind"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ConditionCounterKind {
    fn span(&self) -> boseiju_span::Span {
        match self {
            Self::AnyCounter { span } => *span,
            Self::NewCounter(child) => child.span(),
        }
    }
}

impl Default for ConditionCounterKind {
    fn default() -> Self {
        Self::AnyCounter {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
