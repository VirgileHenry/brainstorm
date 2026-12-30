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

/// Specifiers for artifacts.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "artifact specifier", label = "artifact specifier:")]
pub enum ArtifactSpecifier {
    Another(AnotherObjectSpecifier),
    /* "artifacts of the chosen type", "artifacts with the chosen name". */
    ChosenCharacteristic(crate::ability_tree::object::specified_object::ChosenCharacteristicSpecifier),
    Color(ColorSpecifier),
    Control(ControlSpecifier),
    /* "artifact with mana value 3 or less" -- a permanent keeps the mana value its card printed,
     * so the specifier is the same one the card family uses. */
    ManaValue(CardManaValueSpecifier),
    /* "noncreature artifact", "nontoken artifact". */
    Non(NonSpecifier),
    Owner(OwnerSpecifier),
    Subtype(ArtifactSubtypeSpecifier),
    /* "tapped artifact", "untapped artifact". */
    State(StateSpecifier),
    /* "legendary artifact", "snow artifact". */
    Supertype(SupertypeSpecifier),
    /* "creature artifact", "enchantment artifact". */
    Type(TypeSpecifier),
    /* "on the battlefield" is the only zone an artifact can be spelled as being in [CR 110.1], so
     * only the rule built from those words reaches this variant. */
    Zone(ZoneSpecifier),
    /* appended last so that no existing variant id moves */
    /* "an artifact of their choice", as in "each opponent sacrifices an artifact of their
     * choice". */
    Choice(crate::ability_tree::object::specified_object::ChoiceSpecifier),
    /* "artifacts destroyed this way" -- the artifacts an earlier clause of the same ability did
     * the named deed to (D-180). */
    AffectedThisWay(crate::ability_tree::object::AffectedByDeed),
    /* "equipment attached to it", "equipment attached to target creature" -- the host the
     * Equipment hangs from, written after the noun (D-249). */
    AttachedTo(crate::ability_tree::object::specified_object::AttachedToSpecifier),
}

impl Specifier for ArtifactSpecifier {}

impl Default for ArtifactSpecifier {
    fn default() -> Self {
        Self::Subtype(Default::default())
    }
}

/// The artifact has subtype specifiers.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
pub struct ArtifactSubtypeSpecifier {
    pub subtype: boseiju_lexer::terminal::ArtifactSubtype,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for ArtifactSubtypeSpecifier {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ArtifactSubtypeSpecifier
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.subtype as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "artifact subtype specifier:")?;
        out.push_final_branch()?;
        self.subtype.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "artifact specifier"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ArtifactSubtypeSpecifier {
    fn span(&self) -> boseiju_span::Span {
        self.subtype.span()
    }
}
