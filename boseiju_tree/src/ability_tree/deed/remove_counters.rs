use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

const MAX_COUNTER_AMOUNT: usize = MAX_CHILDREN_PER_NODE - 1;

/// Deed for counters that are removed from permanents.
///
/// Mirrors [`crate::ability_tree::deed::put_counters::PutCounters`], which is
/// the same shape the other way round: an object the counters come off, and a
/// list of amount-and-kind pairs.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoveCounters<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub object: crate::ability_tree::object::Permanent<Q>,
    pub counters: crate::HeapArrayVec<RemovableCounterOnPermanent, MAX_COUNTER_AMOUNT>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> Node for RemoveCounters<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::RemoveCounters)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.object as &dyn Node);
        for counter in self.counters.iter() {
            children.push(counter as &dyn Node);
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "remove counters:")?;
        out.push_inter_branch()?;
        write!(out, "from object:")?;
        out.push_final_branch()?;
        self.object.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "counters:")?;
        for (i, counter) in self.counters.iter().enumerate() {
            if i == self.counters.len() - 1 {
                out.push_final_branch()?;
            } else {
                out.push_inter_branch()?;
            }
            counter.display(out)?;
            out.pop_branch();
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "remove counters"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for RemoveCounters<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for RemoveCounters<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
    Q: Default,
{
    fn default() -> Self {
        Self {
            object: Default::default(),
            counters: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

pub type RemoveCountersActive = RemoveCounters<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type RemoveCountersPassive = RemoveCounters<crate::ability_tree::quantifier::PassiveQuantifier>;

/// An amount and a kind of counters to be removed from a permanent.
///
/// The twin of [`crate::ability_tree::deed::put_counters::CounterOnPermanent`],
/// distinct from it because the kind may be left unstated on the removal side.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemovableCounterOnPermanent {
    pub amount: crate::ability_tree::number::Number,
    pub counter: RemovableCounterKind,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for RemovableCounterOnPermanent {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::RemovableCounterOnPermanent
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.amount as &dyn Node);
        children.push(&self.counter as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "counter on permanent:")?;
        out.push_inter_branch()?;
        write!(out, "amount:")?;
        out.push_final_branch()?;
        self.amount.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "of counter:")?;
        out.push_final_branch()?;
        self.counter.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "removable counter from permanent"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for RemovableCounterOnPermanent {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

/// Kind of counter that is removed from a permanent.
///
/// Either a stated kind, as in "remove a charge counter from ~", or no kind at
/// all, as in "remove a counter from target permanent" — a reading the put side
/// has no use for, since counters are always put on by name.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemovableCounterKind {
    AnyCounter {
        #[cfg(feature = "spanned_tree")]
        span: boseiju_span::Span,
    },
    NewCounter(boseiju_lexer::terminal::Counter),
}

impl Node for RemovableCounterKind {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::RemovableCounterKind
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        match self {
            Self::AnyCounter { .. } => {
                let node_id = crate::NodeKind::PreviouslyMentionnedCounter;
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
        "removable counter kind"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for RemovableCounterKind {
    fn span(&self) -> boseiju_span::Span {
        match self {
            Self::AnyCounter { span } => *span,
            Self::NewCounter(child) => child.span(),
        }
    }
}

impl Default for RemovableCounterKind {
    fn default() -> Self {
        Self::AnyCounter {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
