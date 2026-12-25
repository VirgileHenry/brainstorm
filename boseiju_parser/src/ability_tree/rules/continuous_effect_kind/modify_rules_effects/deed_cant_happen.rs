use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::continuous_effect;
use boseiju_tree::ability_tree::deed;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Wraps an active-form deed into the continuous effect that forbids it.
///
/// Every "<active subject> can't <deed>" wording produces the same shape, only
/// the deed differs, so the span of the effect is the span of the deed: the
/// deed is always built from the whole clause, "can't" included.
fn deed_cant_happen(deed: deed::ActiveFormDeed) -> ParserNode {
    ParserNode::ContinuousEffectKind {
        kind: continuous_effect::ContinuousEffectKind::ModifyRule(
            continuous_effect::modify_rules::ModifyRuleEffect::DeedCantHappen(
                continuous_effect::modify_rules::DeedCantHappenEffect {
                    #[cfg(feature = "spanned_tree")]
                    span: deed.span(),
                    deed: Box::new(deed),
                },
            ),
        ),
    }
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<active creature> can't block" is a rule modification effect.
         *
         * The active voice names the blocker and leaves the attacker unsaid, which is what
         * `Blocks::blocked_creature` being optional is for. */
        rule! {
            [
                ParserNode::CreatureActive { creature },
                ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::Cant {
                    #[cfg(feature = "spanned_tree")]
                    span: _cant_span,
                })),
                ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                    #[cfg(feature = "spanned_tree")]
                    span: block_span,
                })),
            ] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(deed_cant_happen(deed::Deed::Blocks(deed::blocks::BlocksActive {
                    creature: creature.clone(),
                    blocked_creature: None,
                    #[cfg(feature = "spanned_tree")]
                    span: creature.span().merge(block_span),
                })))
            }
        },
        /* "<active creature> can't be blocked" is a rule modification effect.
         *
         * The passive voice names the attacker instead, and leaves the blocker unsaid, so the
         * deed is `BecomesBlocked` rather than `Blocks` with its participants swapped. */
        rule! {
            [
                ParserNode::CreatureActive { creature },
                ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::Cant {
                    #[cfg(feature = "spanned_tree")]
                    span: _cant_span,
                })),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Be {
                        #[cfg(feature = "spanned_tree")]
                        span: _be_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                    #[cfg(feature = "spanned_tree")]
                    span: block_span,
                })),
            ] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(deed_cant_happen(deed::Deed::BecomesBlocked(
                    deed::becomes_blocked::BecomesBlockedActive {
                        creature: creature.clone(),
                        blocking_creature: None,
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(block_span),
                    },
                )))
            }
        },
    ]
    .into_iter()
}
