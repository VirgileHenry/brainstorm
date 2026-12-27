/// A continuous effect *requiring* a deed to happen, the positive twin of
/// [`super::DeedCantHappenEffect`].
///
/// "Target creature attacks this turn if able." and "Target creature blocks
/// this turn if able." are the active-subject half of the requirement family,
/// and they stand to [`super::CreatureMustDoAction`] exactly as
/// `DeedCantHappenEffect` stands to [`super::CreatureCantDoAction`]: the
/// quantifier families do not correspond -- "target" has no passive form and
/// "all" no active one -- so the two nodes say the same thing about different
/// subjects rather than one subsuming the other.
///
/// It holds a whole [`crate::ability_tree::deed::ActiveFormDeed`] for the same
/// reason `DeedCantHappenEffect` does: `Deed<F>` already knows every verb the
/// grammar can read, so a new required wording needs no new participant node.
/// The deed is boxed because `Deed` is large and `ModifyRuleEffect` would
/// otherwise carry it inline.
///
/// `duration` is how long the requirement stands, and is the child
/// `CreatureMustDoAction` carries for the same reason: nothing sits between the
/// verb and "if able", so the duration cannot be read off the clause the way it
/// is for "target creature can't block this turn", where it follows the whole
/// effect.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "modify rule effect", label = "deed must happen effect:")]
pub struct DeedMustHappenEffect {
    #[node(label = "deed")]
    pub deed: Box<crate::ability_tree::deed::ActiveFormDeed>,
    #[node(label = "for duration")]
    pub duration: boseiju_lexer::terminal::ForwardDuration,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for DeedMustHappenEffect {
    fn default() -> Self {
        Self {
            deed: Default::default(),
            duration: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
