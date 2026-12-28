use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;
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

/// Specifiers for lands.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "land specifier", label = "land specifier:")]
pub enum LandSpecifier {
    Another(AnotherObjectSpecifier),
    /* "lands of the chosen type", "lands with the chosen name". */
    ChosenCharacteristic(crate::ability_tree::object::specified_object::ChosenCharacteristicSpecifier),
    Color(ColorSpecifier),
    Control(ControlSpecifier),
    /* "nonbasic land". */
    Non(NonSpecifier),
    Owner(OwnerSpecifier),
    Subtype(LandSubtypeSpecifier),
    /* "tapped land", "untapped land". */
    State(StateSpecifier),
    /* "basic land", "snow land". */
    Supertype(SupertypeSpecifier),
    /* "artifact land", "creature land". */
    Type(TypeSpecifier),
    /* "on the battlefield" is the only zone a land can be spelled as being in [CR 110.1], so only
     * the rule built from those words reaches this variant. */
    Zone(ZoneSpecifier),
    /* appended last so that no existing variant id moves */
    /* "a land of their choice", as in "each player sacrifices a land of their choice". */
    Choice(crate::ability_tree::object::specified_object::ChoiceSpecifier),
    /* "lands sacrificed this way" -- the lands an earlier clause of the same ability did the
     * named deed to (D-180). */
    AffectedThisWay(crate::ability_tree::object::AffectedByDeed),
}

impl Specifier for LandSpecifier {}

impl Default for LandSpecifier {
    fn default() -> Self {
        Self::Subtype(Default::default())
    }
}

/// The  creature has subtype specifiers.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LandSubtypeSpecifier {
    pub subtype: boseiju_lexer::terminal::LandSubtype,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for LandSubtypeSpecifier {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::LandSubtypeSpecifier
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.subtype as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "land subtype specifier:")?;
        out.push_final_branch()?;
        self.subtype.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "land subtype specifier"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for LandSubtypeSpecifier {
    fn span(&self) -> boseiju_span::Span {
        self.subtype.span()
    }
}

impl Default for LandSubtypeSpecifier {
    fn default() -> Self {
        Self {
            subtype: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
