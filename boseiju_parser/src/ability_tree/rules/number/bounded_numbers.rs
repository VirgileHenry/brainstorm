use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::number;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "up to <number>" is a number bounded from above: "up to three target lands" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::Number(intermediate::Number::UpTo {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::Number {
                number: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::Number(intermediate::Number::UpTo {
                        #[cfg(feature = "spanned_tree")]
                            span: up_to_span,
                    })),
                    ParserNode::Number { number },
                ] => Ok(ParserNode::Number {
                    number: number::Number::UpTo(number::UpToNumber {
                        #[cfg(feature = "spanned_tree")]
                        span: up_to_span.merge(&number.span()),
                        maximum: Box::new(number.clone()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<number> or less" is the same upper bound as "up to <number>": "power 3 or less" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::Number(intermediate::Number::OrLess {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::Number {
                number: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::Number { number },
                    ParserNode::LexerToken(Token::Number(intermediate::Number::OrLess {
                        #[cfg(feature = "spanned_tree")]
                            span: or_less_span,
                    })),
                ] => Ok(ParserNode::Number {
                    number: number::Number::UpTo(number::UpToNumber {
                        #[cfg(feature = "spanned_tree")]
                        span: number.span().merge(or_less_span),
                        maximum: Box::new(number.clone()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<number> or more" is a number bounded from below: "three or more artifacts" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::Number(intermediate::Number::OrMore {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::Number {
                number: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::Number { number },
                    ParserNode::LexerToken(Token::Number(intermediate::Number::OrMore {
                        #[cfg(feature = "spanned_tree")]
                            span: or_more_span,
                    })),
                ] => Ok(ParserNode::Number {
                    number: number::Number::OrMore(number::OrMoreNumber {
                        #[cfg(feature = "spanned_tree")]
                        span: number.span().merge(or_more_span),
                        minimum: Box::new(number.clone()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<number> or both" is the same lower bound as "<number> or more": "choose one or both".
         * The upper bound the word "both" names is how many options there are, which the node
         * that owns those options already states in its own children, so nothing here needs it. */
        rule! {
            [
                ParserNode::Number { number },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: _or_span,
                })),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Both {
                    #[cfg(feature = "spanned_tree")]
                    span: both_span,
                })),
            ] => ParserNode::Number { number } => {
                Ok(ParserNode::Number {
                    number: number::Number::OrMore(number::OrMoreNumber {
                        #[cfg(feature = "spanned_tree")]
                        span: number.span().merge(both_span),
                        minimum: Box::new(number.clone()),
                    }),
                })
            }
        },
        /* "more than <number>" is a number bounded from below, the bound excluded:
         * "can't be blocked by more than one creature" */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishComparison(intermediate::EnglishComparison::More {
                    #[cfg(feature = "spanned_tree")]
                    span: more_span,
                })),
                ParserNode::LexerToken(Token::EnglishComparison(intermediate::EnglishComparison::Than {
                    #[cfg(feature = "spanned_tree")]
                    span: _than_span,
                })),
                ParserNode::Number { number },
            ] => ParserNode::Number { number } => {
                Ok(ParserNode::Number {
                    number: number::Number::MoreThan(number::MoreThanNumber {
                        #[cfg(feature = "spanned_tree")]
                        span: more_span.merge(&number.span()),
                        exceeded: Box::new(number.clone()),
                    }),
                })
            }
        },
    ]
    .into_iter()
}
