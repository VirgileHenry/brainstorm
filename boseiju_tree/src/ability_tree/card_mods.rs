/// A continuous effect that grants abilities to cards in a zone.
///
/// The card-subject sibling of
/// [`crate::ability_tree::object_mods::ObjectModsEffect`], the way
/// [`crate::ability_tree::player_mods::PlayerGainsAbilitiesEffect`] is the
/// player-subject one. `ObjectModsEffect::object` is an `ActivePermanent`, and
/// a card in a graveyard, a hand or a library is not a permanent: "each
/// creature card in your graveyard has unearth {2}{B}." (Sedris, the Traitor
/// King) names an object that only exists as a card, so no reading of the
/// permanent subject reaches it.
///
/// Only the ability-granting modification lives here. The other modifications
/// an object can take -- power and toughness, colors, types -- are
/// characteristic changes in layers 4 to 7 of CR 613.1, which apply to
/// permanents on the battlefield; granting an ability to a card in a zone is
/// CR 613.1f over an object that is not in play, which is why the whole of this
/// node is the ability it grants.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "modify card effect", label = "card gains abilities effect")]
pub struct CardGainsAbilitiesEffect {
    pub card: crate::ability_tree::object::ActiveCard,
    #[node(label = "gained abilities")]
    pub abilities: crate::AbilityTree,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for CardGainsAbilitiesEffect {
    fn default() -> Self {
        Self {
            card: Default::default(),
            abilities: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
