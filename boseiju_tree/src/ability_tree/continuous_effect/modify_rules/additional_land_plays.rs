/// A continuous effect that raises how many lands a player may play.
///
/// "You may play an additional land on each of your turns." and "You may play
/// up to three additional lands this turn." do not permit a deed the rules
/// forbid -- playing a land is already legal -- they raise the *limit* on how
/// many times it may be done (CR 305.2, 505.5b). That limit is a rule, not a
/// characteristic of any object, so this belongs beside
/// [`super::MaximumHandSizeEffect`] rather than beside
/// [`super::DeedMayHappenEffect`]: the "may" of this wording is the "may" of a
/// raised allowance, and a player who never uses it has still had the rule
/// changed under them.
///
/// It is also why the land itself is not a child. Every printing says exactly
/// "<n> additional land(s)" with no reference to which land, because there is
/// no land to point at yet -- what the effect names is a number of extra plays.
///
/// The count is a whole [`crate::ability_tree::number::Number`] so that "an",
/// "two", "up to three" and "X" are all the same shape, which is what the
/// corpus writes.
///
/// Whose turns the extra plays are available on is not recorded here. "You may
/// play an additional land on each of your turns." writes it as a trailing
/// clause that `continuous_effect.rs` reads into the wrapping effect's
/// condition, exactly as the fronted "during your turn, <effect>" wording is
/// read, and "you may play an additional land this turn." writes a duration
/// instead, which the generated continuous effect above it carries.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "modify rule effect", label = "additional land plays effect:")]
pub struct AdditionalLandPlaysEffect {
    #[node(label = "player")]
    pub player: crate::ability_tree::player::ActivePlayerReference,
    #[node(label = "additional land plays")]
    pub count: crate::ability_tree::number::Number,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for AdditionalLandPlaysEffect {
    fn default() -> Self {
        Self {
            player: Default::default(),
            count: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
