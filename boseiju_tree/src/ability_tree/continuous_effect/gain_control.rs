/// A continuous effect that changes who controls a permanent [CR 613.1b, layer 2].
///
/// "gain control of target creature until end of turn." and "enchanted creature's controller
/// gains control of ~." are one construction, not two: both say that from now on a given player
/// controls a given permanent. Which of the two the card is -- a control change that lasts as
/// long as the permanent is on the battlefield, or one generated for a turn -- is carried above
/// this node, exactly as it is for "<permanent> is/becomes <colors>" and for damage prevention:
/// a bare continuous effect becomes a static ability, and one followed by a duration becomes a
/// [`crate::ability_tree::player_action::generate_continuous_effect::GenerateContinuousEffect`].
/// So no duration is recorded here, and "until end of turn", "this turn" and "for as long as
/// <condition>" all come from the rules above.
///
/// The controller is not optional, because every wording names one: the imperative "gain control
/// of target creature." names "you" by leaving it out, which the rule writes back as an empty
/// [`crate::ability_tree::player::You`] the way the implicit "you" of "draw a card" is written
/// back.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "gain control effect", label = "gain control")]
pub struct GainControlEffect {
    /// Who ends up controlling the permanent: "you" for the imperative, "target player" for
    /// "target player gains control of ~.".
    pub controller: crate::ability_tree::player::ActivePlayerReference,
    /// The permanent whose control changes: "target creature", "all permanents you own",
    /// "this artifact".
    pub object: crate::ability_tree::object::ActivePermanent,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for GainControlEffect {
    fn default() -> Self {
        Self {
            controller: Default::default(),
            object: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
