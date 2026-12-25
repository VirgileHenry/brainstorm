use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Deed for counters a *player* gets, as in "you get {E}{E}.", "each opponent gets a poison
/// counter." or "that player gets two poison counters."
///
/// The sibling of `put_counters::PutCounters`, which puts counters on a permanent: energy,
/// experience, poison and rad counters are not on an object at all [CR 122.1a], they are on a
/// player, so they need their own subject. The counter kind is shared with `put_counters` rather
/// than redeclared -- it is the same vocabulary, only the thing it sits on differs.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetCounters<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub player: crate::ability_tree::player::PlayerReference<Q>,
    pub amount: crate::ability_tree::number::Number,
    pub counter: crate::ability_tree::deed::put_counters::CounterKind,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> crate::Node for GetCounters<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::GetCounters)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.player as &dyn Node);
        children.push(&self.amount as &dyn Node);
        children.push(&self.counter as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "get counters:")?;
        out.push_inter_branch()?;
        write!(out, "player:")?;
        out.push_final_branch()?;
        self.player.display(out)?;
        out.pop_branch();
        out.next_inter_branch()?;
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
        "get counters imperative"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for GetCounters<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for GetCounters<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn default() -> Self {
        Self {
            player: Default::default(),
            amount: Default::default(),
            counter: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

pub type GetCountersActive = GetCounters<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type GetCountersPassive = GetCounters<crate::ability_tree::quantifier::PassiveQuantifier>;
