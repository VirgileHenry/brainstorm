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
    /// The zone change ability cost: "{T}, exile this artifact:", "{1}{G}, exile two cards
    /// from your graveyard:", "evoke—exile a red card from your hand."
    ///
    /// A move is not restricted to exile: "put a card from your hand on the bottom of your
    /// library" is the same cost with another destination, which is why this holds the whole
    /// move deed rather than naming the zone here.
    MoveCard(crate::ability_tree::deed::move_card::MoveCardPassive),
    /// The counter removal ability cost: "remove a +1/+1 counter from ~:",
    /// "{T}, remove a charge counter from this artifact:".
    RemoveCounters(crate::ability_tree::deed::remove_counters::RemoveCountersPassive),
    /// The counter placement ability cost, the mirror of [`Self::RemoveCounters`]:
    /// "{T}, put a page counter on this artifact:",
    /// "cumulative upkeep—put a -1/-1 counter on this creature."
    PutCounters(crate::ability_tree::deed::put_counters::PutCountersPassive),
    Sacrifice(crate::ability_tree::deed::sacrifice::SacrificePassive),
    Tap(crate::ability_tree::deed::tap::TapPassive),
    Untap(crate::ability_tree::deed::untap::UntapPassive),
    /// The counter payment ability cost: "{T}, pay {E}: scry 1.", "equip—pay {E}{E}.",
    /// "unearth—pay eight {E}".
    ///
    /// Not a [`Self::RemoveCounters`]: the counters paid here are the ones a *player* has, which
    /// are on no object at all [CR 122.1a], so there is no permanent for that deed to name.
    /// Appended last so that no already-exported node kind id moves.
    Counters(crate::ability_tree::deed::pay_counters::PayCounters),
}

impl AtomicCost {
    /// Called by the derived [`Node::display`].
    fn display_node(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        match self {
            Self::Discard(child) => child.display(out),
            Self::Life(child) => child.display(out),
            Self::Loyalty(child) => child.display(out),
            Self::Mana(child) => child.display(out),
            Self::MoveCard(child) => child.display(out),
            Self::RemoveCounters(child) => child.display(out),
            Self::PutCounters(child) => child.display(out),
            Self::Sacrifice(child) => child.display(out),
            Self::Tap(child) => child.display(out),
            Self::Untap(child) => child.display(out),
            Self::Counters(child) => child.display(out),
        }
    }
}

impl Default for AtomicCost {
    fn default() -> Self {
        Self::Life(Default::default())
    }
}
