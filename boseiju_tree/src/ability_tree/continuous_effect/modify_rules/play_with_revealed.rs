/// A continuous effect that keeps something revealed while a player plays.
///
/// "Play with the top card of your library revealed.", "Players play with their
/// hands revealed." and "Your opponents play with their hands revealed." do not
/// permit or forbid any deed, and nothing about the permanent printing them
/// changes: what changes is which objects every player may see for as long as
/// the effect lasts. Visibility is a rule (CR 400.2, 701.17), so this belongs
/// beside [`super::MaximumHandSizeEffect`] and
/// [`super::AdditionalLandPlaysEffect`] rather than beside the object
/// modifications.
///
/// What stays revealed is a
/// [`crate::ability_tree::deed::reveal::RevealedObject`], the node the reveal
/// deed already takes, because the corpus names the same two shapes here:
/// - a card: "the top card of your library", "the top card of their libraries".
/// - a whole zone: "their hands", "your hand".
///
/// The revealing is continuous rather than an event, which is the whole
/// difference from [`crate::ability_tree::deed::reveal::Reveal`]: a player who
/// reveals a card has done something once, where a player who plays with a card
/// revealed keeps revealing whatever card takes its place.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "modify rule effect", label = "play with revealed effect")]
pub struct PlayWithRevealedEffect {
    #[node(label = "player")]
    pub player: crate::ability_tree::player::ActivePlayerReference,
    #[node(label = "revealed")]
    pub revealed: crate::ability_tree::deed::reveal::RevealedObject,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for PlayWithRevealedEffect {
    fn default() -> Self {
        Self {
            player: Default::default(),
            revealed: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
