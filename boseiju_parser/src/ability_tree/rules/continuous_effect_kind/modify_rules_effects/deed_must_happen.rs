use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::continuous_effect;
use boseiju_tree::ability_tree::deed;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Wraps an active-form deed into the continuous effect that requires it.
///
/// The active-subject half of the requirement family, for the "target creature"
/// wordings `CreatureAction` cannot hold -- see
/// [`creature_must_do_action`](super::creature_must_do_action) for the passive
/// ones, which are the bulk of the corpus.
fn deed_must_happen(
    deed: deed::ActiveFormDeed,
    duration: boseiju_lexer::terminal::ForwardDuration,
    #[cfg(feature = "spanned_tree")] end_span: &boseiju_span::Span,
) -> ParserNode {
    ParserNode::ContinuousEffectKind {
        kind: continuous_effect::ContinuousEffectKind::ModifyRule(
            continuous_effect::modify_rules::ModifyRuleEffect::DeedMustHappen(
                continuous_effect::modify_rules::DeedMustHappenEffect {
                    #[cfg(feature = "spanned_tree")]
                    span: deed.span().merge(end_span),
                    deed: Box::new(deed),
                    duration,
                },
            ),
        ),
    }
}

pub fn rules() -> impl Iterator<Item = ParserRule> {
    [
        /* "<active creature> attacks <duration> if able" is a required deed:
         * "target creature attacks this turn if able." */
        rule! {
            [
                ParserNode::CreatureActive { creature },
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
                Ok(deed_must_happen(
                    deed::Deed::Attack(deed::attack::AttackActive::CreatureAttack(deed::attack::CreatureAttack {
                        creature: creature.clone(),
                        attacked: None,
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(attack_span),
                    })),
                    duration.clone(),
                    #[cfg(feature = "spanned_tree")]
                    if_able_span,
                ))
            }
        },
        /* "<active creature> blocks <duration> if able" is a required deed:
         * "target creature blocks this turn if able."
         *
         * The active voice names the blocker and leaves the attacker unsaid, which is what
         * `BlocksActive::blocked_creature` being optional is for. */
        rule! {
            [
                ParserNode::CreatureActive { creature },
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
                Ok(deed_must_happen(
                    deed::Deed::Blocks(deed::blocks::BlocksActive {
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
