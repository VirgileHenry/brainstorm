mod characteristic_specifier;
mod subtype_specifier;

pub use characteristic_specifier::*;
pub use subtype_specifier::*;

use crate::ability_tree::object::specified_object::AnotherObjectSpecifier;
use crate::ability_tree::object::specified_object::ColorSpecifier;
use crate::ability_tree::object::specified_object::ControlSpecifier;
use crate::ability_tree::object::specified_object::OwnerSpecifier;
use crate::ability_tree::object::specified_object::Specifier;

/// Specifiers for creatures.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "creature specifier", label = "creature specifier:")]
pub enum CreatureSpecifier {
    Another(AnotherObjectSpecifier),
    Color(ColorSpecifier),
    Control(ControlSpecifier),
    Owner(OwnerSpecifier),
    Subtype(CreatureSubtypeSpecifier),
    WithCharacteristic(CreatureCharacteristicSpecifier),
}

impl Specifier for CreatureSpecifier {}

impl Default for CreatureSpecifier {
    fn default() -> Self {
        Self::Subtype(Default::default())
    }
}
