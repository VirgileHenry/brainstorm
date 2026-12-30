use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Deed to pay counters a player has, as in "{T}, pay {E}: scry 1.", "equip—pay {E}{E}." or
/// "unearth—pay eight {E}."
///
/// The payment twin of [`crate::ability_tree::deed::get_counters::GetCounters`], which is where
/// those counters come from: energy, experience and the other player counters are not on an object
/// at all [CR 122.1a], so spending them is neither a mana payment nor a counter removal from a
/// permanent -- it is its own payment, with the same amount-and-kind pair the getting side carries.
///
/// The payer is not carried, for the same reason
/// [`crate::ability_tree::deed::pay_life::PayLife`] does not carry it: the payment names its payer
/// in the statement around it -- the activated ability's controller in cost position, the "you
/// may" of an instruction -- and never in the payment itself.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
pub struct PayCounters {
    pub amount: crate::ability_tree::number::Number,
    pub counter: crate::ability_tree::deed::put_counters::CounterKind,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for PayCounters {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::PayCounters)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.amount as &dyn Node);
        children.push(&self.counter as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "pay counters:")?;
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
        "pay counters imperative"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for PayCounters {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}
