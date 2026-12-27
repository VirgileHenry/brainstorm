//! "<player> has <number> life" as a condition: "when you have 20 or more life" (Transcendence),
//! "as long as an opponent has 10 or less life" (Ruthless Cullblade), "as long as you have 5 or
//! less life".
//!
//! Unlike its card sibling in `player_has_cards.rs` the amount is an element of the rule rather
//! than a quantifier on a reference, because a life total is a number on the player and not a
//! countable set of objects [CR 118.1]. The bounds the wording nearly always carries -- "20 or
//! more", "10 or less" -- are already [`crate::ParserNode::Number`]s by the time this rule sees
//! them, so one rule per tense reads every count the group writes.
//!
//! Only the present tenses are read, as in `player_has_cards.rs`.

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
        /* "<player passive> has <number> life" is a player has life condition */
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
                ParserNode::Number { number },
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Life {
                    #[cfg(feature = "spanned_tree")]
                    span: life_span,
                })),
            ] => ParserNode::Condition { condition } => {
                Ok(ParserNode::Condition {
                    condition: conditional::Condition::PlayerHasLife(conditional::ConditionPlayerHasLife {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(life_span),
                    }),
                })
            }
        }
    })
}
