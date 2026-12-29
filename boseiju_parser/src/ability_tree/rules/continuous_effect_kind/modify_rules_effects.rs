mod additional_land_plays;
mod creature_can_do_action;
mod creature_can_only_do_action;
mod creature_must_do_action;
mod deed_cant_happen;
mod deed_may_happen;
mod deed_must_happen;
mod maximum_hand_size;
mod play_with_revealed;
mod stack_object_cant_be_state;

use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::action;
use boseiju_tree::ability_tree::continuous_effect;
use boseiju_tree::ability_tree::object;
use boseiju_tree::ability_tree::quantifier;

use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Wraps a creature action into the continuous effect that forbids it.
///
/// Every "<creature> can't <action>" wording produces the same shape, only the
/// action differs, so the span of the effect is the span of the action: the
/// action is always built from the whole clause, "can't" included.
fn creature_cant_do(action: action::CreatureAction) -> ParserNode {
    ParserNode::ContinuousEffectKind {
        kind: continuous_effect::ContinuousEffectKind::ModifyRule(
            continuous_effect::modify_rules::ModifyRuleEffect::CreatureCantDoAction(
                continuous_effect::modify_rules::CreatureCantDoAction {
                    #[cfg(feature = "spanned_tree")]
                    span: action.span(),
                    action,
                },
            ),
        ),
    }
}

/// Any creature, as the implicit blocker of "<creature> can't be blocked".
///
/// The wording names no blocker, so the blocking creature is every creature,
/// and the node is implicit: it has no text of its own, hence an empty span.
fn any_creature(#[cfg(feature = "spanned_tree")] span: &boseiju_span::Span) -> object::PassiveCreature {
    object::Creature::Reference(object::reference::CreatureReference {
        quantifier: quantifier::PassiveQuantifier::Any(quantifier::Any {
            #[cfg(feature = "spanned_tree")]
            span: span.empty_at_end(),
        }),
        creature: object::specified_object::SpecifiedCreature {
            kind: object::kind::CreatureKind::Creature {
                #[cfg(feature = "spanned_tree")]
                span: span.empty_at_end(),
            },
            specifiers: None,
            #[cfg(feature = "spanned_tree")]
            span: span.empty_at_end(),
        },
        #[cfg(feature = "spanned_tree")]
        span: span.empty_at_end(),
    })
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<creature> can't attack" is a rule modification effect */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CreaturePassive {
                    creature: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::Cant {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::ContinuousEffectKind {
                kind: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CreaturePassive { creature },
                    ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::Cant { .. })),
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                        #[cfg(feature = "spanned_tree")]
                            span: attack_span,
                    })),
                ] => Ok(creature_cant_do(action::CreatureAction::Attacks(
                    action::CreatureAttacksAction {
                        creature: creature.clone(),
                        attacked_player: None,
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(attack_span),
                    },
                ))),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<creature> can't attack <player>" is a rule modification effect */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CreaturePassive {
                    creature: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::Cant {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::PlayerPassive {
                    player: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::ContinuousEffectKind {
                kind: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CreaturePassive { creature },
                    ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::Cant { .. })),
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Attack { .. })),
                    ParserNode::PlayerPassive { player },
                ] => Ok(creature_cant_do(action::CreatureAction::Attacks(
                    action::CreatureAttacksAction {
                        creature: creature.clone(),
                        attacked_player: Some(player.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(&player.span()),
                    },
                ))),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<creature> can't block" is a rule modification effect */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CreaturePassive {
                    creature: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::Cant {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::ContinuousEffectKind {
                kind: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CreaturePassive { creature },
                    ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::Cant { .. })),
                    ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                        #[cfg(feature = "spanned_tree")]
                            span: block_span,
                    })),
                ] => Ok(creature_cant_do(action::CreatureAction::Blocks(
                    action::CreatureBlocksAction {
                        creature: creature.clone(),
                        blocked_creature: None,
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(block_span),
                    },
                ))),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<creature> can't block <creature>" is a rule modification effect */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CreaturePassive {
                    creature: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::Cant {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::CreaturePassive {
                    creature: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::ContinuousEffectKind {
                kind: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CreaturePassive { creature },
                    ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::Cant { .. })),
                    ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks { .. })),
                    ParserNode::CreaturePassive {
                        creature: blocked_creature,
                    },
                ] => Ok(creature_cant_do(action::CreatureAction::Blocks(
                    action::CreatureBlocksAction {
                        creature: creature.clone(),
                        blocked_creature: Some(blocked_creature.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(&blocked_creature.span()),
                    },
                ))),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<creature> can't be blocked" is a rule modification effect: no creature can block it */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CreaturePassive {
                    creature: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::Cant {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Be {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                }))
                .id(),
                ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::ContinuousEffectKind {
                kind: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CreaturePassive { creature },
                    ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::Cant { .. })),
                    ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                        token: intermediate::EnglishVerb::Be { .. },
                        tense: boseiju_lexer::Tense::BaseForm,
                    })),
                    ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                        #[cfg(feature = "spanned_tree")]
                            span: block_span,
                    })),
                ] => Ok(creature_cant_do(action::CreatureAction::Blocks(
                    action::CreatureBlocksAction {
                        creature: any_creature(
                            #[cfg(feature = "spanned_tree")]
                            block_span,
                        ),
                        blocked_creature: Some(creature.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(block_span),
                    },
                ))),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
    .chain(maximum_hand_size::rules())
    .chain(deed_cant_happen::rules())
    .chain(stack_object_cant_be_state::rules())
    .chain(creature_must_do_action::rules())
    .chain(deed_must_happen::rules())
    .chain(deed_may_happen::rules())
    .chain(additional_land_plays::rules())
    .chain(creature_can_only_do_action::rules())
    .chain(creature_can_do_action::rules())
    .chain(play_with_revealed::rules())
}
