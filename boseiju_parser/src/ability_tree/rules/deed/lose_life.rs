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
        /* "<player active> lose life equal to <number>" is an active lose life deed.
         *
         * When the amount is an expression rather than a figure, MTG writes it after the
         * noun ("loses life equal to the number of cards in their hand") instead of before
         * it, so the same deed needs the mirrored word order. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerActive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Lose {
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
            merged: ParserNode::DeedLoseLifeActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerActive { player },
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Lose { .. })),
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Life { .. })),
                    ParserNode::LexerToken(Token::EnglishComparison(intermediate::EnglishComparison::Equal { .. })),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To { .. })),
                    ParserNode::Number { number },
                ] => Ok(ParserNode::DeedLoseLifeActive {
                    deed: boseiju_tree::ability_tree::deed::lose_life::LoseLife {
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
        /* "<player passive> lose life equal to <number>" is a passive lose life deed. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerPassive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Lose {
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
            merged: ParserNode::DeedLoseLifePassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerPassive { player },
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Lose { .. })),
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Life { .. })),
                    ParserNode::LexerToken(Token::EnglishComparison(intermediate::EnglishComparison::Equal { .. })),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To { .. })),
                    ParserNode::Number { number },
                ] => Ok(ParserNode::DeedLoseLifePassive {
                    deed: boseiju_tree::ability_tree::deed::lose_life::LoseLife {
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
        /* "<player active> lose <number> life" is an active lose life deed. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerActive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Lose {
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
            merged: ParserNode::DeedLoseLifeActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerActive { player },
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Lose { .. })),
                    ParserNode::Number { number },
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Life {
                        #[cfg(feature = "spanned_tree")]
                            span: end_span,
                    })),
                ] => Ok(ParserNode::DeedLoseLifeActive {
                    deed: boseiju_tree::ability_tree::deed::lose_life::LoseLife {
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
        /* "<player passive> lose <number> life" is a passive lose life deed. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerPassive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Lose {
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
            merged: ParserNode::DeedLoseLifePassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerPassive { player },
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Lose { .. })),
                    ParserNode::Number { number },
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Life {
                        #[cfg(feature = "spanned_tree")]
                            span: end_span,
                    })),
                ] => Ok(ParserNode::DeedLoseLifePassive {
                    deed: boseiju_tree::ability_tree::deed::lose_life::LoseLife {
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
        /* "<player passive> lose life" names no amount, as in "whenever an opponent loses life,
         * ...": the event is the losing, whatever the amount was, so the amount is the "any
         * number" the amountless "deals damage" already uses. */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Lose {
                    #[cfg(feature = "spanned_tree")]
                    span: lose_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Life {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::DeedLoseLifePassive { deed } => {
                Ok(ParserNode::DeedLoseLifePassive {
                    deed: boseiju_tree::ability_tree::deed::lose_life::LoseLife {
                        player: player.clone(),
                        amount: boseiju_tree::ability_tree::number::Number::AnyNumber(
                            boseiju_tree::ability_tree::number::AnyNumber {
                                #[cfg(feature = "spanned_tree")]
                                span: end_span.empty_at_start(),
                            },
                        ),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(lose_span).merge(end_span),
                    },
                })
            }
        },
        /* "lose <number> life" is an active lose life deed with an implicit "you", the exact
         * mirror of the elided-subject rule `gain_life.rs` already has.
         *
         * It is what every "... and lose 2 life." is made of: "you draw two cards and lose 2
         * life." (Night's Whisper), "target player draws two cards and loses 2 life." (Sign in
         * Blood), "you draw two cards, lose 2 life, and get {e}{e}." (Live Fast). The
         * conjunction above supplies the subject, so the second clause names no player and
         * every rule above -- all of which begin with a player reference -- cannot reach it.
         * The and-list of imperatives and the sharing of a subject across it both already work;
         * only this one clause was missing, which is why "you gain 2 life and draw a card."
         * parsed and "you draw two cards and lose 2 life." did not. */
        rule! {
            [
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Lose {
                    #[cfg(feature = "spanned_tree")]
                    span: lose_span,
                })),
                ParserNode::Number { number },
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Life {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::DeedLoseLifeActive { deed } => {
                Ok(ParserNode::DeedLoseLifeActive {
                    deed: boseiju_tree::ability_tree::deed::lose_life::LoseLife {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: lose_span.empty_at_start(),
                            },
                        ),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: lose_span.merge(end_span),
                    },
                })
            }
        },
        /* "lose life equal to <number>" is the same deed with the mirrored word order the
         * expression amounts take, as in "draw a card and lose life equal to its mana value." */
        rule! {
            [
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Lose {
                    #[cfg(feature = "spanned_tree")]
                    span: lose_span,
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
            ] => ParserNode::DeedLoseLifeActive { deed } => {
                Ok(ParserNode::DeedLoseLifeActive {
                    deed: boseiju_tree::ability_tree::deed::lose_life::LoseLife {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: lose_span.empty_at_start(),
                            },
                        ),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: lose_span.merge(&number.span()),
                    },
                })
            }
        },
    ]
    .into_iter()
}
