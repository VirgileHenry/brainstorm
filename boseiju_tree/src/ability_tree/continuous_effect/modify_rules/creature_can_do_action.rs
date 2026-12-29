/// A creature action the effect allows beyond what the rules allow: "this creature can block any
/// number of creatures.", "this creature can block an additional creature each combat."
///
/// The permission sibling of [`super::CreatureCantDoAction`],
/// [`super::CreatureMustDoAction`] and [`super::CreatureCanOnlyDoAction`]: it forbids nothing,
/// requires nothing and narrows nothing. What it says is that the subject may take the action
/// with *more* participants than CR 509.1b would let it.
///
/// It needs no number of its own. The participant slot of a creature action holds a
/// [`crate::ability_tree::object::PassiveCreature`], which carries its own quantifier, so "any
/// number of creatures" and "an additional creature" arrive already counted.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "creature can do action", label = "creature can do action")]
pub struct CreatureCanDoAction {
    #[node(label = "action")]
    pub action: crate::ability_tree::action::CreatureAction,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for CreatureCanDoAction {
    fn default() -> Self {
        Self {
            action: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
