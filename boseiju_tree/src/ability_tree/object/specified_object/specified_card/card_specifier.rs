mod characteristic_specifier;

pub use characteristic_specifier::*;

use crate::ability_tree::object::specified_object::AnotherObjectSpecifier;
use crate::ability_tree::object::specified_object::ColorSpecifier;
use crate::ability_tree::object::specified_object::NonSpecifier;
use crate::ability_tree::object::specified_object::OwnerSpecifier;
use crate::ability_tree::object::specified_object::Specifier;
use crate::ability_tree::object::specified_object::ZoneSpecifier;

/// Specifiers for cards.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "card specifier", label = "card specifier:")]
pub enum CardSpecifier {
    Another(AnotherObjectSpecifier),
    /* "cards of the chosen type", "a card with the chosen name". */
    ChosenCharacteristic(crate::ability_tree::object::specified_object::ChosenCharacteristicSpecifier),
    Color(ColorSpecifier),
    /* "card with a blood counter on it", "card with three time counters on it". */
    Counter(crate::ability_tree::object::specified_object::CounterSpecifier),
    /* "nonland card", "noncreature card". */
    Non(NonSpecifier),
    Owner(OwnerSpecifier),
    WithCharacteristic(CardCharacteristicSpecifier),
    Zone(ZoneSpecifier),
    /* appended last so that no existing variant id moves */
    /* "a card of your choice". */
    Choice(crate::ability_tree::object::specified_object::ChoiceSpecifier),
    /* "cards exiled this way", "each nonland card revealed this way" -- the cards an earlier
     * clause of the same ability did the named deed to (D-180). */
    AffectedThisWay(crate::ability_tree::object::AffectedByDeed),
    /* "cards exiled with this artifact", "all creature cards exiled with it" -- the cards a
     * named object's own ability did the deed to, which outlive the ability that did it
     * (D-228). */
    AffectedWith(crate::ability_tree::object::AffectedByDeedWith),
}

impl Specifier for CardSpecifier {}

impl Default for CardSpecifier {
    fn default() -> Self {
        Self::Color(Default::default())
    }
}
