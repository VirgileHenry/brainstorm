use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::deed::blocks;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<active creature> blocks" is an active blocks deed */
        blocking_rule(Form::Active),
        /* "<passive creature> blocks" is a passive blocks deed, the form a trigger reads */
        blocking_rule(Form::Passive),
        /* "<active creature> blocks <passive creature>" names the attacker that is blocked */
        blocking_blocked_rule(Form::Active),
        /* "<passive creature> blocks <passive creature>" names it in the passive form too, as in
         * "whenever a creature blocks a black or red creature" */
        blocking_blocked_rule(Form::Passive),
    ]
    .into_iter()
}

/// The two forms a blocks deed comes in, used only to declare each rule once per form:
/// the blocking creature is the one that changes, the blocked creature is always passive.
#[derive(Clone, Copy)]
enum Form {
    Active,
    Passive,
}

/// The "blocks" verb, which the lexer gives no tense: "block", "blocks" and
/// "blocked" are one and the same token.
fn blocks_token_id() -> usize {
    ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    }))
    .id()
}

/// "<creature> blocks", the intransitive form: the creature blocks, and which attacker
/// it blocked is left unsaid.
#[track_caller]
fn blocking_rule(form: Form) -> ParserRule {
    match form {
        Form::Active => ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CreatureActive {
                    creature: Default::default(),
                }
                .id(),
                blocks_token_id(),
            ]),
            merged: ParserNode::DeedBlocksActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CreatureActive { creature },
                    ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                        #[cfg(feature = "spanned_tree")]
                            span: blocks_span,
                    })),
                ] => Ok(ParserNode::DeedBlocksActive {
                    deed: blocks::Blocks {
                        creature: creature.clone(),
                        blocked_creature: None,
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(blocks_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        Form::Passive => ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CreaturePassive {
                    creature: Default::default(),
                }
                .id(),
                blocks_token_id(),
            ]),
            merged: ParserNode::DeedBlocksPassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CreaturePassive { creature },
                    ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                        #[cfg(feature = "spanned_tree")]
                            span: blocks_span,
                    })),
                ] => Ok(ParserNode::DeedBlocksPassive {
                    deed: blocks::Blocks {
                        creature: creature.clone(),
                        blocked_creature: None,
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(blocks_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    }
}

/// "<creature> blocks <passive creature>", the transitive form: the text names the
/// attacker that is blocked, as in "whenever this creature blocks a creature".
#[track_caller]
fn blocking_blocked_rule(form: Form) -> ParserRule {
    match form {
        Form::Active => ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CreatureActive {
                    creature: Default::default(),
                }
                .id(),
                blocks_token_id(),
                ParserNode::CreaturePassive {
                    creature: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedBlocksActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CreatureActive { creature },
                    ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks { .. })),
                    ParserNode::CreaturePassive {
                        creature: blocked_creature,
                    },
                ] => Ok(ParserNode::DeedBlocksActive {
                    deed: blocks::Blocks {
                        creature: creature.clone(),
                        blocked_creature: Some(blocked_creature.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(&blocked_creature.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        Form::Passive => ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CreaturePassive {
                    creature: Default::default(),
                }
                .id(),
                blocks_token_id(),
                ParserNode::CreaturePassive {
                    creature: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedBlocksPassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CreaturePassive { creature },
                    ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks { .. })),
                    ParserNode::CreaturePassive {
                        creature: blocked_creature,
                    },
                ] => Ok(ParserNode::DeedBlocksPassive {
                    deed: blocks::Blocks {
                        creature: creature.clone(),
                        blocked_creature: Some(blocked_creature.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(&blocked_creature.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    }
}
