use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "level 1-3" is the range of a level band naming both of its ends [CR 711.2]. The
         * dash is the same `MinusSymbol` the lexer reads in "-1/-1", because the range is
         * written with no word between the two numbers. */
        rule! {
            [
                ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::Level {
                    #[cfg(feature = "spanned_tree")]
                    span: level_span,
                })),
                ParserNode::Number { number: lowest },
                ParserNode::LexerToken(Token::NumberOperation(intermediate::NumberOperation::MinusSymbol {
                    #[cfg(feature = "spanned_tree")]
                    span: _dash_span,
                })),
                ParserNode::Number { number: highest },
            ] => ParserNode::LevelRange { range } => {
                Ok(ParserNode::LevelRange {
                    range: boseiju_tree::ability_tree::ability::level_band::LevelRange::Bounded(
                        boseiju_tree::ability_tree::ability::level_band::LevelRangeBounded {
                            lowest: lowest.clone(),
                            highest: highest.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: level_span.merge(&highest.span()),
                        },
                    ),
                })
            }
        },
        /* "level 4+" is the open ended last band of a leveler: every level from the one it
         * names upwards. */
        rule! {
            [
                ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::Level {
                    #[cfg(feature = "spanned_tree")]
                    span: level_span,
                })),
                ParserNode::Number { number: lowest },
                ParserNode::LexerToken(Token::NumberOperation(intermediate::NumberOperation::PlusSymbol {
                    #[cfg(feature = "spanned_tree")]
                    span: plus_span,
                })),
            ] => ParserNode::LevelRange { range } => {
                Ok(ParserNode::LevelRange {
                    range: boseiju_tree::ability_tree::ability::level_band::LevelRange::OrMore(
                        boseiju_tree::ability_tree::ability::level_band::LevelRangeOrMore {
                            lowest: lowest.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: level_span.merge(plus_span),
                        },
                    ),
                })
            }
        },
    ]
    .into_iter()
}
