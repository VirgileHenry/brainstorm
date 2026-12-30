use crate::ability_tree::object::specified_object::AnotherObjectSpecifier;
use crate::ability_tree::object::specified_object::CardManaValueSpecifier;
use crate::ability_tree::object::specified_object::ColorSpecifier;
use crate::ability_tree::object::specified_object::ControlSpecifier;
use crate::ability_tree::object::specified_object::NonSpecifier;
use crate::ability_tree::object::specified_object::OwnerSpecifier;
use crate::ability_tree::object::specified_object::Specifier;
use crate::ability_tree::object::specified_object::StateSpecifier;
use crate::ability_tree::object::specified_object::SupertypeSpecifier;
use crate::ability_tree::object::specified_object::TypeSpecifier;
use crate::ability_tree::object::specified_object::ZoneSpecifier;

/// Specifiers for permanents.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "permanent specifier", label = "permanent specifier:")]
pub enum PermanentSpecifier {
    Another(AnotherObjectSpecifier),
    /* "permanents you control of the chosen type", "permanents with the chosen name". */
    ChosenCharacteristic(crate::ability_tree::object::specified_object::ChosenCharacteristicSpecifier),
    Color(ColorSpecifier),
    Control(ControlSpecifier),
    /* "permanent with a time counter on it", "permanents you control with oil counters on them". */
    Counter(crate::ability_tree::object::specified_object::CounterSpecifier),
    /* "permanent with mana value 3 or less" -- a permanent keeps the mana value its card
     * printed, so the specifier is the same one the card family uses. */
    ManaValue(CardManaValueSpecifier),
    /* "nonland permanent", "nontoken permanent". */
    Non(NonSpecifier),
    Owner(OwnerSpecifier),
    /* "tapped permanent", "untapped permanent". */
    State(StateSpecifier),
    /* "Mercenary permanent", "Aura permanent" -- a subtype names the card type it belongs to as
     * well as itself, so it is a specifier of its own rather than a [`TypeSpecifier`]. */
    Subtype(crate::ability_tree::object::specified_object::PermanentSubtypeSpecifier),
    /* "legendary permanent", "snow permanent". */
    Supertype(SupertypeSpecifier),
    /* "artifact permanent", "enchantment permanent". */
    Type(TypeSpecifier),
    /* "on the battlefield" is the only zone a permanent can be spelled as being in [CR 110.1], so
     * only the rule built from those words reaches this variant. */
    Zone(ZoneSpecifier),
    /* appended last so that no existing variant id moves */
    /* "a permanent of their choice", as in "each player sacrifices a permanent of their
     * choice". */
    Choice(crate::ability_tree::object::specified_object::ChoiceSpecifier),
    /* "permanents destroyed this way", "each permanent sacrificed this way" -- the permanents an
     * earlier clause of the same ability did the named deed to (D-180). */
    AffectedThisWay(crate::ability_tree::object::AffectedByDeed),
    /* "all permanents attached to it" -- the host the permanent hangs from, written after the
     * noun (D-249). */
    AttachedTo(crate::ability_tree::object::specified_object::AttachedToSpecifier),
}

impl Specifier for PermanentSpecifier {}

impl Default for PermanentSpecifier {
    fn default() -> Self {
        Self::Control(Default::default())
    }
}
