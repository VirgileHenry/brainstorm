use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "A" is the minimal passive quantifier */
        super::ParserRule {
            expanded: super::RuleLhs::new(
                &[ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::A {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id()],
            ),
            merged: ParserNode::QuantifierPassive {
                count: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::A {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::QuantifierPassive {
                    count: boseiju_tree::ability_tree::quantifier::PassiveQuantifier::Count(
                        boseiju_tree::ability_tree::quantifier::CountQuantifier {
                            number: boseiju_tree::ability_tree::number::Number::Flat(
                                boseiju_tree::ability_tree::number::FlatNumber {
                                    number: 1,
                                    #[cfg(feature = "spanned_tree")]
                                    span: *span,
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: *span,
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "An" is also the minimal passive quantifier specifier. Is this `allomorphy` ? */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::An {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::QuantifierPassive {
                count: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::An {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::QuantifierPassive {
                    count: boseiju_tree::ability_tree::quantifier::PassiveQuantifier::Count(
                        boseiju_tree::ability_tree::quantifier::CountQuantifier {
                            number: boseiju_tree::ability_tree::number::Number::Flat(
                                boseiju_tree::ability_tree::number::FlatNumber {
                                    number: 1,
                                    #[cfg(feature = "spanned_tree")]
                                    span: *span,
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: *span,
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* Numbers on their own can make passive quantifiers */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[ParserNode::Number {
                number: Default::default(),
            }
            .id()]),
            merged: ParserNode::QuantifierPassive {
                count: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::Number { number }] => Ok(ParserNode::QuantifierPassive {
                    count: boseiju_tree::ability_tree::quantifier::PassiveQuantifier::Count(
                        boseiju_tree::ability_tree::quantifier::CountQuantifier {
                            number: number.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: number.span(),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "<number> target" is an active quantifier */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::Target {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::QuantifierActive {
                count: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::Number { number },
                    ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::Target { .. })),
                ] => Ok(ParserNode::QuantifierActive {
                    count: boseiju_tree::ability_tree::quantifier::ActiveQuantifier::Target(
                        boseiju_tree::ability_tree::quantifier::TargetQuantifier {
                            number: number.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: number.span(),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "Target" alone is a shortcut for "a target" */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[ParserNode::LexerToken(Token::CountSpecifier(
                intermediate::CountSpecifier::Target {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                },
            ))
            .id()]),
            merged: ParserNode::QuantifierActive {
                count: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::Target {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::QuantifierActive {
                    count: boseiju_tree::ability_tree::quantifier::ActiveQuantifier::Target(
                        boseiju_tree::ability_tree::quantifier::TargetQuantifier {
                            number: boseiju_tree::ability_tree::number::Number::Flat(
                                boseiju_tree::ability_tree::number::FlatNumber {
                                    number: 1,
                                    #[cfg(feature = "spanned_tree")]
                                    span: span.empty_at_start(),
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: *span,
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "All" is a count specifier */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::QuantifierActive {
                count: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::QuantifierActive {
                    count: boseiju_tree::ability_tree::quantifier::ActiveQuantifier::All(
                        boseiju_tree::ability_tree::quantifier::All {
                            #[cfg(feature = "spanned_tree")]
                            span: *span,
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "All" is a passive count specifier too, as in "at the beginning of each player's
         * upkeep": there the set is described rather than acted upon, so the same word that
         * reads as an active quantifier above has to have a passive reading as well. */
        rule! {
            [
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::QuantifierPassive { count } => {
                Ok(ParserNode::QuantifierPassive {
                    count: boseiju_tree::ability_tree::quantifier::PassiveQuantifier::All(
                        boseiju_tree::ability_tree::quantifier::All {
                            #[cfg(feature = "spanned_tree")]
                            span: *span,
                        },
                    ),
                })
            }
        },
        /* "No" is the zero count passive quantifier, as in "you control no creatures" */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishNegation(intermediate::EnglishNegation::No {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::QuantifierPassive {
                count: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishNegation(intermediate::EnglishNegation::No {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::QuantifierPassive {
                    count: boseiju_tree::ability_tree::quantifier::PassiveQuantifier::Count(
                        boseiju_tree::ability_tree::quantifier::CountQuantifier {
                            number: boseiju_tree::ability_tree::number::Number::Flat(
                                boseiju_tree::ability_tree::number::FlatNumber {
                                    number: 0,
                                    #[cfg(feature = "spanned_tree")]
                                    span: *span,
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: *span,
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
}
