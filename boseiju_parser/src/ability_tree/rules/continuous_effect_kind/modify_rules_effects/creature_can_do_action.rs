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

/// Wraps a creature action into the continuous effect that allows it beyond the rules.
///
/// `end_span` is the end of the clause, which is the action itself when the sentence stops
/// there and the "each combat" tail when it does not.
fn creature_can_do(
    action: action::CreatureAction,
    #[cfg(feature = "spanned_tree")] end_span: &boseiju_span::Span,
) -> ParserNode {
    ParserNode::ContinuousEffectKind {
        kind: continuous_effect::ContinuousEffectKind::ModifyRule(
            continuous_effect::modify_rules::ModifyRuleEffect::CreatureCanDoAction(
                continuous_effect::modify_rules::CreatureCanDoAction {
                    #[cfg(feature = "spanned_tree")]
                    span: action.span().merge(end_span),
                    action,
                },
            ),
        ),
    }
}

/// The blocking action of "<creature> can block <creature>", both slots in the order the
/// sentence says them: the subject blocks, the tail is what it may block.
fn blocks(
    creature: &boseiju_tree::ability_tree::object::PassiveCreature,
    blocked_creature: &boseiju_tree::ability_tree::object::PassiveCreature,
) -> action::CreatureAction {
    action::CreatureAction::Blocks(action::CreatureBlocksAction {
        creature: creature.clone(),
        blocked_creature: Some(blocked_creature.clone()),
        #[cfg(feature = "spanned_tree")]
        span: creature.span().merge(&blocked_creature.span()),
    })
}

pub fn rules() -> impl Iterator<Item = ParserRule> {
    [
        /* "<creature> can block <creature>" is a rule modification effect: a raised block limit.
         *
         * The number is not a child of this node, because it is already a child of the
         * participant: "any number of creatures" and "an additional creature" are ordinary
         * passive creatures carrying their own quantifier, which is why this rule reads the same
         * `CreaturePassive` every other blocking clause does. */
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
                ParserNode::CreaturePassive { creature: blocked_creature },
            ] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(creature_can_do(
                    blocks(creature, blocked_creature),
                    #[cfg(feature = "spanned_tree")]
                    &blocked_creature.span(),
                ))
            }
        },
        /* "<creature> can block <creature> each combat" is the same permission.
         *
         * "Each combat" is read and not recorded, for the reason `CreatureMustDoAction` does not
         * record "if able": a block limit applies per combat by definition, so the tail restates
         * the rules rather than bounding the effect. A tail that *does* bound it in time is
         * written after the whole clause ("... an additional creature this turn") and is read
         * outside, where every other continuous effect reads its duration. */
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
                ParserNode::CreaturePassive { creature: blocked_creature },
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                    #[cfg(feature = "spanned_tree")]
                    span: _each_span,
                })),
                ParserNode::LexerToken(Token::Phase(terminal::Phase::Combat {
                    #[cfg(feature = "spanned_tree")]
                    span: combat_span,
                })),
            ] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(creature_can_do(
                    blocks(creature, blocked_creature),
                    #[cfg(feature = "spanned_tree")]
                    combat_span,
                ))
            }
        },
    ]
    .into_iter()
}
