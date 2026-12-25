use crate::Node;

/// An atomic cost is a single cost instruction in a compond cost.
///
/// Technically, could any imperative be a cost ?
/// But it would be weird to have some things like "draw a card: [...]"
///
/// So this is kind of a prevention gate between costs and imperatives ?
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "atomic cost", custom_display)]
pub enum AtomicCost {
    /// The discard a card ability cost: "discard a card:", "{1}, discard two cards:".
    Discard(crate::ability_tree::deed::discard::DiscardPassive),
    Life(crate::ability_tree::deed::pay_life::PayLife),
    /// The loyalty symbol of a planeswalker's loyalty ability: "+2:", "−3:".
    Loyalty(super::LoyaltyCost),
    Mana(crate::ability_tree::deed::pay_mana::PayMana),
    /// The counter removal ability cost: "remove a +1/+1 counter from ~:",
    /// "{T}, remove a charge counter from this artifact:".
    RemoveCounters(crate::ability_tree::deed::remove_counters::RemoveCountersPassive),
    Sacrifice(crate::ability_tree::deed::sacrifice::SacrificePassive),
    Tap(crate::ability_tree::deed::tap::TapPassive),
    Untap(crate::ability_tree::deed::untap::UntapPassive),
}

impl AtomicCost {
    /// Called by the derived [`Node::display`].
    fn display_node(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        match self {
            Self::Discard(child) => child.display(out),
            Self::Life(child) => child.display(out),
            Self::Loyalty(child) => child.display(out),
            Self::Mana(child) => child.display(out),
            Self::RemoveCounters(child) => child.display(out),
            Self::Sacrifice(child) => child.display(out),
            Self::Tap(child) => child.display(out),
            Self::Untap(child) => child.display(out),
        }
    }
}

impl Default for AtomicCost {
    fn default() -> Self {
        Self::Life(Default::default())
    }
}
