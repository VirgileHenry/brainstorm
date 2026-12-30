//! "<player> has <player reference>" as a condition: "this land enters tapped unless **you have
//! two or more opponents**", which the ten Commander dual lands write verbatim.
//!
//! The player sibling of [`super::player_has_cards`], and written the same way: the count belongs
//! to the player reference's own quantifier rather than to this rule, so "two or more opponents",
//! "an opponent" and "three or more opponents" are one rule over
//! [`crate::ParserNode::PlayerPassive`] -- exactly as "no cards in hand" and "seven or more cards
//! in hand" are one rule over [`crate::ParserNode::CardPassive`].
//!
//! Only the present tenses are read, for the reason `rules/conditional/permanent_has_counters.rs`
//! states: a condition node carries no tense, so reading "had" here would say the present.

use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::conditional;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = ParserRule> {
    super::present_have_tenses().into_iter().map(|tense| {
        /* "<player passive> has <player passive>" is a player has players condition */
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
                ParserNode::PlayerPassive { player: players },
            ] => ParserNode::Condition { condition } => {
                Ok(ParserNode::Condition {
                    condition: conditional::Condition::PlayerHasPlayers(conditional::ConditionPlayerHasPlayers {
                        player: player.clone(),
                        players: players.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&players.span()),
                    }),
                })
            }
        }
    })
}
