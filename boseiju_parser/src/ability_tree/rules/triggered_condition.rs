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
        /* "<trigger condition> and <trigger condition>" is one ability answering either of them,
         * as in "when this enchantment enters and whenever an army you control attacks, amass
         * orcs 1." and "at the beginning of your upkeep and whenever you cast a black spell, put
         * a charge counter on this artifact."
         *
         * Written over two *finished* trigger conditions, the way the frequency clause below is,
         * so every opening word combines with every other: "when … and at the beginning of …",
         * "at the beginning of … and whenever …", and the conditional and "during your turn"
         * forms, all for free.
         *
         * The conjunction is stored as a `OneAmong`, not because the text says "or" -- it says
         * "and" -- but because that is what the ability does: each condition triggers it by
         * itself, so what the two name together is a set of *occasions*, one of which happens.
         * That is the same reading `OneAmong` already carries under a single trigger for the
         * event disjunction of "whenever this creature enters or attacks". */
        rule! {
            [
                ParserNode::TriggerCondition { condition: first },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _,
                })),
                ParserNode::TriggerCondition { condition: second },
            ] => ParserNode::TriggerCondition { condition } => {
                Ok(ParserNode::TriggerCondition {
                    condition: either_condition(first, second)?,
                })
            }
        },
    ]
    .into_iter()
    .chain(trigger_frequency_rules())
    .chain(standalone_frequency_rules())
    .chain(ordinal_draw_rules())
    .chain(ordinal_cast_rules())
}

/* Join two trigger conditions into the one condition that answers either of them, flattening a
 * left-hand side that is itself a join so that "when A and when B and when C" stays one list
 * rather than nesting -- the shape `object/creature/one_among.rs` builds for "or".
 *
 * The join carries no condition and no frequency of its own: an "if" clause or a "for the first
 * time each turn" written after the second condition belongs to that condition, and the
 * standalone "this ability triggers only once each turn." is hung on the finished ability by
 * `super::triggered_ability`, above this node. */
fn either_condition(
    first: &boseiju_tree::ability_tree::ability::triggered::TriggerCondition,
    second: &boseiju_tree::ability_tree::ability::triggered::TriggerCondition,
) -> Result<boseiju_tree::ability_tree::ability::triggered::TriggerCondition, &'static str> {
    use boseiju_tree::ability_tree::ability::triggered::TriggerCondition;
    use boseiju_tree::ability_tree::ability::triggered::TriggerConditionKind;

    const TOO_MANY: &str = "Too many alternatives for a single trigger condition";

    let mut alternatives = boseiju_tree::HeapArrayVec::new();
    match (&first.kind, &first.condition, &first.frequency) {
        (TriggerConditionKind::OneAmong(joined), None, None) => {
            for alternative in joined.references.iter() {
                alternatives.try_push(alternative.clone()).map_err(|_| TOO_MANY)?;
            }
        }
        _ => alternatives.try_push(first.clone()).map_err(|_| TOO_MANY)?,
    }
    alternatives.try_push(second.clone()).map_err(|_| TOO_MANY)?;

    Ok(TriggerCondition {
        kind: TriggerConditionKind::OneAmong(boseiju_tree::ability_tree::object::OneAmong {
            references: alternatives,
            #[cfg(feature = "spanned_tree")]
            span: first.span().merge(&second.span()),
        }),
        condition: None,
        frequency: None,
        #[cfg(feature = "spanned_tree")]
        span: first.span().merge(&second.span()),
    })
}

/* "this ability triggers only once each turn." and "this ability triggers only once." are the same
 * frequency limit written as a sentence of its own, after the ability it qualifies, instead of
 * inside the trigger condition the way "for the first time each turn" is: "whenever another dwarf
 * or equipment you control enters, draw a card. this ability triggers only once each turn." (148
 * printings), "when you cast your second noncreature spell in a turn, conjure a card named mox
 * sapphire into your hand. this ability triggers only once." (7).
 *
 * It says exactly what `TriggerFrequency` already means -- the ability answers the first occurrence
 * of its event inside a window -- so these build that node and nothing new, and
 * `super::triggered_ability` hangs it on the finished ability. Building a `ParserNode` of its own
 * rather than folding it into the ability rule keeps the two windows to one element there instead
 * of two near-identical eleven-token rules.
 *
 * "only once" with no window is the whole game, `OccurrenceWindow::EachGame`. */
