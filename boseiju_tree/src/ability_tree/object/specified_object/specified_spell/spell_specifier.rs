use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;
use crate::ability_tree::object::specified_object::AnotherObjectSpecifier;
use crate::ability_tree::object::specified_object::CardManaValueSpecifier;
use crate::ability_tree::object::specified_object::ColorSpecifier;
use crate::ability_tree::object::specified_object::ControlSpecifier;
use crate::ability_tree::object::specified_object::NonSpecifier;
use crate::ability_tree::object::specified_object::Specifier;

/// Specifiers for spells.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "spell specifier", label = "spell specifier:")]
pub enum SpellSpecifier {
    Another(AnotherObjectSpecifier),
    Caster(CasterSpecifier),
    /* "spells you cast of the chosen type", "spells with the chosen name". */
    ChosenCharacteristic(crate::ability_tree::object::specified_object::ChosenCharacteristicSpecifier),
    Color(ColorSpecifier),
    Control(ControlSpecifier),
    /* "spell with mana value 3 or less" -- a spell on the stack has the mana value of the card
     * it was cast from, so the specifier is the same one the card family uses. */
    ManaValue(CardManaValueSpecifier),
    /* "noncreature spell", "nonartifact spell". */
    Non(NonSpecifier),
    /* "spell that targets a creature", "spells that target this creature". */
    Target(SpellTargetSpecifier),
}

/// What the relative clause "that targets <object>" names as the spell's target.
///
/// The clause describes the spell by what it is aimed at, so the thing it names is never
/// targeted by the ability that reads the clause -- it is only mentioned. Both alternatives
/// are therefore passive references.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "spell target specifier", label = "targets:")]
pub enum SpellTargetSpecifier {
    /* "that targets a creature", "that targets this creature", "that targets a permanent you
     * control". */
    Permanent(crate::ability_tree::object::PassivePermanent),
    /* "that targets a player", "that targets you". */
    Player(crate::ability_tree::player::PassivePlayerReference),
}

impl Specifier for SpellSpecifier {}

impl Default for SpellSpecifier {
    fn default() -> Self {
        Self::Caster(Default::default())
    }
}

/// A specifier for who casts a spell.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CasterSpecifier {
    pub caster: crate::ability_tree::player::PassivePlayerReference,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for CasterSpecifier {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::CasterSpecifier
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.caster as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "caster specifier:")?;
        out.push_final_branch()?;
        self.caster.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "caster specifier"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for CasterSpecifier {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for CasterSpecifier {
    fn default() -> Self {
        Self {
            caster: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
