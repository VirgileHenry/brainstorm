use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_lexer::terminal;
use boseiju_tree::ability_tree::action;
use boseiju_tree::ability_tree::continuous_effect;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Wraps a creature action into the continuous effect that requires it.
///
/// Every "<creature> <verb> <when> if able" wording produces the same shape,
/// only the action and the duration differ, so the span of the effect is the
/// whole clause: the action spans the subject and the verb, and the tail that
/// names the duration follows it.
fn creature_must_do(
    action: action::CreatureAction,
    duration: terminal::ForwardDuration,
    #[cfg(feature = "spanned_tree")] end_span: &boseiju_span::Span,
) -> ParserNode {
    ParserNode::ContinuousEffectKind {
        kind: continuous_effect::ContinuousEffectKind::ModifyRule(
            continuous_effect::modify_rules::ModifyRuleEffect::CreatureMustDoAction(
                continuous_effect::modify_rules::CreatureMustDoAction {
                    #[cfg(feature = "spanned_tree")]
                    span: action.span().merge(end_span),
                    action,
                    duration,
                },
            ),
        ),
    }
}

pub fn rules() -> impl Iterator<Item = ParserRule> {
    [
        /* "<creature> attacks each combat if able" is a rule modification effect: an attack
         * requirement that names no end to itself, hence the `Forever` duration. */
        rule! {
            [
                ParserNode::CreaturePassive { creature },
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                    #[cfg(feature = "spanned_tree")]
                    span: attack_span,
                })),
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                    #[cfg(feature = "spanned_tree")]
                    span: each_span,
                })),
                ParserNode::LexerToken(Token::Phase(terminal::Phase::Combat {
                    #[cfg(feature = "spanned_tree")]
                    span: combat_span,
                })),
                ParserNode::LexerToken(Token::EnglishConditional(intermediate::EnglishConditional::IfAble {
                    #[cfg(feature = "spanned_tree")]
                    span: if_able_span,
                })),
            ] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(creature_must_do(
                    action::CreatureAction::Attacks(action::CreatureAttacksAction {
                        creature: creature.clone(),
                        attacked_player: None,
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(attack_span),
                    }),
                    terminal::ForwardDuration::Forever {
                        #[cfg(feature = "spanned_tree")]
                        span: each_span.merge(combat_span),
                    },
                    #[cfg(feature = "spanned_tree")]
                    if_able_span,
                ))
            }
        },
        /* "<creature> attacks <duration> if able" is the same requirement, bounded to the slice of
         * the game the duration names: "target creature attacks this turn if able." */
        rule! {
            [
                ParserNode::CreaturePassive { creature },
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                    #[cfg(feature = "spanned_tree")]
                    span: attack_span,
                })),
                ParserNode::ForwardDuration { duration },
                ParserNode::LexerToken(Token::EnglishConditional(intermediate::EnglishConditional::IfAble {
                    #[cfg(feature = "spanned_tree")]
                    span: if_able_span,
                })),
            ] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(creature_must_do(
                    action::CreatureAction::Attacks(action::CreatureAttacksAction {
                        creature: creature.clone(),
                        attacked_player: None,
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(attack_span),
                    }),
                    duration.clone(),
                    #[cfg(feature = "spanned_tree")]
                    if_able_span,
                ))
            }
        },
        /* "<creature> blocks each combat if able" is a blocking requirement. The blocked creature
         * is unsaid, which is what `CreatureBlocksAction::blocked_creature` being optional is
         * for. */
        rule! {
            [
                ParserNode::CreaturePassive { creature },
                ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                    #[cfg(feature = "spanned_tree")]
                    span: block_span,
                })),
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                    #[cfg(feature = "spanned_tree")]
                    span: each_span,
                })),
                ParserNode::LexerToken(Token::Phase(terminal::Phase::Combat {
                    #[cfg(feature = "spanned_tree")]
                    span: combat_span,
                })),
                ParserNode::LexerToken(Token::EnglishConditional(intermediate::EnglishConditional::IfAble {
                    #[cfg(feature = "spanned_tree")]
                    span: if_able_span,
                })),
            ] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(creature_must_do(
                    action::CreatureAction::Blocks(action::CreatureBlocksAction {
                        creature: creature.clone(),
                        blocked_creature: None,
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(block_span),
                    }),
                    terminal::ForwardDuration::Forever {
                        #[cfg(feature = "spanned_tree")]
                        span: each_span.merge(combat_span),
                    },
                    #[cfg(feature = "spanned_tree")]
                    if_able_span,
                ))
            }
        },
        /* "<creature> blocks <duration> if able": "target creature blocks this turn if able." */
        rule! {
            [
                ParserNode::CreaturePassive { creature },
                ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                    #[cfg(feature = "spanned_tree")]
                    span: block_span,
                })),
                ParserNode::ForwardDuration { duration },
                ParserNode::LexerToken(Token::EnglishConditional(intermediate::EnglishConditional::IfAble {
                    #[cfg(feature = "spanned_tree")]
                    span: if_able_span,
                })),
            ] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(creature_must_do(
                    action::CreatureAction::Blocks(action::CreatureBlocksAction {
                        creature: creature.clone(),
                        blocked_creature: None,
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(block_span),
                    }),
                    duration.clone(),
                    #[cfg(feature = "spanned_tree")]
                    if_able_span,
                ))
            }
        },
    ]
    .into_iter()
}
