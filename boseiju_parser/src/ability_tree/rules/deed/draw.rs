use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "draw <number>" is an active draw deed with an implicit "you" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::PlayerAction::Draw {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedDrawActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token:
                            intermediate::PlayerAction::Draw {
                                #[cfg(feature = "spanned_tree")]
                                    span: draw_span,
                            },
                    })),
                    ParserNode::Number { number },
                    ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                        #[cfg(feature = "spanned_tree")]
                            span: card_span,
                    })),
                ] => Ok(ParserNode::DeedDrawActive {
                    deed: boseiju_tree::ability_tree::deed::draw::DrawActive {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: draw_span.empty_at_start(),
                            },
                        ),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: draw_span.merge(card_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active player reference> draws <number>" is an active draw */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerActive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::PlayerAction::Draw {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedDrawActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerActive { player },
                    ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                        tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                        token: intermediate::PlayerAction::Draw { .. },
                    })),
                    ParserNode::Number { number },
                    ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                        #[cfg(feature = "spanned_tree")]
                            span: card_span,
                    })),
                ] => Ok(ParserNode::DeedDrawActive {
                    deed: boseiju_tree::ability_tree::deed::draw::DrawActive {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(card_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active player reference> draw <number>" is an active draw.
         *
         * The bare infinitive is the inner clause of the causative "have <player> draw <number>":
         * the subject keeps its count ("have target player draw a card"), and only the agreement
         * of the verb tells this apart from the finite "<player> draws <number>" above. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerActive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::PlayerAction::Draw {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedDrawActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerActive { player },
                    ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token: intermediate::PlayerAction::Draw { .. },
                    })),
                    ParserNode::Number { number },
                    ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                        #[cfg(feature = "spanned_tree")]
                            span: card_span,
                    })),
                ] => Ok(ParserNode::DeedDrawActive {
                    deed: boseiju_tree::ability_tree::deed::draw::DrawActive {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(card_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive player reference> draws <number>" is an passive draw */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerPassive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::PlayerAction::Draw {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedDrawPassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerPassive { player },
                    ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                        tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                        token: intermediate::PlayerAction::Draw { .. },
                    })),
                    ParserNode::Number { number },
                    ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                        #[cfg(feature = "spanned_tree")]
                            span: card_span,
                    })),
                ] => Ok(ParserNode::DeedDrawPassive {
                    deed: boseiju_tree::ability_tree::deed::draw::DrawPassive {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(card_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive player reference> draw <number>" is an passive draw */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerPassive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::PlayerAction::Draw {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedDrawPassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerPassive { player },
                    ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token: intermediate::PlayerAction::Draw { .. },
                    })),
                    ParserNode::Number { number },
                    ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                        #[cfg(feature = "spanned_tree")]
                            span: card_span,
                    })),
                ] => Ok(ParserNode::DeedDrawPassive {
                    deed: boseiju_tree::ability_tree::deed::draw::DrawPassive {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(card_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
    .chain(equal_to_rules())
}

/// "<player> draw(s) cards equal to <number>": the mirrored word order of the five rules above.
///
/// When the amount is an expression rather than a figure, MTG writes it after the noun
/// ("draw cards equal to the number of creatures you control", "that player draws cards equal to
/// the difference") instead of before it, so every rule above needs this sibling, exactly as
/// `lose_life.rs` and `gain_life.rs` already have theirs.
///
/// The five are generated rather than spelled out: they differ only in the subject node they take
/// and the agreement of the verb, and a single `reduction` tells them apart by matching the
/// subject node it was handed — an absent one being the elided "you" of the bare imperative.
fn equal_to_rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    use boseiju_lexer::Tense;

    [
        /* "draw cards equal to <number>" is an active draw with an implicit "you" */
        (
            None,
            Tense::BaseForm,
            ParserNode::DeedDrawActive {
                deed: Default::default(),
            }
            .id(),
        ),
        /* "<active player reference> draws cards equal to <number>" is an active draw */
        (
            Some(
                ParserNode::PlayerActive {
                    player: Default::default(),
                }
                .id(),
            ),
            Tense::ThirdPersonSingularPresent,
            ParserNode::DeedDrawActive {
                deed: Default::default(),
            }
            .id(),
        ),
        /* The bare-infinitive inner clause of the causative "have <player> draw cards equal to
         * <number>" */
        (
            Some(
                ParserNode::PlayerActive {
                    player: Default::default(),
                }
                .id(),
            ),
            Tense::BaseForm,
            ParserNode::DeedDrawActive {
                deed: Default::default(),
            }
            .id(),
        ),
        /* "<passive player reference> draws cards equal to <number>" is a passive draw */
        (
            Some(
                ParserNode::PlayerPassive {
                    player: Default::default(),
                }
                .id(),
            ),
            Tense::ThirdPersonSingularPresent,
            ParserNode::DeedDrawPassive {
                deed: Default::default(),
            }
            .id(),
        ),
        /* Its bare-infinitive inner clause */
        (
            Some(
                ParserNode::PlayerPassive {
                    player: Default::default(),
                }
                .id(),
            ),
            Tense::BaseForm,
            ParserNode::DeedDrawPassive {
                deed: Default::default(),
            }
            .id(),
        ),
    ]
    .into_iter()
    .map(|(subject, tense, merged)| ParserRule {
        expanded: RuleLhs::new(
            &subject
                .into_iter()
                .chain([
                    ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                        tense,
                        token: intermediate::PlayerAction::Draw {
                            #[cfg(feature = "spanned_tree")]
                            span: Default::default(),
                        },
                    }))
                    .id(),
                    ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    }))
                    .id(),
                    ParserNode::LexerToken(boseiju_lexer::Token::EnglishComparison(
                        intermediate::EnglishComparison::Equal {
                            #[cfg(feature = "spanned_tree")]
                            span: Default::default(),
                        },
                    ))
                    .id(),
                    ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                        intermediate::EnglishPreposition::To {
                            #[cfg(feature = "spanned_tree")]
                            span: Default::default(),
                        },
                    ))
                    .id(),
                    ParserNode::Number {
                        number: Default::default(),
                    }
                    .id(),
                ])
                .collect::<Vec<_>>(),
        ),
        merged,
        reduction: |nodes: &[ParserNode]| match &nodes {
            /* The bare imperative: no subject node, so the drawing player is the elided "you". */
            &[
                ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                    /* either agreement, whichever one `expanded` let through */
                    tense: _,
                    token:
                        intermediate::PlayerAction::Draw {
                            #[cfg(feature = "spanned_tree")]
                                span: draw_span,
                        },
                })),
                ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card { .. })),
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishComparison(intermediate::EnglishComparison::Equal {
                    ..
                })),
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(intermediate::EnglishPreposition::To { .. })),
                ParserNode::Number { number },
            ] => Ok(ParserNode::DeedDrawActive {
                deed: boseiju_tree::ability_tree::deed::draw::DrawActive {
                    player: boseiju_tree::ability_tree::player::PlayerReference::You(boseiju_tree::ability_tree::player::You {
                        #[cfg(feature = "spanned_tree")]
                        span: draw_span.empty_at_start(),
                    }),
                    amount: number.clone(),
                    #[cfg(feature = "spanned_tree")]
                    span: draw_span.merge(&number.span()),
                },
            }),
            &[
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: _,
                    token: intermediate::PlayerAction::Draw { .. },
                })),
                ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card { .. })),
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishComparison(intermediate::EnglishComparison::Equal {
                    ..
                })),
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(intermediate::EnglishPreposition::To { .. })),
                ParserNode::Number { number },
            ] => Ok(ParserNode::DeedDrawActive {
                deed: boseiju_tree::ability_tree::deed::draw::DrawActive {
                    player: player.clone(),
                    amount: number.clone(),
                    #[cfg(feature = "spanned_tree")]
                    span: player.span().merge(&number.span()),
                },
            }),
            &[
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(boseiju_lexer::Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: _,
                    token: intermediate::PlayerAction::Draw { .. },
                })),
                ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card { .. })),
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishComparison(intermediate::EnglishComparison::Equal {
                    ..
                })),
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(intermediate::EnglishPreposition::To { .. })),
                ParserNode::Number { number },
            ] => Ok(ParserNode::DeedDrawPassive {
                deed: boseiju_tree::ability_tree::deed::draw::DrawPassive {
                    player: player.clone(),
                    amount: number.clone(),
                    #[cfg(feature = "spanned_tree")]
                    span: player.span().merge(&number.span()),
                },
            }),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    })
}