fn standalone_frequency_rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    use boseiju_tree::ability_tree::ability::triggered::OccurrenceWindow;
    use boseiju_tree::ability_tree::ability::triggered::TriggerFrequency;
    use boseiju_tree::ability_tree::number::FlatNumber;

    [
        /* "this ability triggers only once each turn" is a once-per-turn frequency */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: this_span,
                })),
                ParserNode::LexerToken(Token::AbilityKind(intermediate::AbilityKind::Ability {
                    #[cfg(feature = "spanned_tree")]
                    span: _ability_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Trigger {
                    #[cfg(feature = "spanned_tree")]
                    span: _trigger_span,
                })),
                ParserNode::LexerToken(Token::AdverbialRestrictive(intermediate::AdverbialRestrictive::Only {
                    #[cfg(feature = "spanned_tree")]
                    span: _only_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Once {
                    #[cfg(feature = "spanned_tree")]
                    span: once_span,
                })),
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                    #[cfg(feature = "spanned_tree")]
                    span: each_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Turn {
                    #[cfg(feature = "spanned_tree")]
                    span: turn_span,
                })),
            ] => ParserNode::TriggerFrequency { frequency } => {
                Ok(ParserNode::TriggerFrequency {
                    frequency: TriggerFrequency {
                        occurrence: FlatNumber {
                            number: 1,
                            #[cfg(feature = "spanned_tree")]
                            span: *once_span,
                        },
                        window: OccurrenceWindow::EachTurn {
                            #[cfg(feature = "spanned_tree")]
                            span: each_span.merge(turn_span),
                        },
                        #[cfg(feature = "spanned_tree")]
                        span: this_span.merge(turn_span),
                    },
                })
            }
        },
        /* "this ability triggers only once" names no window, so the window is the whole game */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: this_span,
                })),
                ParserNode::LexerToken(Token::AbilityKind(intermediate::AbilityKind::Ability {
                    #[cfg(feature = "spanned_tree")]
                    span: _ability_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Trigger {
                    #[cfg(feature = "spanned_tree")]
                    span: _trigger_span,
                })),
                ParserNode::LexerToken(Token::AdverbialRestrictive(intermediate::AdverbialRestrictive::Only {
                    #[cfg(feature = "spanned_tree")]
                    span: only_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Once {
                    #[cfg(feature = "spanned_tree")]
                    span: once_span,
                })),
            ] => ParserNode::TriggerFrequency { frequency } => {
                Ok(ParserNode::TriggerFrequency {
                    frequency: TriggerFrequency {
                        occurrence: FlatNumber {
                            number: 1,
                            #[cfg(feature = "spanned_tree")]
                            span: *once_span,
                        },
                        window: OccurrenceWindow::EachGame {
                            #[cfg(feature = "spanned_tree")]
                            span: only_span.merge(once_span),
                        },
                        #[cfg(feature = "spanned_tree")]
                        span: this_span.merge(once_span),
                    },
                })
            }
        },
    ]
    .into_iter()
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
                        ParserNode::LexerToken(Token::CountSpecifier(_all)),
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
                                span: _all.span().merge(turn_span),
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

/* "whenever <player> draw(s) <possessive> <ordinal> card each turn" and
 * "whenever <player> cast(s) <possessive> <ordinal> <specified spell> each turn" are the two
 * families the corpus writes for a trigger on the N-th occurrence of its own event in a turn:
 * "whenever you draw your second card each turn, create two 1/1 black rat creature tokens.",
 * "whenever a player casts their second spell each turn, proliferate.", "whenever you cast your
 * first instant or sorcery spell each turn, draw a card." -- 73 and 89 printings respectively.
 *
 * The ordinal is the `TriggerFrequency` the file already builds for "for the first time each turn"
 * and not a count on the thing drawn or cast: "your second card" is one card, the second one of the
 * turn, and "your second spell" is one spell. So the event underneath is the plain "you draw a
 * card" / "you cast a spell" these rules would have built without the ordinal, and everything the
 * ordinal says lives in the frequency.
 *
 * Unlike "for the first time each turn", the ordinal sits *inside* the event phrase while the
 * window trails it, so this cannot be a postfix rule over a finished trigger condition the way
 * `trigger_frequency_rules` is: the ordinal has nowhere to wait between the two. Each rule
 * therefore spans the whole condition, from the opening "when"/"whenever" to "turn", and builds
 * its own event.
 *
 * Only the bare "each turn" window again, for the reason `trigger_frequency_rules` gives: the two
 * player-scoped spellings ("during each opponent's turn", "during each of your turns") are 10
 * printings between them and do not share a token shape with this one. */

