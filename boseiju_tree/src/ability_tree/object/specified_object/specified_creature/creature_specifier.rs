mod block_specifier;
mod characteristic_specifier;
mod state_specifier;
mod subtype_specifier;

pub use block_specifier::*;
pub use characteristic_specifier::*;
pub use state_specifier::*;
pub use subtype_specifier::*;

use crate::ability_tree::object::specified_object::AnotherObjectSpecifier;
use crate::ability_tree::object::specified_object::ColorSpecifier;
use crate::ability_tree::object::specified_object::ControlSpecifier;
use crate::ability_tree::object::specified_object::NonSpecifier;
use crate::ability_tree::object::specified_object::OwnerSpecifier;
use crate::ability_tree::object::specified_object::Specifier;
use crate::ability_tree::object::specified_object::StateSpecifier;
use crate::ability_tree::object::specified_object::SupertypeSpecifier;
use crate::ability_tree::object::specified_object::TypeSpecifier;
use crate::ability_tree::object::specified_object::ZoneSpecifier;

/// Specifiers for creatures.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "creature specifier", label = "creature specifier:")]
pub enum CreatureSpecifier {
    Another(AnotherObjectSpecifier),
    /* "creatures of the chosen type", "creatures you control with the chosen name". */
    ChosenCharacteristic(crate::ability_tree::object::specified_object::ChosenCharacteristicSpecifier),
    Color(ColorSpecifier),
    Control(ControlSpecifier),
    /* "creature with a +1/+1 counter on it", "creatures you control with two time counters on
     * them" -- the counters sitting on the creature rather than anything it is printed with. */
    Counter(crate::ability_tree::object::specified_object::CounterSpecifier),
    /* "nontoken creature", "nonblack creature", "nonlegendary creature". */
    Non(NonSpecifier),
    Owner(OwnerSpecifier),
    Subtype(CreatureSubtypeSpecifier),
    /* "tapped creature", "untapped creature". */
    State(StateSpecifier),
    /* "attacking creature", "blocking creature" -- the states only a creature can be in. */
    CombatState(CreatureStateSpecifier),
    /* "legendary creature", "snow creature", "token creature". */
    Supertype(SupertypeSpecifier),
    /* "artifact creature", "enchantment creature". */
    Type(TypeSpecifier),
    WithCharacteristic(CreatureCharacteristicSpecifier),
    /* "on the battlefield" is the only zone a creature can be spelled as being in [CR 110.1], so
     * only the rule built from those words reaches this variant. */
    Zone(ZoneSpecifier),
    /* appended last so that no existing variant id moves */
    /* "a creature of their choice", as in "each player sacrifices a creature of their choice". */
    Choice(crate::ability_tree::object::specified_object::ChoiceSpecifier),
    /* "creature without flying", "creatures without first strike" -- the negation of the
     * `WithCharacteristic` keyword-ability reading, and its own node so that the two do not
     * render alike. */
    WithoutKeywordAbility(crate::ability_tree::object::specified_object::WithoutKeywordAbilitySpecifier),
    /* "a creature destroyed this way", "creatures sacrificed this way" -- the creatures an
     * earlier clause of the same ability did the named deed to (D-180). */
    AffectedThisWay(crate::ability_tree::object::AffectedByDeed),
    /* "creature blocking it", "creatures blocking enchanted creature" -- the postnominal block,
     * which names what is blocked where `CombatState` only says that something is (D-240). */
    Blocking(BlockingSpecifier),
    /* "creatures blocked by this creature" -- the other side of the same combat. */
    BlockedBy(BlockedBySpecifier),
}

impl Specifier for CreatureSpecifier {}

impl Default for CreatureSpecifier {
    fn default() -> Self {
        Self::Subtype(Default::default())
    }
}
