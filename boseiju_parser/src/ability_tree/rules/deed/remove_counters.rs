use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_lexer::terminal;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Rules for "remove <number> <counter> from <permanent>".
///
/// The mirror image of [`super::put_counters`], with two differences the corpus
/// forces:
/// - the counter kind may be left out — "remove a counter from target
///   permanent", "remove up to five counters from target permanent" — which is
///   what `RemovableCounterKind::AnyCounter` is for. The bare noun lexes to the
///   untensed [`intermediate::AmbiguousToken::Counter`], the same token the
///   "counter a spell" verb uses, so the two are told apart by the shape of the
///   rule alone.
/// - both the active and the passive reading of the same wording are offered,
///   for the reason [`super::sacrifice`] and [`super::discard`] spell out: half
///   of this group is activation costs ("remove a +1/+1 counter from ~: draw a
///   card.") where only the passive deed reduces to an `AtomicCost`, and half is
///   imperatives ("remove up to five counters from target permanent.") where
///   only the active deed reduces to a `PlayerAction`. What surrounds the
///   wording picks the reading.
pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    let any_counter_rules = vec![
        /* "remove <number> counter(s) from <active permanent>" removes counters of no stated kind */
        rule! {
            [
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::PlayerAction::Remove {
                        #[cfg(feature = "spanned_tree")]
                        span: remove_span,
                    },
                })),
                ParserNode::Number { number },
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Counter {
                    #[cfg(feature = "spanned_tree")]
                    span: counter_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::From {
                    #[cfg(feature = "spanned_tree")]
                    span: _from_span,
                })),
                ParserNode::PermanentActive { permanent },
            ] => ParserNode::DeedRemoveCountersActive { deed } => {
                Ok(ParserNode::DeedRemoveCountersActive {
                    deed: boseiju_tree::ability_tree::deed::remove_counters::RemoveCountersActive {
                        object: permanent.clone(),
                        counters: std::iter::once(
                            boseiju_tree::ability_tree::deed::remove_counters::RemovableCounterOnPermanent {
                                amount: number.clone(),
                                counter: boseiju_tree::ability_tree::deed::remove_counters::RemovableCounterKind::AnyCounter {
                                    #[cfg(feature = "spanned_tree")]
                                    span: *counter_span,
                                },
                                #[cfg(feature = "spanned_tree")]
                                span: number.span().merge(counter_span),
                            },
                        )
                        .collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: remove_span.merge(&permanent.span()),
                    },
                })
            }
        },
        /* "remove <number> counter(s) from <passive permanent>" removes counters of no stated kind */
        rule! {
            [
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::PlayerAction::Remove {
                        #[cfg(feature = "spanned_tree")]
                        span: remove_span,
                    },
                })),
                ParserNode::Number { number },
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Counter {
                    #[cfg(feature = "spanned_tree")]
                    span: counter_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::From {
                    #[cfg(feature = "spanned_tree")]
                    span: _from_span,
                })),
                ParserNode::PermanentPassive { permanent },
            ] => ParserNode::DeedRemoveCountersPassive { deed } => {
                Ok(ParserNode::DeedRemoveCountersPassive {
                    deed: boseiju_tree::ability_tree::deed::remove_counters::RemoveCountersPassive {
                        object: permanent.clone(),
                        counters: std::iter::once(
                            boseiju_tree::ability_tree::deed::remove_counters::RemovableCounterOnPermanent {
                                amount: number.clone(),
                                counter: boseiju_tree::ability_tree::deed::remove_counters::RemovableCounterKind::AnyCounter {
                                    #[cfg(feature = "spanned_tree")]
                                    span: *counter_span,
                                },
                                #[cfg(feature = "spanned_tree")]
                                span: number.span().merge(counter_span),
                            },
                        )
                        .collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: remove_span.merge(&permanent.span()),
                    },
                })
            }
        },
    ];

    let named_counter_rules = terminal::Counter::all()
        .flat_map(|counter| {
            [
                /* "remove <number> <counter> from <active permanent>" removes counters of a stated kind */
                rule! {
                    [
                        ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                            tense: boseiju_lexer::Tense::BaseForm,
                            token: intermediate::PlayerAction::Remove {
                                #[cfg(feature = "spanned_tree")]
                                span: remove_span,
                            },
                        })),
                        ParserNode::Number { number },
                        /* The id depends on which counter this rule was generated for, and the
                         * pattern below only binds it -- hence the explicit id expression. */
                        ParserNode::LexerToken(Token::Counter(counter))
                            = ParserNode::LexerToken(Token::Counter(counter)),
                        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::From {
                            #[cfg(feature = "spanned_tree")]
                            span: _from_span,
                        })),
                        ParserNode::PermanentActive { permanent },
                    ] => ParserNode::DeedRemoveCountersActive { deed } => {
                        Ok(ParserNode::DeedRemoveCountersActive {
                            deed: boseiju_tree::ability_tree::deed::remove_counters::RemoveCountersActive {
                                object: permanent.clone(),
                                counters: std::iter::once(
                                    boseiju_tree::ability_tree::deed::remove_counters::RemovableCounterOnPermanent {
                                        amount: number.clone(),
                                        counter: boseiju_tree::ability_tree::deed::remove_counters::RemovableCounterKind::NewCounter(
                                            counter.clone(),
                                        ),
                                        #[cfg(feature = "spanned_tree")]
                                        span: number.span().merge(&counter.span),
                                    },
                                )
                                .collect(),
                                #[cfg(feature = "spanned_tree")]
                                span: remove_span.merge(&permanent.span()),
                            },
                        })
                    }
                },
                /* "remove <number> <counter> from <passive permanent>" removes counters of a stated kind */
                rule! {
                    [
                        ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                            tense: boseiju_lexer::Tense::BaseForm,
                            token: intermediate::PlayerAction::Remove {
                                #[cfg(feature = "spanned_tree")]
                                span: remove_span,
                            },
                        })),
                        ParserNode::Number { number },
                        ParserNode::LexerToken(Token::Counter(counter))
                            = ParserNode::LexerToken(Token::Counter(counter)),
                        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::From {
                            #[cfg(feature = "spanned_tree")]
                            span: _from_span,
                        })),
                        ParserNode::PermanentPassive { permanent },
                    ] => ParserNode::DeedRemoveCountersPassive { deed } => {
                        Ok(ParserNode::DeedRemoveCountersPassive {
                            deed: boseiju_tree::ability_tree::deed::remove_counters::RemoveCountersPassive {
                                object: permanent.clone(),
                                counters: std::iter::once(
                                    boseiju_tree::ability_tree::deed::remove_counters::RemovableCounterOnPermanent {
                                        amount: number.clone(),
                                        counter: boseiju_tree::ability_tree::deed::remove_counters::RemovableCounterKind::NewCounter(
                                            counter.clone(),
                                        ),
                                        #[cfg(feature = "spanned_tree")]
                                        span: number.span().merge(&counter.span),
                                    },
                                )
                                .collect(),
                                #[cfg(feature = "spanned_tree")]
                                span: remove_span.merge(&permanent.span()),
                            },
                        })
                    }
                },
            ]
        })
        .collect::<Vec<_>>();

    [any_counter_rules, named_counter_rules].into_iter().flatten()
}
