/// A continuous effect forbidding a deed from happening at all.
///
/// "Target creature can't block this turn." changes nothing *about* the
/// creature -- it is the game that is not allowed to let it block -- so this is
/// a rule modification, the same family as
/// [`super::CreatureCantDoAction`] rather than an object modification.
///
/// It holds a whole [`crate::ability_tree::deed::ActiveFormDeed`], not a
/// restricted action of its own, because `Deed<F>` is already generic over the
/// quantifier form: "target creature can't block" is `Deed::Blocks` with an
/// active quantifier, and "target creature can't be blocked" is
/// `Deed::BecomesBlocked` -- the passive voice that names the attacker and
/// leaves the blocker unsaid. Every other "can't" the corpus writes ("can't
/// attack", "can't be countered", "can't draw more than one card") is likewise
/// a deed the vocabulary already knows, so the family needs no new participant
/// node for each new wording.
///
/// `CreatureCantDoAction` is the passive-subject sibling: it holds a
/// `CreatureAction`, whose participants are all passive creatures, which is
/// what "this creature can't block." wants. The quantifier families do not
/// correspond -- "all" has no active form and "target" no passive one -- so the
/// two nodes say the same thing about different subjects rather than one
/// subsuming the other.
///
/// The deed is boxed because `Deed` is large and `ModifyRuleEffect` would
/// otherwise carry it inline.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "modify rule effect", label = "deed can't happen effect")]
pub struct DeedCantHappenEffect {
    pub deed: Box<crate::ability_tree::deed::ActiveFormDeed>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for DeedCantHappenEffect {
    fn default() -> Self {
        Self {
            deed: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
