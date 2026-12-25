/// A continuous effect that changes a player's maximum hand size.
///
/// Maximum hand size is a rule, not a characteristic of an object (CR 402.2),
/// so "you have no maximum hand size." and "your maximum hand size is eight."
/// are rule modifications rather than object modifications: there is nothing
/// about the permanent printing them that changes.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "modify rule effect", label = "maximum hand size effect")]
pub struct MaximumHandSizeEffect {
    pub player: crate::ability_tree::player::ActivePlayerReference,
    #[node(label = "maximum hand size")]
    pub size: MaximumHandSize,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for MaximumHandSizeEffect {
    fn default() -> Self {
        Self {
            player: Default::default(),
            size: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// What a player's maximum hand size becomes.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "modify rule effect", label = "value")]
pub enum MaximumHandSize {
    /// "you have **no** maximum hand size."
    Unlimited(NoMaximumHandSize),
    /// "your maximum hand size is **eight**.", and every other number the game
    /// can name -- "equal to the number of hour counters on this enchantment"
    /// is the same wording with a game state number in it.
    Exactly(crate::ability_tree::number::Number),
}

impl Default for MaximumHandSize {
    fn default() -> Self {
        Self::Unlimited(Default::default())
    }
}

/// A player with no maximum hand size at all, who discards nothing in cleanup.
///
/// It carries no number, only the words it was written as, so that the span of
/// the effect still covers them.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "modify rule effect", label = "no maximum hand size")]
pub struct NoMaximumHandSize {
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for NoMaximumHandSize {
    fn default() -> Self {
        Self {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
