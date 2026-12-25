/// The number of cards matching a card reference, as in "the number of cards in your hand".
///
/// This is the card sibling of [`super::NumberOfPermanents`] and
/// [`super::NumberOfActivePermanents`], and it holds a bare
/// [`crate::ability_tree::object::specified_object::SpecifiedCard`] rather than a quantified
/// card reference: "the number of" *is* the quantification, so the noun phrase it counts is
/// always a bare plural ("cards in your hand", "creature cards in all graveyards") and carries
/// no quantifier of its own.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "number of cards", label = "number of cards")]
pub struct NumberOfCards {
    pub card: crate::ability_tree::object::specified_object::SpecifiedCard,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for NumberOfCards {
    fn default() -> Self {
        Self {
            card: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
