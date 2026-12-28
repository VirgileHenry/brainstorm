use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::number;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// "`<number>` additional" is a count said relative to the one that would
/// otherwise apply.
///
/// One rule covers every spelling, because the number in front of the word is
/// already read by the rest of this module: "an" reduces to `Flat(1)`
/// (`english_numbers.rs`), "two" to `Flat(2)`, "x" to `X` and "up to three" to
/// `UpTo`. That is what makes "draw an additional card." and "each other
/// creature you control enters with an additional +1/+1 counter on it." fall
/// out with no rule of their own: both positions already take a whole
/// [`number::Number`], and the consumers need to know nothing about the word.
pub fn rules() -> impl Iterator<Item = ParserRule> {
    [
        /* "<number> additional" is an additional number: "an additional card", "two additional
         * cards", "an additional +1/+1 counter", "x additional +1/+1 counters". */
        rule! {
            [
                ParserNode::Number { number },
                ParserNode::LexerToken(Token::AdverbialAdditive(intermediate::AdverbialAdditive::Additional {
                    #[cfg(feature = "spanned_tree")]
                    span: additional_span,
                })),
            ] => ParserNode::Number { number } => {
                Ok(ParserNode::Number {
                    number: number::Number::Additional(number::AdditionalNumber {
                        amount: Box::new(number.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: number.span().merge(additional_span),
                    }),
                })
            }
        },
    ]
    .into_iter()
}
