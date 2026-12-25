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
        /* "discard <number>" is an active discard deed with an implicit "you" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: boseiju_lexer::intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Discard,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedDiscardActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token:
                            boseiju_lexer::intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Discard,
                                #[cfg(feature = "spanned_tree")]
                                    span: discard_span,
                            },
                    })),
                    ParserNode::Number { number },
                    ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                        #[cfg(feature = "spanned_tree")]
                            span: card_span,
                    })),
                ] => Ok(ParserNode::DeedDiscardActive {
                    deed: boseiju_tree::ability_tree::deed::discard::DiscardActive {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: discard_span.empty_at_start(),
                            },
                        ),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: discard_span.merge(card_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "discard <number> card(s)" is a passive discard deed with an implicit "you".
         *
         * The same wording already has the active reading right above, and the two live side
         * by side for the reason [`super::sacrifice`] spells out: in a cost
         * ("discard a card: draw a card.") only the passive deed reduces to an `AtomicCost`,
         * and in an imperative ("discard a card.") only the active deed reduces to a
         * `PlayerAction`, so what surrounds the wording picks the reading. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: boseiju_lexer::intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Discard,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedDiscardPassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token:
                            boseiju_lexer::intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Discard,
                                #[cfg(feature = "spanned_tree")]
                                    span: discard_span,
                            },
                    })),
                    ParserNode::Number { number },
                    ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                        #[cfg(feature = "spanned_tree")]
                            span: card_span,
                    })),
                ] => Ok(ParserNode::DeedDiscardPassive {
                    deed: boseiju_tree::ability_tree::deed::discard::DiscardPassive {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: discard_span.empty_at_start(),
                            },
                        ),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: discard_span.merge(card_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active player reference> discards <number>" is an active discard */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerActive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: boseiju_lexer::intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Discard,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedDiscardActive {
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
                                keyword_action: mtg_data::KeywordAction::Discard,
                                ..
                            },
                    })),
                    ParserNode::Number { number },
                    ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                        #[cfg(feature = "spanned_tree")]
                            span: card_span,
                    })),
                ] => Ok(ParserNode::DeedDiscardActive {
                    deed: boseiju_tree::ability_tree::deed::discard::DiscardActive {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(card_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active player reference> discard <number>" is an active discard.
         *
         * The bare infinitive is the inner clause of the causative "have <player> discard <number>". */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerActive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: boseiju_lexer::intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Discard,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedDiscardActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerActive { player },
                    ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token:
                            boseiju_lexer::intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Discard,
                                ..
                            },
                    })),
                    ParserNode::Number { number },
                    ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                        #[cfg(feature = "spanned_tree")]
                            span: card_span,
                    })),
                ] => Ok(ParserNode::DeedDiscardActive {
                    deed: boseiju_tree::ability_tree::deed::discard::DiscardActive {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(card_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive player reference> discards <number>" is an passive discard */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerPassive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: boseiju_lexer::intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Discard,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedDiscardPassive {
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
                                keyword_action: mtg_data::KeywordAction::Discard,
                                ..
                            },
                    })),
                    ParserNode::Number { number },
                    ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                        #[cfg(feature = "spanned_tree")]
                            span: card_span,
                    })),
                ] => Ok(ParserNode::DeedDiscardPassive {
                    deed: boseiju_tree::ability_tree::deed::discard::DiscardPassive {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(card_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive player reference> discard <number>" is an passive discard */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerPassive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: boseiju_lexer::intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Discard,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::DeedDiscardPassive {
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
                                keyword_action: mtg_data::KeywordAction::Discard,
                                ..
                            },
                    })),
                    ParserNode::Number { number },
                    ParserNode::LexerToken(boseiju_lexer::Token::GameTerm(intermediate::GameTerm::Card {
                        #[cfg(feature = "spanned_tree")]
                            span: card_span,
                    })),
                ] => Ok(ParserNode::DeedDiscardPassive {
                    deed: boseiju_tree::ability_tree::deed::discard::DiscardPassive {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(card_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
}
