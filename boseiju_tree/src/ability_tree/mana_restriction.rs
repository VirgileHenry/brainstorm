//! Restrictions a card writes on mana it has just added.

/// "spend this mana only to cast a creature spell." — a restriction on what the mana the text has
/// just added may pay for [CR 106.6].
///
/// 192 printings write a sentence of this shape, always as a whole sentence after a sentence
/// boundary: "{T}: Add {G}. **Spend this mana only to cast a creature spell.**" It is a statement
/// rather than a child of [`crate::ability_tree::deed::add_mana`]'s deed because the two sentences
/// are not always adjacent — other statements sit between them on the same card — so hanging it on
/// the deed would mean a rule that reaches across the dot for a deed it may not find. As a
/// statement it chains through the existing sentence joining, in an activated ability and in a
/// bare spell ability alike.
///
/// What "this mana" refers to is positional in the text and stays positional in the tree: the node
/// does not name the mana it restricts, because it cannot see it.
///
/// See D-186.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "mana restriction", label = "mana spend restriction")]
pub struct ManaSpendRestriction {
    #[node(label = "spend only")]
    pub purpose: ManaSpendPurpose,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for ManaSpendRestriction {
    fn default() -> Self {
        Self {
            purpose: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// The one thing the restricted mana is allowed to pay for.
///
/// Both variants hold the same [`crate::ability_tree::object::PassiveSpell`], and only the verb
/// tells them apart: an ability on the stack already lives in that slot, because
/// [`crate::ability_tree::object::kind::StackAbilityKind`] is a variant of
/// [`crate::ability_tree::object::kind::SpellKind`] — which is what lets "counter target spell or
/// ability" coordinate the two in one noun phrase.
///
/// The purposes the corpus writes that are not here — "only on costs that contain {X}" and "only
/// to pay cumulative upkeep costs" — want a cost reference the tree does not have, and arrive as
/// further variants rather than as a change to [`ManaSpendRestriction`]'s child.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "mana restriction", custom_display)]
pub enum ManaSpendPurpose {
    /// "spend this mana only to cast a creature spell."
    CastSpell(crate::ability_tree::object::PassiveSpell),
    /// "spend this mana only to activate abilities."
    ActivateAbility(crate::ability_tree::object::PassiveSpell),
}

impl ManaSpendPurpose {
    /// Called by the derived [`crate::Node::display`].
    fn display_node(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use crate::Node;
        use std::io::Write;
        match self {
            Self::CastSpell(spell) => {
                write!(out, "to cast:")?;
                out.push_final_branch()?;
                spell.display(out)?;
                out.pop_branch();
            }
            Self::ActivateAbility(ability) => {
                write!(out, "to activate:")?;
                out.push_final_branch()?;
                ability.display(out)?;
                out.pop_branch();
            }
        }
        Ok(())
    }
}

impl Default for ManaSpendPurpose {
    fn default() -> Self {
        Self::CastSpell(Default::default())
    }
}
