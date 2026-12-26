/// A continuous effect that grants abilities to spells on the stack.
///
/// The spell-subject sibling of
/// [`crate::ability_tree::object_mods::ObjectModsEffect`], next to
/// [`crate::ability_tree::card_mods::CardGainsAbilitiesEffect`] and
/// [`crate::ability_tree::player_mods::PlayerGainsAbilitiesEffect`].
/// `ObjectModsEffect::object` is an `ActivePermanent`, and a spell on the stack
/// is not a permanent: "spells you cast have ripple 4." (Thrumming Stone) and
/// "artifact spells you cast have convoke." (Chief Engineer) name an object
/// that stops being a spell the moment it becomes one, so no reading of the
/// permanent subject reaches them.
///
/// Only the ability-granting modification lives here, for the reason
/// [`crate::ability_tree::card_mods::CardGainsAbilitiesEffect`] gives: power,
/// toughness, colors and types are characteristic changes over a permanent on
/// the battlefield, and a spell has none of them to change.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "modify spell effect", label = "spell gains abilities effect")]
pub struct SpellGainsAbilitiesEffect {
    pub spell: crate::ability_tree::object::ActiveSpell,
    #[node(label = "gained abilities")]
    pub abilities: crate::AbilityTree,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for SpellGainsAbilitiesEffect {
    fn default() -> Self {
        Self {
            spell: Default::default(),
            abilities: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
