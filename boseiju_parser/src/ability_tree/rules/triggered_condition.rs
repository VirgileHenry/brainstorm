use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "At <instant>" make trigger conditions */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::At {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::RecurrentInstant {
                    instant: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::TriggerCondition {
                condition: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::At {
                        #[cfg(feature = "spanned_tree")]
                            span: at_span,
                    })),
                    ParserNode::RecurrentInstant { instant },
                ] => Ok(ParserNode::TriggerCondition {
                    condition: boseiju_tree::ability_tree::ability::triggered::TriggerCondition {
                        kind: boseiju_tree::ability_tree::ability::triggered::TriggerConditionKind::AtInstant(instant.clone()),
                        condition: None,
                        frequency: None,
                        #[cfg(feature = "spanned_tree")]
                        span: instant.span().merge(at_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "At <instant>, if <condition>" make conditonnal trigger conditions */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::At {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::RecurrentInstant {
                    instant: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishConditional(intermediate::EnglishConditional::If {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Condition {
                    condition: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::TriggerCondition {
                condition: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::At {
                        #[cfg(feature = "spanned_tree")]
                            span: at_span,
                    })),
                    ParserNode::RecurrentInstant { instant },
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma { .. })),
                    ParserNode::LexerToken(Token::EnglishConditional(intermediate::EnglishConditional::If {
                        #[cfg(feature = "spanned_tree")]
                            span: if_span,
                    })),
                    ParserNode::Condition { condition },
                ] => Ok(ParserNode::TriggerCondition {
                    condition: boseiju_tree::ability_tree::ability::triggered::TriggerCondition {
                        kind: boseiju_tree::ability_tree::ability::triggered::TriggerConditionKind::AtInstant(instant.clone()),
                        condition: Some(boseiju_tree::ability_tree::conditional::Conditional::If(
                            boseiju_tree::ability_tree::conditional::ConditionalIf {
                                condition: condition.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: condition.span().merge(if_span),
                            },
                        )),
                        frequency: None,
                        #[cfg(feature = "spanned_tree")]
                        span: instant.span().merge(at_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "<whenever> <event>" is a trigger condition */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishWh(intermediate::EnglishWh::Whenever {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Event {
                    event: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::TriggerCondition {
                condition: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishWh(intermediate::EnglishWh::Whenever {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::Event { event },
                ] => Ok(ParserNode::TriggerCondition {
                    condition: boseiju_tree::ability_tree::ability::triggered::TriggerCondition {
                        kind: boseiju_tree::ability_tree::ability::triggered::TriggerConditionKind::Event(event.clone()),
                        condition: None,
                        frequency: None,
                        #[cfg(feature = "spanned_tree")]
                        span: event.span().merge(start_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "<when> <event>" is a trigger condition */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishWh(intermediate::EnglishWh::When {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Event {
                    event: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::TriggerCondition {
                condition: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishWh(intermediate::EnglishWh::When {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::Event { event },
                ] => Ok(ParserNode::TriggerCondition {
                    condition: boseiju_tree::ability_tree::ability::triggered::TriggerCondition {
                        kind: boseiju_tree::ability_tree::ability::triggered::TriggerConditionKind::Event(event.clone()),
                        condition: None,
                        frequency: None,
                        #[cfg(feature = "spanned_tree")]
                        span: event.span().merge(start_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "<when> <condition>" is a state trigger condition (CR 603.8): the trigger
         * watches a state of the game and not an event, as in "when you control no
         * artifacts, sacrifice this creature." */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishWh(intermediate::EnglishWh::When {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::Condition { condition },
            ] => ParserNode::TriggerCondition { condition } => {
                Ok(ParserNode::TriggerCondition {
                    condition: boseiju_tree::ability_tree::ability::triggered::TriggerCondition {
                        kind: boseiju_tree::ability_tree::ability::triggered::TriggerConditionKind::State(condition.clone()),
                        condition: None,
                        frequency: None,
                        #[cfg(feature = "spanned_tree")]
                        span: condition.span().merge(start_span),
                    },
                })
            }
        },
        /* <whenever> <event>, if <condition> can also make a conditionnal trigger conditions */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishWh(intermediate::EnglishWh::Whenever {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Event {
                    event: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishConditional(intermediate::EnglishConditional::If {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Condition {
                    condition: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::TriggerCondition {
                condition: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishWh(intermediate::EnglishWh::Whenever {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::Event { event },
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma { .. })),
                    ParserNode::LexerToken(Token::EnglishConditional(intermediate::EnglishConditional::If {
                        #[cfg(feature = "spanned_tree")]
                            span: if_span,
                    })),
                    ParserNode::Condition { condition },
                ] => Ok(ParserNode::TriggerCondition {
                    condition: boseiju_tree::ability_tree::ability::triggered::TriggerCondition {
                        kind: boseiju_tree::ability_tree::ability::triggered::TriggerConditionKind::Event(event.clone()),
                        condition: Some(boseiju_tree::ability_tree::conditional::Conditional::If(
                            boseiju_tree::ability_tree::conditional::ConditionalIf {
                                condition: condition.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: condition.span().merge(if_span),
                            },
                        )),
                        frequency: None,
                        #[cfg(feature = "spanned_tree")]
                        span: condition.span().merge(start_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* <when> <event>, if <condition> can also make a conditionnal trigger conditions */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishWh(intermediate::EnglishWh::When {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Event {
                    event: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishConditional(intermediate::EnglishConditional::If {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Condition {
                    condition: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::TriggerCondition {
                condition: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishWh(intermediate::EnglishWh::When {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::Event { event },
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma { .. })),
                    ParserNode::LexerToken(Token::EnglishConditional(intermediate::EnglishConditional::If {
                        #[cfg(feature = "spanned_tree")]
                            span: if_span,
                    })),
                    ParserNode::Condition { condition },
                ] => Ok(ParserNode::TriggerCondition {
                    condition: boseiju_tree::ability_tree::ability::triggered::TriggerCondition {
                        kind: boseiju_tree::ability_tree::ability::triggered::TriggerConditionKind::Event(event.clone()),
                        condition: Some(boseiju_tree::ability_tree::conditional::Conditional::If(
                            boseiju_tree::ability_tree::conditional::ConditionalIf {
                                condition: condition.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: condition.span().merge(if_span),
                            },
                        )),
                        frequency: None,
                        #[cfg(feature = "spanned_tree")]
                        span: condition.span().merge(start_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "<whenever> <event> during your turn" is a conditional without comma or if */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishWh(intermediate::EnglishWh::Whenever {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Event {
                    event: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::During {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Turn {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::TriggerCondition {
                condition: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishWh(intermediate::EnglishWh::Whenever {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::Event { event },
                    ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::During {
                        #[cfg(feature = "spanned_tree")]
                            span: during_span,
                    })),
                    /* Fixme: a bit weird for a "your turn" ? Maybe it shall be a single token */
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your { .. })),
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Turn {
                        #[cfg(feature = "spanned_tree")]
                            span: turn_span,
                    })),
                ] => Ok(ParserNode::TriggerCondition {
                    condition: boseiju_tree::ability_tree::ability::triggered::TriggerCondition {
                        kind: boseiju_tree::ability_tree::ability::triggered::TriggerConditionKind::Event(event.clone()),
                        condition: Some(boseiju_tree::ability_tree::conditional::Conditional::If(
                            boseiju_tree::ability_tree::conditional::ConditionalIf {
                                condition: boseiju_tree::ability_tree::conditional::Condition::ThisIsYourTurn(
                                    boseiju_tree::ability_tree::conditional::ConditionThisIsYourTurn {
                                        #[cfg(feature = "spanned_tree")]
                                        span: during_span.merge(turn_span),
                                    },
                                ),
                                #[cfg(feature = "spanned_tree")]
                                span: during_span.merge(turn_span),
                            },
                        )),
                        frequency: None,
                        #[cfg(feature = "spanned_tree")]
                        span: event.span().merge(start_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "<when> <event> during your turn" is a conditional without comma or if */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishWh(intermediate::EnglishWh::When {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Event {
                    event: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::During {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Turn {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::TriggerCondition {
                condition: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishWh(intermediate::EnglishWh::When {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::Event { event },
                    ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::During {
                        #[cfg(feature = "spanned_tree")]
                            span: during_span,
                    })),
                    /* Fixme: a bit weird for a "your turn" ? Maybe it shall be a single token */
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your { .. })),
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Turn {
                        #[cfg(feature = "spanned_tree")]
                            span: turn_span,
                    })),
                ] => Ok(ParserNode::TriggerCondition {
                    condition: boseiju_tree::ability_tree::ability::triggered::TriggerCondition {
                        kind: boseiju_tree::ability_tree::ability::triggered::TriggerConditionKind::Event(event.clone()),
                        condition: Some(boseiju_tree::ability_tree::conditional::Conditional::If(
                            boseiju_tree::ability_tree::conditional::ConditionalIf {
                                condition: boseiju_tree::ability_tree::conditional::Condition::ThisIsYourTurn(
                                    boseiju_tree::ability_tree::conditional::ConditionThisIsYourTurn {
                                        #[cfg(feature = "spanned_tree")]
                                        span: during_span.merge(turn_span),
                                    },
                                ),
                                #[cfg(feature = "spanned_tree")]
                                span: during_span.merge(turn_span),
                            },
                        )),
                        frequency: None,
                        #[cfg(feature = "spanned_tree")]
                        span: event.span().merge(start_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
    .chain(trigger_frequency_rules())
}

/* "<trigger condition> for the first time <window>" limits a triggered ability to one occurrence
 * of its own event per window: "whenever you gain life for the first time each turn, surveil 1.",
 * "when you gain life for the first time each turn, return this card from your graveyard to your
 * hand.", "whenever an opponent loses life for the first time during each of their turns, put a
 * +1/+1 counter on ~ and draw a card."
 *
 * Written over the *finished* trigger condition rather than over "<whenever> <event> …", so every
 * way of opening a trigger -- "when", "whenever", "at <instant>", and the "during your turn" forms
 * above -- takes the clause for free and none of them needs a second copy of this rule.
 *
 * "time" has no token of its own: it reaches the parser as the `Time` named vote, which is the only
 * token the lexer has for the bare word. The ordinal is read off the text rather than fixed at one,
 * so "for the second time each turn" would need no new rule if a set ever printed it. */
/* Hang a frequency on an already-built trigger condition. The condition keeps everything it had:
 * "for the first time each turn" restricts how often the event is answered and says nothing about
 * what the event is or what else must hold when it happens. */
fn with_frequency(
    condition: &boseiju_tree::ability_tree::ability::triggered::TriggerCondition,
    occurrence: u32,
    window: boseiju_tree::ability_tree::ability::triggered::OccurrenceWindow,
    #[cfg(feature = "spanned_tree")] frequency_span: boseiju_span::Span,
    #[cfg(feature = "spanned_tree")] occurrence_span: boseiju_span::Span,
) -> boseiju_tree::ability_tree::ability::triggered::TriggerCondition {
    boseiju_tree::ability_tree::ability::triggered::TriggerCondition {
        frequency: Some(boseiju_tree::ability_tree::ability::triggered::TriggerFrequency {
            occurrence: boseiju_tree::ability_tree::number::FlatNumber {
                number: occurrence,
                #[cfg(feature = "spanned_tree")]
                span: occurrence_span,
            },
            window,
            #[cfg(feature = "spanned_tree")]
            span: frequency_span,
        }),
        #[cfg(feature = "spanned_tree")]
        span: condition.span().merge(&frequency_span),
        ..condition.clone()
    }
}

fn trigger_frequency_rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    use boseiju_tree::ability_tree::ability::triggered::OccurrenceWindow;

    /* Only the bare "each turn" window for now: the corpus writes it 52 times and the two
     * player-scoped spellings ("during each of your turns", "during each of their turns") three
     * times between them, and they do not share a token shape -- "your" reaches the parser as
     * `AmbiguousToken::Your` and "their" as `EnglishPossessive::Their` -- so they want a rule each
     * rather than a seventh element on this one. `OccurrenceWindow` already names all three. */
    std::iter::once(()).map(|()| {
        let expanded = [
            ParserNode::TriggerCondition {
                condition: Default::default(),
            }
            .id(),
            ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::For {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id(),
            ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id(),
            ParserNode::LexerToken(Token::Number(intermediate::Number::Ordinal {
                num: Default::default(),
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id(),
            ParserNode::LexerToken(Token::NamedVote(boseiju_lexer::terminal::NamedVote::Time {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id(),
            ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id(),
            ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Turn {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id(),
        ];

        super::ParserRule {
            expanded: super::RuleLhs::new(&expanded),
            merged: ParserNode::TriggerCondition {
                condition: Default::default(),
            }
            .id(),
            reduction: {
                |nodes: &[ParserNode]| match &nodes {
                    &[
                        ParserNode::TriggerCondition { condition },
                        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::For { .. })),
                        ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                            #[cfg(feature = "spanned_tree")]
                                span: the_span,
                        })),
                        ParserNode::LexerToken(Token::Number(intermediate::Number::Ordinal {
                            num,
                            #[cfg(feature = "spanned_tree")]
                                span: ordinal_span,
                        })),
                        ParserNode::LexerToken(Token::NamedVote(boseiju_lexer::terminal::NamedVote::Time { .. })),
                        ParserNode::LexerToken(Token::CountSpecifier(all)),
                        ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Turn {
                            #[cfg(feature = "spanned_tree")]
                                span: turn_span,
                        })),
                    ] => Ok(ParserNode::TriggerCondition {
                        condition: with_frequency(
                            condition,
                            *num,
                            OccurrenceWindow::EachTurn {
                                #[cfg(feature = "spanned_tree")]
                                span: all.span().merge(turn_span),
                            },
                            #[cfg(feature = "spanned_tree")]
                            ordinal_span.merge(turn_span),
                            #[cfg(feature = "spanned_tree")]
                            *the_span,
                        ),
                    }),
                    _ => Err("Provided tokens do not match rule definition"),
                }
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        }
    })
}
