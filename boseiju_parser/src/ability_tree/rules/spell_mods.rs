//! "<spell> has/have/gains <ability>".
//!
//! The spell-subject sibling of `rules/card_mods.rs`, and the second half of the
//! same gap: `rules/object_mods/creature_has_ab.rs` builds an `ObjectModsEffect`
//! over an `ActivePermanent`, and a spell on the stack is no more a permanent
//! than a card in a graveyard is, so "spells you cast have ripple 4." has
//! nowhere to reduce to either. It gets the node
//! [`boseiju_tree::ability_tree::spell_mods::SpellGainsAbilitiesEffect`] (see
//! D-129).
//!
//! `rules/object/spell.rs` already reduces a bare plural "spells you cast" and
//! an explicitly specified "artifact spells you cast" to a
//! [`ParserNode::SpellActive`], so this file is the verb and nothing else.

use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = ParserRule> {
    super::ability_gaining_verbs().into_iter().map(|verb| {
        /* "<spell> <verb> <ability>", as in "spells you cast have ripple 4.", "artifact
         * spells you cast have convoke." or "instant and sorcery spells you control have
         * rebound." */
        rule! {
            [
                ParserNode::SpellActive { spell },
                /* The verb decides the id and the pattern below only binds it, hence the
                 * explicit id expression. */
                ParserNode::LexerToken(_) = ParserNode::LexerToken(verb),
                ParserNode::Ability { ability },
            ] => ParserNode::SpellGainsAbilitiesEffect { effect } => {
                Ok(ParserNode::SpellGainsAbilitiesEffect {
                    effect: boseiju_tree::ability_tree::spell_mods::SpellGainsAbilitiesEffect {
                        spell: spell.clone(),
                        abilities: boseiju_tree::AbilityTree::from_single_ability(ability.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: spell.span().merge(&ability.span()),
                    },
                })
            }
        }
    })
}
