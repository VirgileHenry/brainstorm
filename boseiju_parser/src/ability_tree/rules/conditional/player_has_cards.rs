//! "<player> has <card reference>" as a condition: "if you have no cards in hand" (Idle
//! Thoughts), "if you have seven or more cards in hand" (Scroll of Origins), "as long as an
//! opponent has eight or more cards in their graveyard".
//!
//! The card sibling of [`super::player_control_permanent`], and written the same way: the count
//! is the card reference's own quantifier rather than an element of this rule, so "no cards in
//! hand", "seven or more cards in hand", "one or fewer cards in hand" and "four or more creature
//! cards in your graveyard" are all one rule over
//! [`crate::ParserNode::CardPassive`] -- exactly as "you control no creatures" and "you control
//! two Swamps" are one rule over [`crate::ParserNode::PermanentPassive`].
//!
//! Only the present tenses are read, for the reason
//! `rules/conditional/permanent_has_counters.rs` states: a condition node carries no tense, so
//! reading "had" here would say the present.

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
        /* "<player passive> has <card passive>" is a player has cards condition */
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
                ParserNode::CardPassive { card },
            ] => ParserNode::Condition { condition } => {
                Ok(ParserNode::Condition {
                    condition: conditional::Condition::PlayerHasCards(conditional::ConditionPlayerHasCards {
                        player: player.clone(),
                        card: card.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&card.span()),
                    }),
                })
            }
        }
    })
}
