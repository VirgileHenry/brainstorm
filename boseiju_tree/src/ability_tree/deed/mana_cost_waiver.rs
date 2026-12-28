use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// The "without paying its mana cost" tail a cast or a play deed may carry.
///
/// CR 118.9: casting a spell "without paying its mana cost" is an alternative
/// cost of nothing -- the spell is still cast, every other cost is still paid,
/// and only the mana cost is waived. So this is not a modification *of* the
/// spell's cost the way [`CostModification`](crate::ability_tree::ability::statik::cost_modification_effect::CostModification)
/// is: nothing about the card changes, it is this one performance of the deed
/// that skips a payment, which is why it lives on the deed and not beside the
/// object.
///
/// It is a marker: the corpus writes the clause in exactly two forms, "without
/// paying its mana cost" and "without paying their mana costs", and the only
/// difference between them is number agreement with the object the deed already
/// holds. There is therefore nothing left to record once the clause is read.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManaCostWaiver {
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for ManaCostWaiver {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ManaCostWaiver
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        arrayvec::ArrayVec::new_const()
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "without paying its mana cost")
    }

    fn node_tag(&self) -> &'static str {
        "mana cost waiver"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ManaCostWaiver {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for ManaCostWaiver {
    fn default() -> Self {
        Self {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
