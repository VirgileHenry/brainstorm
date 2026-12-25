use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<active card>" is a revealed object, as in "reveal the top card of your library" */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::CardActive {
                card: Default::default(),
            }
            .id()]),
            merged: ParserNode::RevealedObject {
                revealed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::CardActive { card }] => Ok(ParserNode::RevealedObject {
                    revealed: boseiju_tree::ability_tree::deed::reveal::RevealedObject::ActiveCard(card.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive card>" is a revealed object, as in "reveal a creature card" */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::CardPassive {
                card: Default::default(),
            }
            .id()]),
            merged: ParserNode::RevealedObject {
                revealed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::CardPassive { card }] => Ok(ParserNode::RevealedObject {
                    revealed: boseiju_tree::ability_tree::deed::reveal::RevealedObject::PassiveCard(card.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<zone>" is a revealed object, as in "reveal your hand" */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::ZoneReference {
                zone: Default::default(),
            }
            .id()]),
            merged: ParserNode::RevealedObject {
                revealed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::ZoneReference { zone }] => Ok(ParserNode::RevealedObject {
                    revealed: boseiju_tree::ability_tree::deed::reveal::RevealedObject::Zone(zone.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "reveal <revealed object>" is an active reveal deed with an implicit "you" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: boseiju_lexer::intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Reveal,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::RevealedObject {
                    revealed: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedRevealActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token:
                            boseiju_lexer::intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Reveal,
                                #[cfg(feature = "spanned_tree")]
                                    span: reveal_span,
                            },
                    })),
                    ParserNode::RevealedObject { revealed },
                ] => Ok(ParserNode::DeedRevealActive {
                    deed: boseiju_tree::ability_tree::deed::reveal::RevealActive {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: reveal_span.empty_at_start(),
                            },
                        ),
                        revealed: revealed.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: reveal_span.merge(&revealed.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active player reference> reveals <revealed object>" is an active reveal deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerActive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: boseiju_lexer::intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Reveal,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::RevealedObject {
                    revealed: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedRevealActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerActive { player },
                    ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                        tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                        token:
                            boseiju_lexer::intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Reveal,
                                ..
                            },
                    })),
                    ParserNode::RevealedObject { revealed },
                ] => Ok(ParserNode::DeedRevealActive {
                    deed: boseiju_tree::ability_tree::deed::reveal::RevealActive {
                        player: player.clone(),
                        revealed: revealed.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&revealed.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive player reference> reveals <revealed object>" is a passive reveal deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerPassive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: boseiju_lexer::intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Reveal,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::RevealedObject {
                    revealed: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedRevealPassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerPassive { player },
                    ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                        tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                        token:
                            boseiju_lexer::intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Reveal,
                                ..
                            },
                    })),
                    ParserNode::RevealedObject { revealed },
                ] => Ok(ParserNode::DeedRevealPassive {
                    deed: boseiju_tree::ability_tree::deed::reveal::RevealPassive {
                        player: player.clone(),
                        revealed: revealed.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&revealed.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive player reference> reveal <revealed object>" is a passive reveal deed,
         * as in "whenever one or more players reveal a card" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerPassive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: boseiju_lexer::intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Reveal,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::RevealedObject {
                    revealed: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedRevealPassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerPassive { player },
                    ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token:
                            boseiju_lexer::intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Reveal,
                                ..
                            },
                    })),
                    ParserNode::RevealedObject { revealed },
                ] => Ok(ParserNode::DeedRevealPassive {
                    deed: boseiju_tree::ability_tree::deed::reveal::RevealPassive {
                        player: player.clone(),
                        revealed: revealed.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&revealed.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
}
