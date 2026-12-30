use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;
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

/// Specifiers for Enchantments.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "enchantment specifier", label = "enchantment specifier:")]
pub enum EnchantmentSpecifier {
    Another(AnotherObjectSpecifier),
    /* "enchantments of the chosen type", "enchantments with the chosen name". */
    ChosenCharacteristic(crate::ability_tree::object::specified_object::ChosenCharacteristicSpecifier),
    Color(ColorSpecifier),
    Control(ControlSpecifier),
    /* "enchantment with mana value 3 or less" -- a permanent keeps the mana value its card
     * printed, so the specifier is the same one the card family uses. */
    ManaValue(CardManaValueSpecifier),
    /* "noncreature enchantment", "nontoken enchantment". */
    Non(NonSpecifier),
    Owner(OwnerSpecifier),
    Subtype(EnchantmentSubtypeSpecifier),
    /* "tapped enchantment", "untapped enchantment". */
    State(StateSpecifier),
    /* "legendary enchantment", "world enchantment". */
    Supertype(SupertypeSpecifier),
    /* "artifact enchantment", "creature enchantment". */
    Type(TypeSpecifier),
    /* "on the battlefield" is the only zone an enchantment can be spelled as being in [CR 110.1],
     * so only the rule built from those words reaches this variant. */
    Zone(ZoneSpecifier),
    /* appended last so that no existing variant id moves */
    /* "an enchantment of their choice", as in "target player sacrifices an enchantment of their
     * choice". */
    Choice(crate::ability_tree::object::specified_object::ChoiceSpecifier),
    /* "enchantments destroyed this way" -- the enchantments an earlier clause of the same ability
     * did the named deed to (D-180). */
    AffectedThisWay(crate::ability_tree::object::AffectedByDeed),
    /* "aura attached to a creature", "curses attached to that player's permanents" -- the host
     * the Aura hangs from, written after the noun (D-249). */
    AttachedTo(crate::ability_tree::object::specified_object::AttachedToSpecifier),
}

impl Specifier for EnchantmentSpecifier {}

impl Default for EnchantmentSpecifier {
    fn default() -> Self {
        Self::Subtype(Default::default())
    }
}

/// The Enchantment has subtype specifiers.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
pub struct EnchantmentSubtypeSpecifier {
    pub subtype: boseiju_lexer::terminal::EnchantmentSubtype,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for EnchantmentSubtypeSpecifier {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::EnchantmentSubtypeSpecifier
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.subtype as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "Enchantment subtype specifier:")?;
        out.push_final_branch()?;
        self.subtype.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "Enchantment specifier"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for EnchantmentSubtypeSpecifier {
    fn span(&self) -> boseiju_span::Span {
        self.subtype.span()
    }
}
