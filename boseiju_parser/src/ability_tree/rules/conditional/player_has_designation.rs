//! "<player> has <designation>" as a condition: "this creature gets +2/+2 **as long as you have
//! the city's blessing**", "activate only **if you have the city's blessing**", "~ can't attack or
//! block **unless you have max speed**".
//!
//! The marker sibling of [`super::player_has_cards`], [`super::player_has_life`] and
//! [`super::player_has_players`], and the one of the four that reads no count at all: a player
//! either has the city's blessing or does not, so the object of "have" is the bare marker
//! [`crate::ParserNode::PlayerDesignation`] and nothing else.
//!
//! Two verbs say this, and they say the same thing. "have" names the marker as a possession
//! ("you have the city's blessing"), while the copula names it as a predicate ("defending player
//! **is poisoned**", "one or more players being attacked **are poisoned**") -- but a player is
//! poisoned exactly when they have the poison marker [CR 104.3h], so both reduce to the one
//! condition rather than to two nodes a consumer would have to treat alike anyway.
//!
//! Only the present tenses of either verb are read, for the reason
//! `rules/conditional/permanent_has_counters.rs` states: a condition node carries no tense, so
//! reading "had" or "was" here would say the present.

use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::conditional;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The two present tenses the copula agrees with its subject in: "defending player **is**
/// poisoned", but "one or more players being attacked **are** poisoned" -- the same pair
/// [`super::present_have_tenses`] lists for "have", English conjugating both verbs over the same
/// two slots and the lexer tensing "are" as the base form.
///
/// Not [`super::copula_ids`]: that one is the copula a permanent's state is written with, reads
/// only the singular, and adds the "'s" contraction no card writes before a designation.
fn present_be_tenses() -> [boseiju_lexer::Tense; 2] {
    [
        boseiju_lexer::Tense::BaseForm,
        boseiju_lexer::Tense::ThirdPersonSingularPresent,
    ]
}

/// The condition both verbs below build, written once because they say the same thing.
fn has_designation(
    player: &boseiju_tree::ability_tree::player::PassivePlayerReference,
    designation: &boseiju_tree::ability_tree::player::PlayerDesignation,
) -> ParserNode {
    ParserNode::Condition {
        condition: conditional::Condition::PlayerHasDesignation(conditional::ConditionPlayerHasDesignation {
            player: player.clone(),
            designation: *designation,
            #[cfg(feature = "spanned_tree")]
            span: player.span().merge(&designation.span()),
        }),
    }
}

pub fn rules() -> impl Iterator<Item = ParserRule> {
    let have_rules = super::present_have_tenses().into_iter().map(|tense| {
        /* "<player passive> has <designation>" is a player has designation condition */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                /* The id depends on the tense this rule was generated for, and the pattern
                 * below only binds it -- hence the explicit id expression. */
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Have { .. },
                    tense: _tense,
                })) = ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Have {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                    tense,
                })),
                ParserNode::PlayerDesignation { designation },
            ] => ParserNode::Condition { condition } => {
                Ok(has_designation(player, designation))
            }
        }
    });

    let copula_rules = present_be_tenses().into_iter().map(|tense| {
        /* "<player passive> is <designation>" is the same condition */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                /* The id depends on the tense this rule was generated for, and the pattern
                 * below only binds it -- hence the explicit id expression. */
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Be { .. },
                    tense: _tense,
                })) = ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Be {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                    tense,
                })),
                ParserNode::PlayerDesignation { designation },
            ] => ParserNode::Condition { condition } => {
                Ok(has_designation(player, designation))
            }
        }
    });

    have_rules.chain(copula_rules)
}
