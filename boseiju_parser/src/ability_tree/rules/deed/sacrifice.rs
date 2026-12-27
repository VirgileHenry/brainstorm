use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<active player ref> sacrifices <passive permanent>" is an active sacrifice deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerActive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Sacrifice,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::PermanentPassive {
                    permanent: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedSacrificeActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerActive { player },
                    ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                        tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                        token:
                            intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Sacrifice,
                                ..
                            },
                    })),
                    ParserNode::PermanentPassive { permanent },
                ] => Ok(ParserNode::DeedSacrificeActive {
                    deed: boseiju_tree::ability_tree::deed::sacrifice::Sacrifice {
                        player: player.clone(),
                        permanent: permanent.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&permanent.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive player ref> sacrifices <passive permanent>" is a passive sacrifice deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerPassive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Sacrifice,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::PermanentPassive {
                    permanent: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedSacrificePassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerPassive { player },
                    ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                        tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                        token:
                            intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Sacrifice,
                                ..
                            },
                    })),
                    ParserNode::PermanentPassive { permanent },
                ] => Ok(ParserNode::DeedSacrificePassive {
                    deed: boseiju_tree::ability_tree::deed::sacrifice::Sacrifice {
                        player: player.clone(),
                        permanent: permanent.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&permanent.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "sacrifice <passive permanent>" is a passive sac deed with an implicit "you".
         *
         * The same wording also has the active reading right below. Which one a card
         * means is decided by what surrounds it: in a cost ("sacrifice a creature:")
         * only the passive deed reduces to an `AtomicCost`, and in an imperative
         * ("sacrifice a creature.") only the active deed reduces to a `PlayerAction`.
         * So both readings are offered here and the context picks one. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Sacrifice,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::PermanentPassive {
                    permanent: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedSacrificePassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token:
                            intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Sacrifice,
                                #[cfg(feature = "spanned_tree")]
                                    span: sac_span,
                            },
                    })),
                    ParserNode::PermanentPassive { permanent },
                ] => Ok(ParserNode::DeedSacrificePassive {
                    deed: boseiju_tree::ability_tree::deed::sacrifice::Sacrifice {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: sac_span.empty_at_start(),
                            },
                        ),
                        permanent: permanent.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(sac_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "sacrifice <passive permanent>" is an active sac deed with an implicit "you".
         *
         * This is the imperative reading, the one every other deed gives the bare
         * verb form: "sacrifice a creature." tells you to do it, exactly as
         * "draw a card." does, so like `rules/deed/draw.rs` it builds the active deed. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Sacrifice,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::PermanentPassive {
                    permanent: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedSacrificeActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token:
                            intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Sacrifice,
                                #[cfg(feature = "spanned_tree")]
                                    span: sac_span,
                            },
                    })),
                    ParserNode::PermanentPassive { permanent },
                ] => Ok(ParserNode::DeedSacrificeActive {
                    deed: boseiju_tree::ability_tree::deed::sacrifice::Sacrifice {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: sac_span.empty_at_start(),
                            },
                        ),
                        permanent: permanent.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(sac_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active player ref> sacrifice <passive permanent>" is an active sacrifice deed.
         *
         * The verb agrees with its subject, and "sacrifices" is only the third person
         * singular: "that player sacrifices a creature" but "you sacrifice a creature" and
         * "players sacrifice a creature". `rules/deed/discard.rs` reads both present forms
         * for each subject for the same reason, and without this one "whenever you
         * sacrifice a creature" has no event to be. */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Sacrifice,
                        #[cfg(feature = "spanned_tree")]
                        span: _sac_span,
                    },
                })),
                ParserNode::PermanentPassive { permanent },
            ] => ParserNode::DeedSacrificeActive { deed } => {
                Ok(ParserNode::DeedSacrificeActive {
                    deed: boseiju_tree::ability_tree::deed::sacrifice::Sacrifice {
                        player: player.clone(),
                        permanent: permanent.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&permanent.span()),
                    },
                })
            }
        },
        /* "<passive player ref> sacrifice <passive permanent>" is a passive sacrifice deed.
         *
         * The base-form sibling of the "<passive player ref> sacrifices" rule above, and the
         * one that makes "whenever you sacrifice a token, surveil 1." an event. */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Sacrifice,
                        #[cfg(feature = "spanned_tree")]
                        span: _sac_span,
                    },
                })),
                ParserNode::PermanentPassive { permanent },
            ] => ParserNode::DeedSacrificePassive { deed } => {
                Ok(ParserNode::DeedSacrificePassive {
                    deed: boseiju_tree::ability_tree::deed::sacrifice::Sacrifice {
                        player: player.clone(),
                        permanent: permanent.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&permanent.span()),
                    },
                })
            }
        },
    ]
    .into_iter()
}
