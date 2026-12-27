use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::number;
use idris::Idris;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<number>" number */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::Number(intermediate::Number::NumberLiteral {
                num: 0,
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id()]),
            merged: ParserNode::Number {
                number: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::Number(intermediate::Number::NumberLiteral {
                        num: fixed_number,
                        #[cfg(feature = "spanned_tree")]
                            span: number_span,
                    })),
                ] => Ok(ParserNode::Number {
                    number: number::Number::Flat(number::FlatNumber {
                        number: *fixed_number,
                        #[cfg(feature = "spanned_tree")]
                        span: *number_span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<number> or more" lives in `bounded_numbers`, next to "up to <number>" */
        /* "any number" number */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::Number(intermediate::Number::AnyNumber {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id()]),
            merged: ParserNode::Number {
                number: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::Number(intermediate::Number::AnyNumber {
                        #[cfg(feature = "spanned_tree")]
                            span: number_span,
                    })),
                ] => Ok(ParserNode::Number {
                    number: number::Number::AnyNumber(number::AnyNumber {
                        #[cfg(feature = "spanned_tree")]
                        span: *number_span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "any number of" is the same number as "any number", with the preposition English
         * makes a quantifier phrase out of: "exile any number of target spells.", "destroy
         * any number of target creatures.", "any number of target players each gain 6 life."
         *
         * The "of" belongs to the count, not to the noun that follows it. Every other count
         * in the grammar sits straight in front of its noun -- "two target creatures", "all
         * creatures" -- so letting "any number of" reduce to the count itself is what lets
         * the "<number> target" rule in `rules/quantifier.rs`, and every bare "<number>
         * <kind>" rule, read this wording with no rule of their own. Reading it the other
         * way, as a preposition the noun phrase carries, would need one rule per noun.
         *
         * Keyed on the "any number" token rather than on a finished `Number` node, because
         * "<number> of target" is a wording only "any number" has: the corpus writes it 184
         * times and never once with a numeral ("two of target creatures" is not English and
         * not Oracle text). */
        rule! {
            [
                ParserNode::LexerToken(Token::Number(intermediate::Number::AnyNumber {
                    #[cfg(feature = "spanned_tree")]
                    span: number_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: of_span,
                })),
            ] => ParserNode::Number { number } => {
                Ok(ParserNode::Number {
                    number: number::Number::AnyNumber(number::AnyNumber {
                        #[cfg(feature = "spanned_tree")]
                        span: number_span.merge(of_span),
                    }),
                })
            }
        },
        /* "each of up to" is an english formulation for the logical "up to" */
        /* Fixme: a bit of a shortcut, but is it fine ? */
        /*
        ParserRule {
            expanded: RuleLhs::new(&[
                /* Fixme: each is parsed as an "all" ? */
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishPreprosition(intermediate::EnglishPreprosition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::Number(intermediate::Number::UpTo {
                    num: 0,
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::Number { number: Default::default() }.id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                        #[cfg(feature = "spanned_tree")]
                            span: all_span,
                    })),
                    ParserNode::LexerToken(Token::EnglishPreprosition(intermediate::EnglishPreprosition::Of { .. })),
                    ParserNode::LexerToken(Token::Number(intermediate::Number::UpTo {
                        num,
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::Number {
                    number: boseiju_tree::ability_tree::number::Number::UpTo(number::UpToNumber {
                        maximum: *num,
                        #[cfg(feature = "spanned_tree")]
                        span: all_span.merge(span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        */
    ]
    .into_iter()
}
