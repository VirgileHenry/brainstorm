/// Player action that sets up a delayed triggered ability.
///
/// "exile it at the beginning of the next end step." and "at the beginning of the next end step,
/// return that creature to its owner's hand." do not do anything when they resolve: they create
/// a delayed triggered ability that waits for the instant and then does the deed [CR 603.7]. So
/// the action is *generating* the ability, exactly as its sibling
/// [`super::generate_continuous_effect::GenerateContinuousEffect`] generates an effect, and the
/// ability it generates is the whole payload.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(
    tag = "generate delayed triggered ability",
    kind = GenerateDelayedTriggeredAbilityImperative,
    label = "generate delayed triggered ability"
)]
pub struct GenerateDelayedTriggeredAbility {
    pub ability: crate::ability_tree::ability::triggered::DelayedTriggerAbility,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for GenerateDelayedTriggeredAbility {
    fn default() -> Self {
        Self {
            ability: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