/// The four openings both families below are generated over.
///
/// "when" and "whenever" open a trigger alike, and the possessive agrees with the subject --
/// "you cast **your** second spell" against "a player casts **their** second spell" -- so the
/// agreement of the verb and the shape of the possessive move together and only those two of the
/// four pairings are English. [`ParserNode::PlayerPassive`] covers "you" and "a player" alike, so
/// the agreement of the verb is the only thing that tells them apart.
fn ordinal_occurrence_openings() -> [(intermediate::EnglishWh, boseiju_lexer::Tense, Token); 4] {
    let your = Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    });
    let their = Token::EnglishPossessive(intermediate::EnglishPossessive::Their {
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    });
    let whenever = intermediate::EnglishWh::Whenever {
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    };
    let when = intermediate::EnglishWh::When {
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    };

    [
        (whenever, boseiju_lexer::Tense::BaseForm, your.clone()),
        (whenever, boseiju_lexer::Tense::ThirdPersonSingularPresent, their.clone()),
        (when, boseiju_lexer::Tense::BaseForm, your),
        (when, boseiju_lexer::Tense::ThirdPersonSingularPresent, their),
    ]
}

/// Wrap an event in a trigger condition whose frequency is the ordinal read off the text.
///
/// The twin of [`with_frequency`] for the inline spelling: there the condition already existed and
/// only grew a frequency, here the event and the frequency are built by the same rule.
fn ordinal_occurrence_condition(
    event: boseiju_tree::ability_tree::event::Event,
    occurrence: u32,
    #[cfg(feature = "spanned_tree")] occurrence_span: boseiju_span::Span,
    #[cfg(feature = "spanned_tree")] window_span: boseiju_span::Span,
    #[cfg(feature = "spanned_tree")] condition_span: boseiju_span::Span,
) -> boseiju_tree::ability_tree::ability::triggered::TriggerCondition {
    boseiju_tree::ability_tree::ability::triggered::TriggerCondition {
        kind: boseiju_tree::ability_tree::ability::triggered::TriggerConditionKind::Event(event),
        condition: None,
        frequency: Some(boseiju_tree::ability_tree::ability::triggered::TriggerFrequency {
            occurrence: boseiju_tree::ability_tree::number::FlatNumber {
                number: occurrence,
                #[cfg(feature = "spanned_tree")]
                span: occurrence_span,
            },
            window: boseiju_tree::ability_tree::ability::triggered::OccurrenceWindow::EachTurn {
                #[cfg(feature = "spanned_tree")]
                span: window_span,
            },
            #[cfg(feature = "spanned_tree")]
            span: occurrence_span.merge(&window_span),
        }),
        #[cfg(feature = "spanned_tree")]
        span: condition_span,
    }
}

