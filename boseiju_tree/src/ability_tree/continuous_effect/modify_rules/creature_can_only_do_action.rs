/// A creature action whose participants the effect narrows: "this creature can block only
/// creatures with flying."
///
/// The restriction sibling of [`super::CreatureCantDoAction`]. It permits the action — the
/// creature may still block — and names the only creatures the subject may take it with, which
/// is the participant slot the action node already carries (CR 509.1b). Expressing that as a
/// prohibition would mean naming the complement of the set, which the text never does.
///
/// The participant is always said, because a restriction with nothing to restrict to would be a
/// prohibition, and the subject of the sentence is always the creature whose action is narrowed:
/// the node reads "`action.creature` may take this action only with the participant named in
/// `action`".
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "creature can only do action", label = "creature can only do action")]
pub struct CreatureCanOnlyDoAction {
    #[node(label = "action")]
    pub action: crate::ability_tree::action::CreatureAction,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for CreatureCanOnlyDoAction {
    fn default() -> Self {
        Self {
            action: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
