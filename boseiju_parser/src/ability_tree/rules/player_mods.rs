//! "<player> has/have/gains <ability>".
//!
//! The player-subject sibling of `rules/object_mods/creature_has_ab.rs`. Those
//! rules key on [`ParserNode::PermanentActive`] and build an
//! `ObjectModsEffect`, whose `object` is an `ActivePermanent`: a player is not
//! a permanent, so "you have shroud." cannot reach them however much the
//! permanent side is widened. It therefore gets a node of its own,
//! [`boseiju_tree::ability_tree::player_mods::PlayerGainsAbilitiesEffect`] (see
//! D-067), the way "enchant player" got one in D-066.

use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = ParserRule> {
    /* "you have shroud." takes the base form, "each opponent has shroud." the third person
     * singular, and a generated effect "gains". The list is shared with the other subject
     * families, since the verb is the one thing they all have in common. */
    super::ability_gaining_verbs().into_iter().map(|verb| {
        /* "<player> <verb> <ability>", as in "you have shroud.", "you have hexproof." or
         * "each opponent has shroud." */
        rule! {
            [
                ParserNode::PlayerActive { player },
                /* The verb decides the id and the pattern below only binds it, hence the
                 * explicit id expression. */
                ParserNode::LexerToken(_) = ParserNode::LexerToken(verb),
                ParserNode::Ability { ability },
            ] => ParserNode::PlayerGainsAbilitiesEffect { effect } => {
                Ok(ParserNode::PlayerGainsAbilitiesEffect {
                    effect: boseiju_tree::ability_tree::player_mods::PlayerGainsAbilitiesEffect {
                        player: player.clone(),
                        abilities: boseiju_tree::AbilityTree::from_single_ability(ability.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&ability.span()),
                    },
                })
            }
        }
    })
}
