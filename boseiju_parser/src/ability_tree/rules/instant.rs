use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_lexer::terminal;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    let all_steps = [
        terminal::Step::Untap {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        terminal::Step::Upkeep {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        terminal::Step::Draw {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        terminal::Step::BeginningOfCombat {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        terminal::Step::DeclareAttackers {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        terminal::Step::DeclareBlockers {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        terminal::Step::FirstStrikeDamage {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        terminal::Step::Damage {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        terminal::Step::LastStrikeDamage {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        terminal::Step::EndOfCombat {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        terminal::Step::End {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        terminal::Step::Cleanup {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ];
    let steps_to_owned_instants = all_steps.into_iter().flat_map(|step| {
        [
            /* "the beginning of your <step>" is a owned instant */
            super::ParserRule {
                expanded: super::RuleLhs::new(&[
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    }))
                    .id(),
                    ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Beginning {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    }))
                    .id(),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    }))
                    .id(),
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    }))
                    .id(),
                    ParserNode::LexerToken(Token::Step(step)).id(),
                ]),
                merged: ParserNode::RecurrentInstant {
                    instant: Default::default(),
                }
                .id(),
                reduction: |nodes: &[ParserNode]| match &nodes {
                    &[
                        ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                            #[cfg(feature = "spanned_tree")]
                                span: start_span,
                        })),
                        ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Beginning { .. })),
                        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of { .. })),
                        ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                            #[cfg(feature = "spanned_tree")]
                                span: player_span,
                        })),
                        ParserNode::LexerToken(Token::Step(step)),
                    ] => Ok(ParserNode::RecurrentInstant {
                        instant: boseiju_tree::ability_tree::time::RecurrentInstant {
                            step_or_phase: boseiju_tree::ability_tree::time::StepOrPhase::Step(step.clone()),
                            owner: boseiju_tree::ability_tree::player::PlayerReference::You(
                                boseiju_tree::ability_tree::player::You {
                                    #[cfg(feature = "spanned_tree")]
                                    span: *player_span,
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: start_span.merge(&step.span()),
                        },
                    }),
                    _ => Err("Provided tokens do not match rule definition"),
                },
                creation_loc: super::ParserRuleDeclarationLocation::here(),
            },
            /* "the beginning of each <step>" is a owned instant for all players */
            super::ParserRule {
                expanded: super::RuleLhs::new(&[
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    }))
                    .id(),
                    ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Beginning {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    }))
                    .id(),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    }))
                    .id(),
                    ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    }))
                    .id(),
                    ParserNode::LexerToken(Token::Step(step)).id(),
                ]),
                merged: ParserNode::RecurrentInstant {
                    instant: Default::default(),
                }
                .id(),
                reduction: |nodes: &[ParserNode]| match &nodes {
                    &[
                        ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                            #[cfg(feature = "spanned_tree")]
                                span: start_span,
                        })),
                        ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Beginning { .. })),
                        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of { .. })),
                        ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                            #[cfg(feature = "spanned_tree")]
                                span: player_span,
                        })),
                        ParserNode::LexerToken(Token::Step(step)),
                    ] => Ok(ParserNode::RecurrentInstant {
                        instant: boseiju_tree::ability_tree::time::RecurrentInstant {
                            step_or_phase: boseiju_tree::ability_tree::time::StepOrPhase::Step(step.clone()),
                            owner: boseiju_tree::ability_tree::player::PlayerReference::SpecifiedPlayer(
                                boseiju_tree::ability_tree::player::SpecifiedPlayer {
                                    count: boseiju_tree::ability_tree::quantifier::PassiveQuantifier::Any(
                                        boseiju_tree::ability_tree::quantifier::Any {
                                            #[cfg(feature = "spanned_tree")]
                                            span: *player_span,
                                        },
                                    ),
                                    specifiers: None,
                                    #[cfg(feature = "spanned_tree")]
                                    span: *player_span,
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: start_span.merge(&step.span()),
                        },
                    }),
                    _ => Err("Provided tokens do not match rule definition"),
                },
                creation_loc: super::ParserRuleDeclarationLocation::here(),
            },
            /* "the beginning of your next <step>" is an incoming instant for "you" player */
            super::ParserRule {
                expanded: super::RuleLhs::new(&[
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    }))
                    .id(),
                    ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Beginning {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    }))
                    .id(),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    }))
                    .id(),
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    }))
                    .id(),
                    ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Next {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    }))
                    .id(),
                    ParserNode::LexerToken(Token::Step(step)).id(),
                ]),
                merged: ParserNode::IncomingInstant {
                    instant: Default::default(),
                }
                .id(),
                reduction: |nodes: &[ParserNode]| match &nodes {
                    &[
                        ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                            #[cfg(feature = "spanned_tree")]
                                span: start_span,
                        })),
                        ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Beginning { .. })),
                        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of { .. })),
                        ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                            #[cfg(feature = "spanned_tree")]
                                span: player_span,
                        })),
                        ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Next { .. })),
                        ParserNode::LexerToken(Token::Step(step)),
                    ] => Ok(ParserNode::IncomingInstant {
                        instant: boseiju_tree::ability_tree::time::IncomingInstant::NextStepOrPhase(
                            boseiju_tree::ability_tree::time::IncomingNextStepOrPhase {
                                step_or_phase: boseiju_tree::ability_tree::time::StepOrPhase::Step(step.clone()),
                                owner: boseiju_tree::ability_tree::player::PlayerReference::You(
                                    boseiju_tree::ability_tree::player::You {
                                        #[cfg(feature = "spanned_tree")]
                                        span: *player_span,
                                    },
                                ),
                                #[cfg(feature = "spanned_tree")]
                                span: step.span().merge(start_span),
                            },
                        ),
                    }),
                    _ => Err("Provided tokens do not match rule definition"),
                },
                creation_loc: super::ParserRuleDeclarationLocation::here(),
            },
            /* "the beginning of the <step>" is a recurrent instant with no stated owner:
             * "at the beginning of the end step, sacrifice this creature."
             *
             * Whose step it is is left out because it does not matter -- the step comes round
             * once a turn whoever's turn it is -- so this is the same instant "the beginning of
             * each <step>" above builds, and it takes the same any-player owner. The owner span
             * is empty at the article, where the player would have been written. */
            rule! {
                [
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span,
                    })),
                    ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Beginning {
                        #[cfg(feature = "spanned_tree")]
                        span: _beginning_span,
                    })),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                        #[cfg(feature = "spanned_tree")]
                        span: _of_span,
                    })),
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                        #[cfg(feature = "spanned_tree")]
                        span: _the_span,
                    })),
                    /* The id depends on which step this rule was generated for, and the
                     * pattern below only binds it -- hence the explicit id expression. */
                    ParserNode::LexerToken(Token::Step(step)) = ParserNode::LexerToken(Token::Step(step)),
                ] => ParserNode::RecurrentInstant { instant } => {
                    Ok(ParserNode::RecurrentInstant {
                        instant: boseiju_tree::ability_tree::time::RecurrentInstant {
                            step_or_phase: boseiju_tree::ability_tree::time::StepOrPhase::Step(step.clone()),
                            owner: any_player(
                                #[cfg(feature = "spanned_tree")]
                                start_span.empty_at_start(),
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: start_span.merge(&step.span()),
                        },
                    })
                }
            },
            /* "the beginning of the next <step>" is an incoming instant nobody owns:
             * "exile it at the beginning of the next end step."
             *
             * The sibling of the rule above, and it reads the article the same way: the next end
             * step is whichever comes first, whoever's turn it falls in, so the owner is the same
             * elided any-player (D-074). Unlike "the beginning of the <step>" this one happens
             * once rather than every turn, which is what makes it incoming rather than
             * recurrent. */
            rule! {
                [
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span,
                    })),
                    ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Beginning {
                        #[cfg(feature = "spanned_tree")]
                        span: _beginning_span,
                    })),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                        #[cfg(feature = "spanned_tree")]
                        span: _of_span,
                    })),
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                        #[cfg(feature = "spanned_tree")]
                        span: _the_span,
                    })),
                    ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Next {
                        #[cfg(feature = "spanned_tree")]
                        span: _next_span,
                    })),
                    /* The id depends on which step this rule was generated for, and the
                     * pattern below only binds it -- hence the explicit id expression. */
                    ParserNode::LexerToken(Token::Step(step)) = ParserNode::LexerToken(Token::Step(step)),
                ] => ParserNode::IncomingInstant { instant } => {
                    Ok(ParserNode::IncomingInstant {
                        instant: boseiju_tree::ability_tree::time::IncomingInstant::NextStepOrPhase(
                            boseiju_tree::ability_tree::time::IncomingNextStepOrPhase {
                                step_or_phase: boseiju_tree::ability_tree::time::StepOrPhase::Step(step.clone()),
                                owner: any_player(
                                    #[cfg(feature = "spanned_tree")]
                                    start_span.empty_at_start(),
                                ),
                                #[cfg(feature = "spanned_tree")]
                                span: start_span.merge(&step.span()),
                            },
                        ),
                    })
                }
            },
            /* "the <step> on your turn" is that step of every turn you take:
             * "at the beginning of combat on your turn, create a treasure token."
             *
             * This wording cannot go through "the beginning of your <step>" above, because it
             * says whose turn it is *after* the step rather than before it -- "beginning of
             * combat" is one step token, so there is nowhere in front of it to put the owner.
             * The instant it names is the same one either way: a step that comes round every
             * turn, owned by the player whose turn it is. */
            rule! {
                [
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span,
                    })),
                    /* The id depends on which step this rule was generated for, and the
                     * pattern below only binds it -- hence the explicit id expression. */
                    ParserNode::LexerToken(Token::Step(step)) = ParserNode::LexerToken(Token::Step(step)),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::On {
                        #[cfg(feature = "spanned_tree")]
                        span: _on_span,
                    })),
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                        #[cfg(feature = "spanned_tree")]
                        span: your_span,
                    })),
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Turn {
                        #[cfg(feature = "spanned_tree")]
                        span: turn_span,
                    })),
                ] => ParserNode::RecurrentInstant { instant } => {
                    Ok(ParserNode::RecurrentInstant {
                        instant: boseiju_tree::ability_tree::time::RecurrentInstant {
                            step_or_phase: boseiju_tree::ability_tree::time::StepOrPhase::Step(step.clone()),
                            owner: boseiju_tree::ability_tree::player::PlayerReference::You(
                                boseiju_tree::ability_tree::player::You {
                                    #[cfg(feature = "spanned_tree")]
                                    span: *your_span,
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: start_span.merge(turn_span),
                        },
                    })
                }
            },
            /* "the <step> on <player>'s turn" is that step of the turns a named player takes:
             * "at the beginning of combat on each opponent's turn, ~ deals 1 damage to you."
             *
             * The sibling of the rule above with the owner written out instead of "your", so the
             * player reference goes straight into the instant's owner. */
            rule! {
                [
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                        #[cfg(feature = "spanned_tree")]
                        span: start_span,
                    })),
                    /* The id depends on which step this rule was generated for, and the
                     * pattern below only binds it -- hence the explicit id expression. */
                    ParserNode::LexerToken(Token::Step(step)) = ParserNode::LexerToken(Token::Step(step)),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::On {
                        #[cfg(feature = "spanned_tree")]
                        span: _on_span,
                    })),
                    ParserNode::PlayerPassive { player },
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS {
                        #[cfg(feature = "spanned_tree")]
                        span: _apostrophe_span,
                    })),
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Turn {
                        #[cfg(feature = "spanned_tree")]
                        span: turn_span,
                    })),
                ] => ParserNode::RecurrentInstant { instant } => {
                    Ok(ParserNode::RecurrentInstant {
                        instant: boseiju_tree::ability_tree::time::RecurrentInstant {
                            step_or_phase: boseiju_tree::ability_tree::time::StepOrPhase::Step(step.clone()),
                            owner: player.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: start_span.merge(turn_span),
                        },
                    })
                }
            },
        ]
    });

    [steps_to_owned_instants].into_iter().flatten()
}

/// "any player", the owner an instant takes when the text does not name one.
///
/// "the beginning of each upkeep" already reads this way, and the two rules that spell the step
/// with a definite article mean the same thing: the step comes round whoever's turn it is. The
/// span is the caller's, so that an elided owner is located where it would have been written.
fn any_player(
    #[cfg(feature = "spanned_tree")] span: boseiju_span::Span,
) -> boseiju_tree::ability_tree::player::PassivePlayerReference {
    boseiju_tree::ability_tree::player::PlayerReference::SpecifiedPlayer(
        boseiju_tree::ability_tree::player::SpecifiedPlayer {
            count: boseiju_tree::ability_tree::quantifier::PassiveQuantifier::Any(
                boseiju_tree::ability_tree::quantifier::Any {
                    #[cfg(feature = "spanned_tree")]
                    span,
                },
            ),
            specifiers: None,
            #[cfg(feature = "spanned_tree")]
            span,
        },
    )
}
