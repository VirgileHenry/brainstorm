use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::deed;
use boseiju_tree::ability_tree::object;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Builds the "one among" deed of "<deed> or <deed>".
///
/// The rule is binary, so "<a> or <b> or <c>" nests to the left: when the left
/// hand side already is a one among deed, its alternatives are spliced in
/// instead of nested, so that every alternative of a single enumeration ends up
/// as a sibling of the others.
fn one_among_deeds(left: &deed::PassiveFormDeed, right: &deed::PassiveFormDeed) -> Result<deed::PassiveFormDeed, &'static str> {
    const TOO_MANY: &str = "Too many alternatives for a single one among deed";

    let mut references = boseiju_tree::HeapArrayVec::new();
    match left {
        deed::Deed::OneAmong(alternatives) => {
            for alternative in alternatives.references.iter() {
                references.try_push(alternative.clone()).map_err(|_| TOO_MANY)?;
            }
        }
        left => references.try_push(left.clone()).map_err(|_| TOO_MANY)?,
    }
    references.try_push(right.clone()).map_err(|_| TOO_MANY)?;

    Ok(deed::Deed::OneAmong(object::OneAmong {
        references,
        #[cfg(feature = "spanned_tree")]
        span: left.span().merge(&right.span()),
    }))
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "enters" alone is an etb deed of the subject shared with the deed it is
         * enumerated with, as in "whenever ~ attacks or enters" */
        ParserRule {
            expanded: RuleLhs::new(
                &[ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Enters {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id()],
            ),
            merged: ParserNode::DeedPassiveFormSharedSubject {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Enters {
                        #[cfg(feature = "spanned_tree")]
                            span: enters_span,
                    })),
                ] => Ok(ParserNode::DeedPassiveFormSharedSubject {
                    deed: deed::Deed::Etb(deed::etb::EntersTheBattlefield {
                        permanent: object::Permanent::PreviouslyMentionned(object::PreviouslyMentionned {
                            #[cfg(feature = "spanned_tree")]
                            span: enters_span.empty_at_start(),
                        }),
                        #[cfg(feature = "spanned_tree")]
                        span: *enters_span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "attacks" alone is an attack deed of the subject shared with the deed it is
         * enumerated with, as in "whenever ~ enters or attacks" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedPassiveFormSharedSubject {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Attack {
                        #[cfg(feature = "spanned_tree")]
                            span: attack_span,
                    })),
                ] => Ok(ParserNode::DeedPassiveFormSharedSubject {
                    deed: deed::Deed::Attack(deed::attack::Attack::CreatureAttack(deed::attack::CreatureAttack {
                        creature: object::Creature::PreviouslyMentionned(object::PreviouslyMentionned {
                            #[cfg(feature = "spanned_tree")]
                            span: attack_span.empty_at_start(),
                        }),
                        #[cfg(feature = "spanned_tree")]
                        span: *attack_span,
                    })),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "blocks" alone is a blocks deed of the subject shared with the deed it is
         * enumerated with, as in "when this creature attacks or blocks" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedPassiveFormSharedSubject {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                        #[cfg(feature = "spanned_tree")]
                            span: blocks_span,
                    })),
                ] => Ok(ParserNode::DeedPassiveFormSharedSubject {
                    deed: deed::Deed::Blocks(deed::blocks::Blocks {
                        creature: object::Creature::PreviouslyMentionned(object::PreviouslyMentionned {
                            #[cfg(feature = "spanned_tree")]
                            span: blocks_span.empty_at_start(),
                        }),
                        blocked_creature: None,
                        #[cfg(feature = "spanned_tree")]
                        span: *blocks_span,
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "is turned face up" alone is a turn face up deed of the subject shared with
         * the deed it is enumerated with, as in "whenever ~ enters or is turned face up" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::EnglishVerb::Be {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::TurnedFaceUp {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedPassiveFormSharedSubject {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                        tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                        token:
                            intermediate::EnglishVerb::Be {
                                #[cfg(feature = "spanned_tree")]
                                    span: be_span,
                            },
                    })),
                    ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::TurnedFaceUp {
                        #[cfg(feature = "spanned_tree")]
                            span: turned_face_up_span,
                    })),
                ] => Ok(ParserNode::DeedPassiveFormSharedSubject {
                    deed: deed::Deed::TurnFaceUp(deed::turn_face_up::TurnFaceUp {
                        object: object::Permanent::PreviouslyMentionned(object::PreviouslyMentionned {
                            #[cfg(feature = "spanned_tree")]
                            span: be_span.empty_at_start(),
                        }),
                        #[cfg(feature = "spanned_tree")]
                        span: be_span.merge(turned_face_up_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive deed> or <shared subject deed>" is one among those deeds: the
         * subject is written once and both verbs share it */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::DeedPassiveForm {
                    deed: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::DeedPassiveFormSharedSubject {
                    deed: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::DeedPassiveForm { deed: left },
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or { .. })),
                    ParserNode::DeedPassiveFormSharedSubject { deed: right },
                ] => Ok(ParserNode::DeedPassiveForm {
                    deed: one_among_deeds(left, right)?,
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
}
