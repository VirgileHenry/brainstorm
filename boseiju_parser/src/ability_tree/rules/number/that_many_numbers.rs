//! "that many" / "that much", the amount an earlier clause of the same ability named.
//!
//! "whenever you gain life, draw that many cards.", "whenever an opponent loses life, you gain
//! that much life.", "sacrifice any number of lands, then add that much {c}." -- the corpus
//! writes the two spellings 830 times between them and the lexer already gives both as one
//! token, [`intermediate::Number::ThatMany`], because they are the same amount written for a
//! count noun and for a mass noun.
//!
//! It is a number like any other, so one rule reducing the token to a [`number::Number`] is all
//! the construction needs: every deed that reads an amount -- "draw <n> cards", "you gain <n>
//! life", "<player> mills <n> cards", "put <n> +1/+1 counters on <permanent>", "~ deals <n>
//! damage to <receiver>" -- then reads this wording with no rule of its own.

use crate::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::number;
use idris::Idris;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "that many" / "that much" is a number */
        rule! {
            [
                ParserNode::LexerToken(Token::Number(intermediate::Number::ThatMany {
                    #[cfg(feature = "spanned_tree")]
                    span: number_span,
                })),
            ] => ParserNode::Number { number } => {
                Ok(ParserNode::Number {
                    number: number::Number::ThatMany(number::ThatManyNumber {
                        #[cfg(feature = "spanned_tree")]
                        span: *number_span,
                    }),
                })
            }
        },
    ]
    .into_iter()
}
