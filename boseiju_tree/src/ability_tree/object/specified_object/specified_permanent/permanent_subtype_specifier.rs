use crate::ability_tree::object::specified_object::ArtifactSubtypeSpecifier;
use crate::ability_tree::object::specified_object::CreatureSubtypeSpecifier;
use crate::ability_tree::object::specified_object::EnchantmentSubtypeSpecifier;
use crate::ability_tree::object::specified_object::LandSubtypeSpecifier;
use crate::ability_tree::object::specified_object::PlaneswalkerSubtypeSpecifier;

/// A subtype written in front of "permanent", as in "a Mercenary permanent card" or "an Aura
/// permanent".
///
/// A subtype belongs to exactly one card type, so naming one in front of "permanent" says two
/// things at once: the permanent has that subtype, and therefore it also has the card type that
/// subtype belongs to. Which of the five permanent families the word came from is what tells the
/// reader the second half, so this node keeps the per-family specifier the rest of the tree
/// already uses rather than flattening every subtype into one list.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "permanent specifier", label = "permanent subtype specifier:")]
pub enum PermanentSubtypeSpecifier {
    Artifact(ArtifactSubtypeSpecifier),
    Creature(CreatureSubtypeSpecifier),
    Enchantment(EnchantmentSubtypeSpecifier),
    Land(LandSubtypeSpecifier),
    Planeswalker(PlaneswalkerSubtypeSpecifier),
}

impl Default for PermanentSubtypeSpecifier {
    fn default() -> Self {
        Self::Creature(Default::default())
    }
}
