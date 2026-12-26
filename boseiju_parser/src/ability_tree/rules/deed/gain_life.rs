use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<player active> gain life equal to <number>" is an active gain life deed.
         *
         * When the amount is an expression rather than a figure, MTG writes it after the
         * noun ("you gain life equal to the number of creatures you control") instead of
         * before it, so the same deed needs the mirrored word order. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerActive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Gain {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Life {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishComparison(intermediate::EnglishComparison::Equal {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedGainLifeActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerActive { player },
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Gain { .. })),
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Life { .. })),
                    ParserNode::LexerToken(Token::EnglishComparison(intermediate::EnglishComparison::Equal { .. })),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To { .. })),
                    ParserNode::Number { number },
                ] => Ok(ParserNode::DeedGainLifeActive {
                    deed: boseiju_tree::ability_tree::deed::gain_life::GainLife {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&number.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<player passive> gain life equal to <number>" is a passive gain life deed. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerPassive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Gain {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Life {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishComparison(intermediate::EnglishComparison::Equal {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedGainLifePassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerPassive { player },
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Gain { .. })),
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Life { .. })),
                    ParserNode::LexerToken(Token::EnglishComparison(intermediate::EnglishComparison::Equal { .. })),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To { .. })),
                    ParserNode::Number { number },
                ] => Ok(ParserNode::DeedGainLifePassive {
                    deed: boseiju_tree::ability_tree::deed::gain_life::GainLife {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&number.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<player active> gain <number> life" is an active gain life deed. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerActive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Gain {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Life {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedGainLifeActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerActive { player },
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Gain { .. })),
                    ParserNode::Number { number },
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Life {
                        #[cfg(feature = "spanned_tree")]
                            span: end_span,
                    })),
                ] => Ok(ParserNode::DeedGainLifeActive {
                    deed: boseiju_tree::ability_tree::deed::gain_life::GainLife {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(end_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<player passive> gain <number> life" is a passive gain life deed. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerPassive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Gain {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Life {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedGainLifePassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerPassive { player },
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Gain { .. })),
                    ParserNode::Number { number },
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Life {
                        #[cfg(feature = "spanned_tree")]
                            span: end_span,
                    })),
                ] => Ok(ParserNode::DeedGainLifePassive {
                    deed: boseiju_tree::ability_tree::deed::gain_life::GainLife {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(end_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<player passive> gain life" names no amount, as in "whenever you gain life, ...": the
         * event is the gaining, whatever the amount was, so the amount is the "any number" the
         * amountless "deals damage" already uses, spanning nothing at the start of the noun. */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Gain {
                    #[cfg(feature = "spanned_tree")]
                    span: gain_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Life {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::DeedGainLifePassive { deed } => {
                Ok(ParserNode::DeedGainLifePassive {
                    deed: boseiju_tree::ability_tree::deed::gain_life::GainLife {
                        player: player.clone(),
                        amount: boseiju_tree::ability_tree::number::Number::AnyNumber(
                            boseiju_tree::ability_tree::number::AnyNumber {
                                #[cfg(feature = "spanned_tree")]
                                span: end_span.empty_at_start(),
                            },
                        ),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(gain_span).merge(end_span),
                    },
                })
            }
        },
        /* "gain <number> life" is an active gain life deed with an implicit "you", the same
         * elided subject "draw a card" has.
         *
         * The imperative is what every "you may gain 1 life." and "... and gain 3 life." is
         * made of: the wrapper above supplies the "you", so the clause itself names no player
         * and the rules above it -- which all begin with a player reference -- cannot reach it. */
        rule! {
            [
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Gain {
                    #[cfg(feature = "spanned_tree")]
                    span: gain_span,
                })),
                ParserNode::Number { number },
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Life {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::DeedGainLifeActive { deed } => {
                Ok(ParserNode::DeedGainLifeActive {
                    deed: boseiju_tree::ability_tree::deed::gain_life::GainLife {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: gain_span.empty_at_start(),
                            },
                        ),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: gain_span.merge(end_span),
                    },
                })
            }
        },
        /* "gain life equal to <number>" is the same deed with the mirrored word order the
         * expression amounts take: "you may gain life equal to the damage dealt this way." */
        rule! {
            [
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Gain {
                    #[cfg(feature = "spanned_tree")]
                    span: gain_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Life {
                    #[cfg(feature = "spanned_tree")]
                    span: _life_span,
                })),
                ParserNode::LexerToken(Token::EnglishComparison(intermediate::EnglishComparison::Equal {
                    #[cfg(feature = "spanned_tree")]
                    span: _equal_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To {
                    #[cfg(feature = "spanned_tree")]
                    span: _to_span,
                })),
                ParserNode::Number { number },
            ] => ParserNode::DeedGainLifeActive { deed } => {
                Ok(ParserNode::DeedGainLifeActive {
                    deed: boseiju_tree::ability_tree::deed::gain_life::GainLife {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: gain_span.empty_at_start(),
                            },
                        ),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: gain_span.merge(&number.span()),
                    },
                })
            }
        },
    ]
    .into_iter()
}
