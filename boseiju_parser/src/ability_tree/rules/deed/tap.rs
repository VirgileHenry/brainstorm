use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/* "tapped" and "untapped" lex as `intermediate::CardState` rather than as a tense of the
 * keyword action, so the passive forms of these two deeds are spelled "<permanent> becomes
 * tapped" rather than with the verb alone. They are still the *same* deed seen from the
 * permanent's side, so they build `TapPassive` / `UntapPassive` here and reach a trigger
 * condition through `deed/passive_deeds.rs` and `rules/event.rs`, exactly like every other
 * passive deed. (`rules/event/object_gains_state.rs` looks like it covers them, but that
 * whole directory is declared by no `mod` and is written against an `Event` enum that no
 * longer exists, so it is dead code. See D-022.)
 *
 * The state vocabulary stays with *conditions*: a `CardState` after a copula is a condition
 * ("as long as ~ is tapped", built by `rules/conditional/permanent_has_state.rs`), while a
 * `CardState` after "become" is an event. */

/// "<passive permanent> become(s) tapped" is a passive tap deed.
///
/// `Tensed` folds the tense into the token id, so the rule has to be registered once per
/// tense the corpus writes: the third person singular on a trigger condition ("whenever ~
/// becomes tapped") and the base form under a modal ("if it would become tapped").
fn becomes_tapped_rule(tense: boseiju_lexer::Tense) -> ParserRule {
    ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::PermanentPassive {
                permanent: Default::default(),
            }
            .id(),
            ParserNode::LexerToken(boseiju_lexer::Token::EnglishVerb(intermediate::TensedEnglishVerb {
                token: intermediate::EnglishVerb::Become {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                },
                tense,
            }))
            .id(),
            ParserNode::LexerToken(boseiju_lexer::Token::CardState(intermediate::CardState::Tapped {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id(),
        ]),
        merged: ParserNode::TapPassive {
            deed: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[
                ParserNode::PermanentPassive { permanent },
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Become { .. },
                    ..
                })),
                ParserNode::LexerToken(boseiju_lexer::Token::CardState(intermediate::CardState::Tapped {
                    #[cfg(feature = "spanned_tree")]
                        span: state_span,
                })),
            ] => Ok(ParserNode::TapPassive {
                deed: boseiju_tree::ability_tree::deed::tap::Tap {
                    object: permanent.clone(),
                    #[cfg(feature = "spanned_tree")]
                    span: permanent.span().merge(state_span),
                },
            }),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    }
}

/// "<passive permanent> become(s) untapped" is a passive untap deed.
///
/// The twin of [`becomes_tapped_rule`]; see there for why it is registered once per tense.
fn becomes_untapped_rule(tense: boseiju_lexer::Tense) -> ParserRule {
    ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::PermanentPassive {
                permanent: Default::default(),
            }
            .id(),
            ParserNode::LexerToken(boseiju_lexer::Token::EnglishVerb(intermediate::TensedEnglishVerb {
                token: intermediate::EnglishVerb::Become {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                },
                tense,
            }))
            .id(),
            ParserNode::LexerToken(boseiju_lexer::Token::CardState(intermediate::CardState::Untapped {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id(),
        ]),
        merged: ParserNode::UntapPassive {
            deed: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[
                ParserNode::PermanentPassive { permanent },
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Become { .. },
                    ..
                })),
                ParserNode::LexerToken(boseiju_lexer::Token::CardState(intermediate::CardState::Untapped {
                    #[cfg(feature = "spanned_tree")]
                        span: state_span,
                })),
            ] => Ok(ParserNode::UntapPassive {
                deed: boseiju_tree::ability_tree::deed::untap::Untap {
                    object: permanent.clone(),
                    #[cfg(feature = "spanned_tree")]
                    span: permanent.span().merge(state_span),
                },
            }),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    }
}

/// "tap <passive permanent>" is a passive tap deed.
///
/// The cost reading of the bare verb. `cost/atomic_cost.rs` turns a `TapPassive` into an
/// `AtomicCost`, so "tap two untapped creatures you control:" needs the deed built from the
/// verb and a *passive* object -- until now the only thing that built `TapPassive` was
/// "<permanent> becomes tapped", which no cost is written as. `deed/sacrifice.rs` offers the
/// same pair for its own verb: the active reading above makes "tap target creature." an
/// imperative, this one makes "tap a creature:" a cost, and the surrounding context picks.
fn tap_passive_rule() -> ParserRule {
    rule! {
        [
            ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                tense: boseiju_lexer::Tense::BaseForm,
                token: intermediate::KeywordAction {
                    keyword_action: mtg_data::KeywordAction::Tap,
                    #[cfg(feature = "spanned_tree")]
                    span: tap_span,
                },
            })),
            ParserNode::PermanentPassive { permanent },
        ] => ParserNode::TapPassive { deed } => {
            Ok(ParserNode::TapPassive {
                deed: boseiju_tree::ability_tree::deed::tap::Tap {
                    object: permanent.clone(),
                    #[cfg(feature = "spanned_tree")]
                    span: permanent.span().merge(tap_span),
                },
            })
        }
    }
}

/// "untap <passive permanent>" is a passive untap deed.
///
/// The twin of [`tap_passive_rule`], and the one that reads "untap two untapped creatures you
/// control:" as a cost.
fn untap_passive_rule() -> ParserRule {
    rule! {
        [
            ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                tense: boseiju_lexer::Tense::BaseForm,
                token: intermediate::KeywordAction {
                    keyword_action: mtg_data::KeywordAction::Untap,
                    #[cfg(feature = "spanned_tree")]
                    span: untap_span,
                },
            })),
            ParserNode::PermanentPassive { permanent },
        ] => ParserNode::UntapPassive { deed } => {
            Ok(ParserNode::UntapPassive {
                deed: boseiju_tree::ability_tree::deed::untap::Untap {
                    object: permanent.clone(),
                    #[cfg(feature = "spanned_tree")]
                    span: permanent.span().merge(untap_span),
                },
            })
        }
    }
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        tap_passive_rule(),
        untap_passive_rule(),
        becomes_tapped_rule(boseiju_lexer::Tense::ThirdPersonSingularPresent),
        becomes_tapped_rule(boseiju_lexer::Tense::BaseForm),
        becomes_untapped_rule(boseiju_lexer::Tense::ThirdPersonSingularPresent),
        becomes_untapped_rule(boseiju_lexer::Tense::BaseForm),
        /* "tap <active permanent>" is an active tap deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Tap,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::PermanentActive {
                    permanent: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::TapActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token:
                            intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Tap,
                                #[cfg(feature = "spanned_tree")]
                                    span: tap_span,
                            },
                    })),
                    ParserNode::PermanentActive { permanent },
                ] => Ok(ParserNode::TapActive {
                    deed: boseiju_tree::ability_tree::deed::tap::Tap {
                        object: permanent.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(tap_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "untap <active permanent>" is an active untap deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Untap,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                }))
                .id(),
                ParserNode::PermanentActive {
                    permanent: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::UntapActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(boseiju_lexer::Token::KeywordAction(intermediate::TensedKeywordAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token:
                            intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Untap,
                                #[cfg(feature = "spanned_tree")]
                                    span: untap_span,
                            },
                    })),
                    ParserNode::PermanentActive { permanent },
                ] => Ok(ParserNode::UntapActive {
                    deed: boseiju_tree::ability_tree::deed::untap::Untap {
                        object: permanent.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(untap_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
}