fn ordinal_draw_rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    ordinal_occurrence_openings().into_iter().map(|(wh, tense, possessive)| {
        rule! {
            [
                /* The id of each of these three depends on a value the pattern only binds -- which
                 * opener, which agreement, which possessive -- hence the explicit id expression. */
                ParserNode::LexerToken(Token::EnglishWh(_wh)) = ParserNode::LexerToken(Token::EnglishWh(wh)),
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: _,
                    token: intermediate::PlayerAction::Draw { .. },
                })) = ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense,
                    token: intermediate::PlayerAction::Draw {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                })),
                ParserNode::LexerToken(_possessive) = ParserNode::LexerToken(possessive),
                ParserNode::LexerToken(Token::Number(intermediate::Number::Ordinal {
                    num,
                    #[cfg(feature = "spanned_tree")]
                    span: ordinal_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: card_span,
                })),
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                    #[cfg(feature = "spanned_tree")]
                    span: each_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Turn {
                    #[cfg(feature = "spanned_tree")]
                    span: turn_span,
                })),
            ] => ParserNode::TriggerCondition { condition } => {
                Ok(ParserNode::TriggerCondition {
                    condition: ordinal_occurrence_condition(
                        boseiju_tree::ability_tree::event::Event {
                            deed: boseiju_tree::ability_tree::deed::Deed::Draw(
                                boseiju_tree::ability_tree::deed::draw::DrawPassive {
                                    player: player.clone(),
                                    amount: boseiju_tree::ability_tree::number::Number::Flat(
                                        boseiju_tree::ability_tree::number::FlatNumber {
                                            number: 1,
                                            #[cfg(feature = "spanned_tree")]
                                            span: card_span.empty_at_start(),
                                        },
                                    ),
                                    #[cfg(feature = "spanned_tree")]
                                    span: player.span().merge(card_span),
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: player.span().merge(card_span),
                        },
                        *num,
                        #[cfg(feature = "spanned_tree")]
                        *ordinal_span,
                        #[cfg(feature = "spanned_tree")]
                        each_span.merge(turn_span),
                        #[cfg(feature = "spanned_tree")]
                        _wh.span().merge(turn_span),
                    ),
                })
            }
        }
    })
}

fn ordinal_cast_rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    ordinal_occurrence_openings().into_iter().map(|(wh, tense, possessive)| {
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishWh(_wh)) = ParserNode::LexerToken(Token::EnglishWh(wh)),
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: _,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        ..
                    },
                })) = ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                })),
                ParserNode::LexerToken(_possessive) = ParserNode::LexerToken(possessive),
                ParserNode::LexerToken(Token::Number(intermediate::Number::Ordinal {
                    num,
                    #[cfg(feature = "spanned_tree")]
                    span: ordinal_span,
                })),
                ParserNode::SpecifiedSpell { spell },
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                    #[cfg(feature = "spanned_tree")]
                    span: each_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Turn {
                    #[cfg(feature = "spanned_tree")]
                    span: turn_span,
                })),
            ] => ParserNode::TriggerCondition { condition } => {
                Ok(ParserNode::TriggerCondition {
                    condition: ordinal_occurrence_condition(
                        boseiju_tree::ability_tree::event::Event {
                            deed: boseiju_tree::ability_tree::deed::Deed::Cast(
                                boseiju_tree::ability_tree::deed::cast::CastPassive {
                                    caster: player.clone(),
                                    spell: boseiju_tree::ability_tree::object::Spell::Reference(
                                        boseiju_tree::ability_tree::object::reference::SpellReference {
                                            quantifier: boseiju_tree::ability_tree::quantifier::PassiveQuantifier::Count(
                                                boseiju_tree::ability_tree::quantifier::CountQuantifier {
                                                    number: boseiju_tree::ability_tree::number::Number::Flat(
                                                        boseiju_tree::ability_tree::number::FlatNumber {
                                                            number: 1,
                                                            #[cfg(feature = "spanned_tree")]
                                                            span: spell.span().empty_at_start(),
                                                        },
                                                    ),
                                                    #[cfg(feature = "spanned_tree")]
                                                    span: spell.span().empty_at_start(),
                                                },
                                            ),
                                            spell: spell.clone(),
                                            #[cfg(feature = "spanned_tree")]
                                            span: spell.span(),
                                        },
                                    ),
                                    mana_cost_waiver: None,
                                    #[cfg(feature = "spanned_tree")]
                                    span: player.span().merge(&spell.span()),
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: player.span().merge(&spell.span()),
                        },
                        *num,
                        #[cfg(feature = "spanned_tree")]
                        *ordinal_span,
                        #[cfg(feature = "spanned_tree")]
                        each_span.merge(turn_span),
                        #[cfg(feature = "spanned_tree")]
                        _wh.span().merge(turn_span),
                    ),
                })
            }
        }
    })
}
