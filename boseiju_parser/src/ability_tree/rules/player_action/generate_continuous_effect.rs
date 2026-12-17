use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_lexer::terminal::ForwardDuration;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "Until end of turn, <continuous effect>" makes a generated continuous effect. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::ForwardDuration(ForwardDuration::UntilEndOfTurn {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::ContinuousEffect {
                    effect: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::ForwardDuration(ForwardDuration::UntilEndOfTurn {
                        #[cfg(feature = "spanned_tree")]
                            span: until_eot_span,
                    })),
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma { .. })),
                    ParserNode::ContinuousEffect { effect },
                ] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::GenerateContinuousEffect(
                        boseiju_tree::ability_tree::player_action::generate_continuous_effect::GenerateContinuousEffect {
                            effect: effect.clone(),
                            duration: boseiju_lexer::terminal::ForwardDuration::UntilEndOfTurn {
                                #[cfg(feature = "spanned_tree")]
                                span: *until_eot_span,
                            },
                            #[cfg(feature = "spanned_tree")]
                            span: effect.span().merge(until_eot_span),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<continuous effect> until end of turn" makes a generated continuous effect. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::ContinuousEffect {
                    effect: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::ForwardDuration(ForwardDuration::UntilEndOfTurn {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::ContinuousEffect { effect },
                    ParserNode::LexerToken(Token::ForwardDuration(ForwardDuration::UntilEndOfTurn {
                        #[cfg(feature = "spanned_tree")]
                            span: until_eot_span,
                    })),
                ] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::GenerateContinuousEffect(
                        boseiju_tree::ability_tree::player_action::generate_continuous_effect::GenerateContinuousEffect {
                            effect: effect.clone(),
                            duration: boseiju_lexer::terminal::ForwardDuration::UntilEndOfTurn {
                                #[cfg(feature = "spanned_tree")]
                                span: *until_eot_span,
                            },
                            #[cfg(feature = "spanned_tree")]
                            span: effect.span().merge(until_eot_span),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
}
