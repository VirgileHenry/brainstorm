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
    /* "creature spells from the top of your library", "instant and sorcery spells from the top
     * of your graveyard": the zone the casting is permitted out of. A spell is on the stack, so
     * the zone names where the card was before it was cast, which is what picks the castable
     * objects out -- the same reading the card, creature, land, artifact, enchantment and
     * permanent families already give "from <zone>" / "in <zone>". */
    Zone(crate::ability_tree::object::specified_object::ZoneSpecifier),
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
///
/// The clause may name *when* as well as who: "spells you cast this turn", "the next spell you
/// cast this turn". The timeframe is the same backward duration a condition reads in "if you
/// cast a spell this turn", and it is optional because most wordings leave it out.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
pub struct CasterSpecifier {
    pub caster: crate::ability_tree::player::PassivePlayerReference,
    pub timeframe: Option<boseiju_lexer::terminal::BackwardDuration>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for CasterSpecifier {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::CasterSpecifier
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        use crate::dummy_terminal::TreeNodeDummyTerminal;

        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.caster as &dyn Node);
        match self.timeframe.as_ref() {
            Some(timeframe) => children.push(timeframe as &dyn Node),
            None => children.push(TreeNodeDummyTerminal::none_node() as &dyn Node),
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "caster specifier:")?;
        out.push_inter_branch()?;
        self.caster.display(out)?;
        out.next_final_branch()?;
        write!(out, "timeframe:")?;
        out.push_final_branch()?;
        match self.timeframe.as_ref() {
            Some(timeframe) => timeframe.display(out)?,
            None => write!(out, "none")?,
        }
        out.pop_branch();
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
