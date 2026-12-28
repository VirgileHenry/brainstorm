use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::conditional;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<continuous effect kind>" is a continuous effect on its own */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::ContinuousEffectKind {
                kind: Default::default(),
            }
            .id()]),
            merged: ParserNode::ContinuousEffect {
                effect: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::ContinuousEffectKind { kind }] => Ok(ParserNode::ContinuousEffect {
                    effect: boseiju_tree::ability_tree::continuous_effect::ContinuousEffect {
                        kind: kind.clone(),
                        condition: None,
                        #[cfg(feature = "spanned_tree")]
                        span: kind.span(),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<continuous effect kind> as long as <condition>" is a continuous effect with a condition */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::ContinuousEffectKind {
                    kind: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConditional(intermediate::EnglishConditional::AsLongAs {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Condition {
                    condition: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::ContinuousEffect {
                effect: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::ContinuousEffectKind { kind },
                    ParserNode::LexerToken(Token::EnglishConditional(intermediate::EnglishConditional::AsLongAs {
                        #[cfg(feature = "spanned_tree")]
                            span: as_long_as_span,
                    })),
                    ParserNode::Condition { condition },
                ] => Ok(ParserNode::ContinuousEffect {
                    effect: boseiju_tree::ability_tree::continuous_effect::ContinuousEffect {
                        kind: kind.clone(),
                        condition: Some(conditional::Conditional::If(conditional::ConditionalIf {
                            condition: condition.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: condition.span().merge(as_long_as_span),
                        })),
                        #[cfg(feature = "spanned_tree")]
                        span: kind.span().merge(&condition.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "as long as <condition>, <continuous effect kind>" is a continuous effect with a condition */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishConditional(intermediate::EnglishConditional::AsLongAs {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Condition {
                    condition: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::ContinuousEffectKind {
                    kind: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::ContinuousEffect {
                effect: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishConditional(intermediate::EnglishConditional::AsLongAs {
                        #[cfg(feature = "spanned_tree")]
                            span: as_long_as_span,
                    })),
                    ParserNode::Condition { condition },
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma { .. })),
                    ParserNode::ContinuousEffectKind { kind },
                ] => Ok(ParserNode::ContinuousEffect {
                    effect: boseiju_tree::ability_tree::continuous_effect::ContinuousEffect {
                        kind: kind.clone(),
                        condition: Some(conditional::Conditional::If(conditional::ConditionalIf {
                            condition: condition.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: condition.span().merge(as_long_as_span),
                        })),
                        #[cfg(feature = "spanned_tree")]
                        span: kind.span().merge(as_long_as_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "during your turn, <continuous effect kind>" is a continuous effect conditioned on
         * whose turn it is.
         *
         * "During" is this wording's "as long as": the three words say the same thing as the
         * condition `triggered_condition.rs` builds out of them for "whenever <event> during
         * your turn", so the effect carries `Condition::ThisIsYourTurn` and nothing new is
         * needed below it. The preposition stays inside the rule rather than reducing to a
         * bare condition first, so that no rule reads "<condition>, <effect>" with no
         * conjunction in front of it -- a shape Oracle text never writes. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::During {
                    #[cfg(feature = "spanned_tree")]
                    span: during_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                    #[cfg(feature = "spanned_tree")]
                    span: _your_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Turn {
                    #[cfg(feature = "spanned_tree")]
                    span: turn_span,
                })),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::ContinuousEffectKind { kind },
            ] => ParserNode::ContinuousEffect { effect } => {
                Ok(ParserNode::ContinuousEffect {
                    effect: boseiju_tree::ability_tree::continuous_effect::ContinuousEffect {
                        kind: kind.clone(),
                        condition: Some(conditional::Conditional::If(conditional::ConditionalIf {
                            condition: conditional::Condition::ThisIsYourTurn(
                                conditional::ConditionThisIsYourTurn {
                                    #[cfg(feature = "spanned_tree")]
                                    span: during_span.merge(turn_span),
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: during_span.merge(turn_span),
                        })),
                        #[cfg(feature = "spanned_tree")]
                        span: during_span.merge(&kind.span()),
                    },
                })
            }
        },
        /* "<continuous effect kind> on each of your turns" is the postfix spelling of the
         * rule above, as in "you may play an additional land on each of your turns."
         *
         * "On each of your turns" says what "during your turn" says -- the effect applies on
         * the turns that are yours -- so it builds the same `Condition::ThisIsYourTurn`, and
         * the plural is not a repetition count: a continuous effect with no duration lasts
         * for as long as its source does, and the clause only says which of those turns it
         * is live on. The five words are read inside the rule rather than reducing to a bare
         * condition first, for the same reason the fronted form gives. */
        rule! {
            [
                ParserNode::ContinuousEffectKind { kind },
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::On {
                    #[cfg(feature = "spanned_tree")]
                    span: on_span,
                })),
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                    #[cfg(feature = "spanned_tree")]
                    span: _each_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: _of_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                    #[cfg(feature = "spanned_tree")]
                    span: _your_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Turn {
                    #[cfg(feature = "spanned_tree")]
                    span: turns_span,
                })),
            ] => ParserNode::ContinuousEffect { effect } => {
                Ok(ParserNode::ContinuousEffect {
                    effect: boseiju_tree::ability_tree::continuous_effect::ContinuousEffect {
                        kind: kind.clone(),
                        condition: Some(conditional::Conditional::If(conditional::ConditionalIf {
                            condition: conditional::Condition::ThisIsYourTurn(
                                conditional::ConditionThisIsYourTurn {
                                    #[cfg(feature = "spanned_tree")]
                                    span: on_span.merge(turns_span),
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: on_span.merge(turns_span),
                        })),
                        #[cfg(feature = "spanned_tree")]
                        span: kind.span().merge(turns_span),
                    },
                })
            }
        },
    ]
    .into_iter()
}
