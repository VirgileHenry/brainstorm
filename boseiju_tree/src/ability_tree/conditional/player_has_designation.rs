/// A condition that is met when a player has a given marker.
///
/// For example, "this creature gets +2/+2 **as long as you have the city's blessing**" (Dusk
/// Charger), "activate only **if you have the city's blessing**" (Arch of Orazca) or "~ can't
/// attack or block **unless you have max speed**" (Hazoret, Godseeker).
///
/// The marker sibling of [`super::ConditionPlayerHasCards`], [`super::ConditionPlayerHasLife`] and
/// [`super::ConditionPlayerHasPlayers`], and the only one of the four that counts nothing: a
/// player either has the city's blessing or does not [CR 702.131a], so there is no quantifier to
/// read and no number to carry. What the condition asks about is therefore the marker itself,
/// which is why the second child is a whole
/// [`crate::ability_tree::player::PlayerDesignation`] rather than a count.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "condition", label = "player has designation")]
#[derive(Default)]
pub struct ConditionPlayerHasDesignation {
    pub player: crate::ability_tree::player::PassivePlayerReference,
    #[node(label = "designation")]
    pub designation: crate::ability_tree::player::PlayerDesignation,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}
