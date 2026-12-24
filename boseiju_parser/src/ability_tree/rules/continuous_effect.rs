use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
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
    ]
    .into_iter()
}
