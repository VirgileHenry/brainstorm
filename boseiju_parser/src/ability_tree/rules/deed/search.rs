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
        /* "search <zone> for <passive card>" is an active search deed with an implicit "you" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: boseiju_lexer::intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Search,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::ZoneReference {
                    zone: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                    intermediate::EnglishPreposition::For {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                ))
                .id(),
                ParserNode::CardPassive {
                    card: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedSearchActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token:
                            boseiju_lexer::intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Search,
                                #[cfg(feature = "spanned_tree")]
                                    span: search_span,
                            },
                    })),
                    ParserNode::ZoneReference { zone },
                    ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(intermediate::EnglishPreposition::For {
                        ..
                    })),
                    ParserNode::CardPassive { card },
                ] => Ok(ParserNode::DeedSearchActive {
                    deed: boseiju_tree::ability_tree::deed::search::SearchActive {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: search_span.empty_at_start(),
                            },
                        ),
                        zone: zone.clone(),
                        card: card.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: search_span.merge(&card.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active player reference> searches <zone> for <passive card>" is an active search deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerActive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: boseiju_lexer::intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Search,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::ZoneReference {
                    zone: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                    intermediate::EnglishPreposition::For {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                ))
                .id(),
                ParserNode::CardPassive {
                    card: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedSearchActive {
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
                                keyword_action: mtg_data::KeywordAction::Search,
                                ..
                            },
                    })),
                    ParserNode::ZoneReference { zone },
                    ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(intermediate::EnglishPreposition::For {
                        ..
                    })),
                    ParserNode::CardPassive { card },
                ] => Ok(ParserNode::DeedSearchActive {
                    deed: boseiju_tree::ability_tree::deed::search::SearchActive {
                        player: player.clone(),
                        zone: zone.clone(),
                        card: card.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&card.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive player reference> searches <zone> for <passive card>" is a passive search deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerPassive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: boseiju_lexer::intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Search,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::ZoneReference {
                    zone: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                    intermediate::EnglishPreposition::For {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                ))
                .id(),
                ParserNode::CardPassive {
                    card: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedSearchPassive {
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
                                keyword_action: mtg_data::KeywordAction::Search,
                                ..
                            },
                    })),
                    ParserNode::ZoneReference { zone },
                    ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(intermediate::EnglishPreposition::For {
                        ..
                    })),
                    ParserNode::CardPassive { card },
                ] => Ok(ParserNode::DeedSearchPassive {
                    deed: boseiju_tree::ability_tree::deed::search::SearchPassive {
                        player: player.clone(),
                        zone: zone.clone(),
                        card: card.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&card.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive player reference> search <zone> for <passive card>" is a passive search deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerPassive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: boseiju_lexer::intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Search,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::ZoneReference {
                    zone: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                    intermediate::EnglishPreposition::For {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                ))
                .id(),
                ParserNode::CardPassive {
                    card: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedSearchPassive {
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
                                keyword_action: mtg_data::KeywordAction::Search,
                                ..
                            },
                    })),
                    ParserNode::ZoneReference { zone },
                    ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(intermediate::EnglishPreposition::For {
                        ..
                    })),
                    ParserNode::CardPassive { card },
                ] => Ok(ParserNode::DeedSearchPassive {
                    deed: boseiju_tree::ability_tree::deed::search::SearchPassive {
                        player: player.clone(),
                        zone: zone.clone(),
                        card: card.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&card.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
}
