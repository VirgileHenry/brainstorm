use crate::ability_tree::object::specified_object::CardManaValueSpecifier;
use crate::ability_tree::object::specified_object::CreaturePowerSpecifier;
use crate::ability_tree::object::specified_object::KeywordAbilitySpecifier;

/// The  creature has subtype specifiers.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "creature characteristic specifier", label = "creature characteristic specifier:")]
pub enum CreatureCharacteristicSpecifier {
    Power(CreaturePowerSpecifier),
    KeywordAbility(KeywordAbilitySpecifier),
    /* "creature with mana value 3 or less" -- a creature on the battlefield still has the mana
     * value its card printed, so the specifier is the same one the card family uses. */
    ManaValue(CardManaValueSpecifier),
}

impl Default for CreatureCharacteristicSpecifier {
    fn default() -> Self {
        Self::Power(Default::default())
    }
}
