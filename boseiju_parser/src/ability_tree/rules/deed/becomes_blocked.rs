use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::deed::becomes_blocked;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/* "become(s) blocked" is the passive voice of the blocks deed, and it reads backwards from
 * `deed/blocks.rs`: there the creature in front of the verb is the *blocker*, here it is the
 * creature *being* blocked, and the blocker, when the text names one at all, comes after
 * "by". That swap is why this is a node of its own (`BecomesBlocked`) rather than two more
 * rules building `Blocks`: each voice makes a different participant the mandatory one, and
 * the corpus writes the bare "becomes blocked" more often than the "by <creature>" form, so
 * the blocker cannot be the required child.
 *
 * "blocked" carries no tense of its own — the lexer gives one tenseless
 * `CardActions::Blocks` for "block", "blocks" and "blocked" alike — so the voice is read off
 * the "become" in front of it, exactly as `deed/tap.rs` reads "becomes tapped". */

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<creature> become(s) blocked", the blocker left unsaid */
        becomes_blocked_rule(Form::Active, boseiju_lexer::Tense::ThirdPersonSingularPresent),
        becomes_blocked_rule(Form::Active, boseiju_lexer::Tense::BaseForm),
        becomes_blocked_rule(Form::Passive, boseiju_lexer::Tense::ThirdPersonSingularPresent),
        becomes_blocked_rule(Form::Passive, boseiju_lexer::Tense::BaseForm),
        /* "<creature> become(s) blocked by <passive creature>", which names the blocker */
        becomes_blocked_by_rule(Form::Active, boseiju_lexer::Tense::ThirdPersonSingularPresent),
        becomes_blocked_by_rule(Form::Active, boseiju_lexer::Tense::BaseForm),
        becomes_blocked_by_rule(Form::Passive, boseiju_lexer::Tense::ThirdPersonSingularPresent),
        becomes_blocked_by_rule(Form::Passive, boseiju_lexer::Tense::BaseForm),
    ]
    .into_iter()
}

/// The two forms the deed comes in, used only to declare each rule once per form:
/// the creature that becomes blocked is the one that changes, the blocker is always passive.
#[derive(Clone, Copy)]
enum Form {
    Active,
    Passive,
}

/// The "become" verb in the tense the rule is declared for, which is what tells the tenseless
/// "blocked" apart from the active "blocks".
fn become_token_id(tense: boseiju_lexer::Tense) -> usize {
    ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
        token: intermediate::EnglishVerb::Become {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        tense,
    }))
    .id()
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

/// "<creature> become(s) blocked", the form that leaves the blocker unsaid, as in
/// "whenever ~ becomes blocked, ...".
#[track_caller]
fn becomes_blocked_rule(form: Form, tense: boseiju_lexer::Tense) -> ParserRule {
    match form {
        Form::Active => ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CreatureActive {
                    creature: Default::default(),
                }
                .id(),
                become_token_id(tense),
                blocks_token_id(),
            ]),
            merged: ParserNode::DeedBecomesBlockedActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CreatureActive { creature },
                    ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                        token: intermediate::EnglishVerb::Become { .. },
                        ..
                    })),
                    ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                        #[cfg(feature = "spanned_tree")]
                            span: blocks_span,
                    })),
                ] => Ok(ParserNode::DeedBecomesBlockedActive {
                    deed: becomes_blocked::BecomesBlocked {
                        creature: creature.clone(),
                        blocking_creature: None,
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
                become_token_id(tense),
                blocks_token_id(),
            ]),
            merged: ParserNode::DeedBecomesBlockedPassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CreaturePassive { creature },
                    ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                        token: intermediate::EnglishVerb::Become { .. },
                        ..
                    })),
                    ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                        #[cfg(feature = "spanned_tree")]
                            span: blocks_span,
                    })),
                ] => Ok(ParserNode::DeedBecomesBlockedPassive {
                    deed: becomes_blocked::BecomesBlocked {
                        creature: creature.clone(),
                        blocking_creature: None,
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

/// "<creature> become(s) blocked by <passive creature>", the form that names the blocker, as
/// in "whenever ~ becomes blocked by a creature, ...".
#[track_caller]
fn becomes_blocked_by_rule(form: Form, tense: boseiju_lexer::Tense) -> ParserRule {
    match form {
        Form::Active => ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CreatureActive {
                    creature: Default::default(),
                }
                .id(),
                become_token_id(tense),
                blocks_token_id(),
                by_token_id(),
                ParserNode::CreaturePassive {
                    creature: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedBecomesBlockedActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CreatureActive { creature },
                    ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                        token: intermediate::EnglishVerb::Become { .. },
                        ..
                    })),
                    ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks { .. })),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::By { .. })),
                    ParserNode::CreaturePassive {
                        creature: blocking_creature,
                    },
                ] => Ok(ParserNode::DeedBecomesBlockedActive {
                    deed: becomes_blocked::BecomesBlocked {
                        creature: creature.clone(),
                        blocking_creature: Some(blocking_creature.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(&blocking_creature.span()),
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
                become_token_id(tense),
                blocks_token_id(),
                by_token_id(),
                ParserNode::CreaturePassive {
                    creature: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedBecomesBlockedPassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CreaturePassive { creature },
                    ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                        token: intermediate::EnglishVerb::Become { .. },
                        ..
                    })),
                    ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks { .. })),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::By { .. })),
                    ParserNode::CreaturePassive {
                        creature: blocking_creature,
                    },
                ] => Ok(ParserNode::DeedBecomesBlockedPassive {
                    deed: becomes_blocked::BecomesBlocked {
                        creature: creature.clone(),
                        blocking_creature: Some(blocking_creature.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(&blocking_creature.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    }
}

/// The "by" that introduces the blocker.
fn by_token_id() -> usize {
    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::By {
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    }))
    .id()
}
