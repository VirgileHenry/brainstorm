use crate::ability_tree::object::specified_object::CardManaValueSpecifier;
use crate::ability_tree::object::specified_object::KeywordAbilitySpecifier;

/// The  creature has subtype specifiers.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "creature characteristic specifier", label = "creature characteristic specifier:")]
pub enum CardCharacteristicSpecifier {
    ManaValue(CardManaValueSpecifier),
    KeywordAbility(KeywordAbilitySpecifier),
}

impl Default for CardCharacteristicSpecifier {
    fn default() -> Self {
        Self::ManaValue(Default::default())
    }
}
