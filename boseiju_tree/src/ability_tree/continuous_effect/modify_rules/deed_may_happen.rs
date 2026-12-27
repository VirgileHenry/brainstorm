/// A continuous effect *permitting* a deed the rules would otherwise forbid,
/// the third member of the family [`super::DeedCantHappenEffect`] and
/// [`super::DeedMustHappenEffect`] already cover.
///
/// "You may play lands from your graveyard." and "Until end of turn, you may
/// play that card." change nothing *about* the land or the card -- it is the
/// game that is now allowed to let the deed happen -- so this is a rule
/// modification, exactly as its two siblings are, and not an instruction to
/// anybody. Nothing is being asked of the player: a permission that is never
/// used has had no effect, which is what tells this apart from the "you may
/// <deed>" of [`MayAbility`](crate::ability_tree::statement::MayAbility),
/// where declining the choice is a step in the resolution of a spell or
/// ability.
///
/// It holds a whole [`crate::ability_tree::deed::ActiveFormDeed`] for the same
/// reason the other two do: `Deed<F>` already knows every verb the grammar can
/// read, so a new permitted wording needs no new participant node. The deed is
/// boxed because `Deed` is large and `ModifyRuleEffect` would otherwise carry
/// it inline.
///
/// Unlike `DeedMustHappenEffect` it carries no duration. "Until end of turn,
/// you may play that card." writes the duration in front of the whole clause
/// and "you may play lands from your graveyard." writes none at all, so both
/// readings are closed by the generated continuous effect that wraps this one
/// -- which is where every other undated continuous effect records how long it
/// lasts.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "modify rule effect", label = "deed may happen effect:")]
pub struct DeedMayHappenEffect {
    #[node(label = "deed")]
    pub deed: Box<crate::ability_tree::deed::ActiveFormDeed>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for DeedMayHappenEffect {
    fn default() -> Self {
        Self {
            deed: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
