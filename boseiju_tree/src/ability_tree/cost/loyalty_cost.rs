use crate::ability_tree::number::Number;

/// The loyalty symbol in the cost of a planeswalker's loyalty ability.
///
/// From the comprehensive rules [CR 606.1]: a loyalty ability is an activated
/// ability whose cost includes a loyalty symbol, and paying that cost means
/// putting that many loyalty counters on the permanent, or removing that many
/// from it. The corpus writes the three forms as "+2:", "−3:" and "0:".
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "cost", label = "loyalty cost:")]
pub enum LoyaltyCost {
    Add(AddLoyalty),
    Remove(RemoveLoyalty),
}

impl Default for LoyaltyCost {
    fn default() -> Self {
        Self::Add(Default::default())
    }
}

/// "+2:", and "0:" with an amount of zero.
///
/// A zero is the putting form with nothing to put [CR 606.2], which is why it
/// is not a third kind of symbol: the text writes no sign because there is no
/// direction to write.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[derive(boseiju_derive::Node)]
#[node(tag = "cost", label = "loyalty counters to put")]
pub struct AddLoyalty {
    #[node(label = "amount")]
    pub amount: Number,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

/// "−3:", "−X:".
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[derive(boseiju_derive::Node)]
#[node(tag = "cost", label = "loyalty counters to remove")]
pub struct RemoveLoyalty {
    #[node(label = "amount")]
    pub amount: Number,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}
