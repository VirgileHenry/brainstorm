use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::action;
use boseiju_tree::ability_tree::continuous_effect;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Wraps a creature action into the continuous effect that narrows its participants.
///
/// The span of the effect is the span of the action: the action is built from the whole clause,
/// subject and "can ... only" included.
fn creature_can_only_do(action: action::CreatureAction) -> ParserNode {
    ParserNode::ContinuousEffectKind {
        kind: continuous_effect::ContinuousEffectKind::ModifyRule(
            continuous_effect::modify_rules::ModifyRuleEffect::CreatureCanOnlyDoAction(
                continuous_effect::modify_rules::CreatureCanOnlyDoAction {
                    #[cfg(feature = "spanned_tree")]
                    span: action.span(),
                    action,
                },
            ),
        ),
    }
}

pub fn rules() -> impl Iterator<Item = ParserRule> {
    [
        /* "<creature> can block only <creature>" is a rule modification effect: the subject may
         * block, and the only creatures it may block are the ones the tail names.
         *
         * The subject of the sentence is the blocker and the tail is what gets blocked, so the
         * two slots of `CreatureBlocksAction` are filled in the order the sentence says them.
         * The reverse wording, "<creature> can be blocked only by <creature>", is *not* this
         * node: it narrows the other slot, and with one child and no marker for which slot
         * "only" scopes over there is nothing here to tell the two apart. It stays unparsed. */
        rule! {
            [
                ParserNode::CreaturePassive { creature },
                ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::Can {
                    #[cfg(feature = "spanned_tree")]
                    span: _can_span,
                })),
                ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                    #[cfg(feature = "spanned_tree")]
                    span: _block_span,
                })),
                ParserNode::LexerToken(Token::AdverbialRestrictive(intermediate::AdverbialRestrictive::Only {
                    #[cfg(feature = "spanned_tree")]
                    span: _only_span,
                })),
                ParserNode::CreaturePassive { creature: blocked_creature },
            ] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(creature_can_only_do(action::CreatureAction::Blocks(
                    action::CreatureBlocksAction {
                        creature: creature.clone(),
                        blocked_creature: Some(blocked_creature.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(&blocked_creature.span()),
                    },
                )))
            }
        },
    ]
    .into_iter()
}
