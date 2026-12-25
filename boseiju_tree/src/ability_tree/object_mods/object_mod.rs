pub mod creature_power_toughness_modifier;
pub mod object_gain_ability;

use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A modification to an object.
///
/// Fixme: some of those only works on creatures, they should be properly separated
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "object modification", label = "object modification:", kind = ObjectAbilitiesMod)]
pub enum ObjectMod {
    /// Fixme: some of these are only for creatures
    CreaturePowerToughness(creature_power_toughness_modifier::CreaturePowerToughnessModifier),
    GainAbility(ObjectGainAbility),
    /* Appended last so that no already-exported node kind id moves. */
    SetColors(ObjectSetColors),
}

impl Default for ObjectMod {
    fn default() -> Self {
        Self::CreaturePowerToughness(Default::default())
    }
}

/// An object modification that grants a new ability to that object.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectGainAbility {
    pub ability: crate::AbilityTree,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for ObjectGainAbility {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ObjectGainAbility
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.ability as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "object gains ability:")?;
        out.push_final_branch()?;
        self.ability.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "object gain ability modification"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for ObjectGainAbility {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for ObjectGainAbility {
    fn default() -> Self {
        Self {
            ability: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// An object modification that sets the object's colors.
///
/// "target creature becomes blue until end of turn." replaces the colors the object had rather
/// than adding to them [CR 613.1d, layer 5], which is why this carries the whole [`Colors`] set
/// and not one color: "becomes white and blue" names two, and "becomes colorless" names none.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "object modification", label = "object becomes colors")]
pub struct ObjectSetColors {
    pub colors: crate::ability_tree::colors::Colors,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for ObjectSetColors {
    fn default() -> Self {
        Self {
            colors: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
