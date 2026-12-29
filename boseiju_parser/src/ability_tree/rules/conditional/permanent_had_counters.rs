//! "<permanent> had <number> <counter> on it/them" as a condition.
//!
//! The past tense sibling of [`super::permanent_has_counters`], and the dies-trigger idiom the
//! corpus writes this family in: "when this creature dies, if it had a +1/+1 counter on it, draw
//! a card", "whenever a creature you control leaves the battlefield, if it had counters on it,
//! put those counters on ~", "destroy target creature. if that creature had a +1/+1 counter on
//! it, create a 1/1 green snake creature token.".
//!
//! It is a condition of its own rather than another tense on the present one for the reason
//! [`super::past_copula_id`] already states: a condition node carries no tense, so reading "had"
//! with the present rule would say the permanent carries the counters now, when the whole point
//! of the wording is that the permanent has already left and the answer comes from its last
//! known information.
//!
//! Three things this reads that the present rule does not, all of them wordings the present
//! tense never appears in:
//!
//!   * **no kind at all.** "if it had counters on it" is the most common spelling of the family,
//!     and the bare plural lexes as the untensed [`intermediate::AmbiguousToken::Counter`] --
//!     the same token `rules/deed/remove_counters.rs` reads for "remove a counter from" -- not
//!     as a [`terminal::Counter`]. Hence the [`conditional::ConditionCounterKind`] child.
//!   * **no count at all.** "had counters on it" names no amount, and means at least one, so the
//!     amount is the implicit "one or more" and its span is empty at the counter word.
//!   * **a count of none.** "if it had no counters on it" and "if it had no time counters on it"
//!     write the amount as [`intermediate::EnglishNegation::No`], which is not a
//!     [`ParserNode::Number`] anywhere in the grammar; here it is read as a flat zero.
//!
//! The trailing pronoun is consumed without being recorded, exactly as on the present sibling:
//! "on it" and "on them" carry nothing beyond agreement with the subject.

use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_lexer::terminal;
use boseiju_tree::ability_tree::conditional;
use boseiju_tree::ability_tree::number;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The two pronouns the tail of the clause is written with, agreeing with the subject the same
/// way [`super::permanent_has_counters`] does.
fn tail_pronouns() -> [Token; 2] {
    [
        Token::EnglishPronoun(intermediate::EnglishPronoun::It {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }),
        Token::EnglishPronoun(intermediate::EnglishPronoun::Them {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }),
    ]
}

/// The amount "had counters on it" names without writing one: at least one counter.
///
/// `span` is the span of the counter word the amount was read off, so the implicit number is
/// recorded as empty at the start of it -- the convention every elided node in the grammar
/// follows.
fn at_least_one(#[cfg(feature = "spanned_tree")] span: &boseiju_span::Span) -> number::Number {
    number::Number::OrMore(number::OrMoreNumber {
        minimum: Box::new(number::Number::Flat(number::FlatNumber {
            number: 1,
            #[cfg(feature = "spanned_tree")]
            span: span.empty_at_start(),
        })),
        #[cfg(feature = "spanned_tree")]
        span: span.empty_at_start(),
    })
}

/// The amount "had no counters on it" names: none at all.
fn none_at_all(#[cfg(feature = "spanned_tree")] span: &boseiju_span::Span) -> number::Number {
    number::Number::Flat(number::FlatNumber {
        number: 0,
        #[cfg(feature = "spanned_tree")]
        span: *span,
    })
}

/// The simple past of "to have", the one tense this whole module is keyed on: oracle text writes
/// "it had" and "they had" with the same word, so there is nothing for the subject to agree with.
fn had() -> Token {
    Token::EnglishVerb(intermediate::TensedEnglishVerb {
        token: intermediate::EnglishVerb::Have {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        tense: boseiju_lexer::Tense::SimplePast,
    })
}

pub fn rules() -> impl Iterator<Item = ParserRule> {
    let stated_kind = terminal::Counter::all()
        .flat_map(|counter| {
            tail_pronouns().map(move |pronoun| {
                /* "<permanent passive> had <number> <counter> on it" is a permanent had
                 * counters condition */
                rule! {
                    [
                        ParserNode::PermanentPassive { permanent },
                        ParserNode::LexerToken(_had) = ParserNode::LexerToken(had()),
                        ParserNode::Number { number },
                        /* The id depends on which counter this rule was generated for, and the
                         * pattern below only binds it -- hence the explicit id expression. */
                        ParserNode::LexerToken(Token::Counter(counter)) = ParserNode::LexerToken(Token::Counter(counter)),
                        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::On {
                            #[cfg(feature = "spanned_tree")]
                            span: _on_span,
                        })),
                        /* Same again for the pronoun: "it" and "them" are the same token family. */
                        ParserNode::LexerToken(Token::EnglishPronoun(_pronoun))
                            = ParserNode::LexerToken(pronoun.clone()),
                    ] => ParserNode::Condition { condition } => {
                        Ok(ParserNode::Condition {
                            condition: conditional::Condition::PermanentHadCounters(
                                conditional::ConditionPermanentHadCounters {
                                    permanent: permanent.clone(),
                                    amount: number.clone(),
                                    counter: conditional::ConditionCounterKind::NewCounter(*counter),
                                    #[cfg(feature = "spanned_tree")]
                                    span: permanent.span().merge(&_pronoun.span()),
                                },
                            ),
                        })
                    }
                }
            })
        })
        .collect::<Vec<_>>();

    let unnamed_kind = tail_pronouns()
        .into_iter()
        .flat_map(|pronoun| {
            let counted = {
                let pronoun = pronoun.clone();
                /* "<permanent passive> had <number> counters on it" is a permanent had counters
                 * condition over any kind of counter */
                rule! {
                    [
                        ParserNode::PermanentPassive { permanent },
                        ParserNode::LexerToken(_had) = ParserNode::LexerToken(had()),
                        ParserNode::Number { number },
                        ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Counter {
                            #[cfg(feature = "spanned_tree")]
                            span: _counter_span,
                        })),
                        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::On {
                            #[cfg(feature = "spanned_tree")]
                            span: _on_span,
                        })),
                        ParserNode::LexerToken(Token::EnglishPronoun(_pronoun))
                            = ParserNode::LexerToken(pronoun),
                    ] => ParserNode::Condition { condition } => {
                        Ok(ParserNode::Condition {
                            condition: conditional::Condition::PermanentHadCounters(
                                conditional::ConditionPermanentHadCounters {
                                    permanent: permanent.clone(),
                                    amount: number.clone(),
                                    counter: conditional::ConditionCounterKind::AnyCounter {
                                        #[cfg(feature = "spanned_tree")]
                                        span: *_counter_span,
                                    },
                                    #[cfg(feature = "spanned_tree")]
                                    span: permanent.span().merge(&_pronoun.span()),
                                },
                            ),
                        })
                    }
                }
            };

            let uncounted = {
                let pronoun = pronoun.clone();
                /* "<permanent passive> had counters on it" is a permanent had counters condition
                 * over any kind of counter, with an implicit "one or more" */
                rule! {
                    [
                        ParserNode::PermanentPassive { permanent },
                        ParserNode::LexerToken(_had) = ParserNode::LexerToken(had()),
                        ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Counter {
                            #[cfg(feature = "spanned_tree")]
                            span: _counter_span,
                        })),
                        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::On {
                            #[cfg(feature = "spanned_tree")]
                            span: _on_span,
                        })),
                        ParserNode::LexerToken(Token::EnglishPronoun(_pronoun))
                            = ParserNode::LexerToken(pronoun),
                    ] => ParserNode::Condition { condition } => {
                        Ok(ParserNode::Condition {
                            condition: conditional::Condition::PermanentHadCounters(
                                conditional::ConditionPermanentHadCounters {
                                    permanent: permanent.clone(),
                                    amount: at_least_one(
                                        #[cfg(feature = "spanned_tree")]
                                        _counter_span,
                                    ),
                                    counter: conditional::ConditionCounterKind::AnyCounter {
                                        #[cfg(feature = "spanned_tree")]
                                        span: *_counter_span,
                                    },
                                    #[cfg(feature = "spanned_tree")]
                                    span: permanent.span().merge(&_pronoun.span()),
                                },
                            ),
                        })
                    }
                }
            };

            [counted, uncounted]
        })
        .collect::<Vec<_>>();

    let negated_stated_kind = terminal::Counter::all()
        .flat_map(|counter| {
            tail_pronouns().map(move |pronoun| {
                /* "<permanent passive> had no <counter> on it" is a permanent had counters
                 * condition over a count of none */
                rule! {
                    [
                        ParserNode::PermanentPassive { permanent },
                        ParserNode::LexerToken(_had) = ParserNode::LexerToken(had()),
                        ParserNode::LexerToken(Token::EnglishNegation(intermediate::EnglishNegation::No {
                            #[cfg(feature = "spanned_tree")]
                            span: _no_span,
                        })),
                        ParserNode::LexerToken(Token::Counter(counter)) = ParserNode::LexerToken(Token::Counter(counter)),
                        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::On {
                            #[cfg(feature = "spanned_tree")]
                            span: _on_span,
                        })),
                        ParserNode::LexerToken(Token::EnglishPronoun(_pronoun))
                            = ParserNode::LexerToken(pronoun.clone()),
                    ] => ParserNode::Condition { condition } => {
                        Ok(ParserNode::Condition {
                            condition: conditional::Condition::PermanentHadCounters(
                                conditional::ConditionPermanentHadCounters {
                                    permanent: permanent.clone(),
                                    amount: none_at_all(
                                        #[cfg(feature = "spanned_tree")]
                                        _no_span,
                                    ),
                                    counter: conditional::ConditionCounterKind::NewCounter(*counter),
                                    #[cfg(feature = "spanned_tree")]
                                    span: permanent.span().merge(&_pronoun.span()),
                                },
                            ),
                        })
                    }
                }
            })
        })
        .collect::<Vec<_>>();

    let negated_unnamed_kind = tail_pronouns()
        .into_iter()
        .map(|pronoun| {
            /* "<permanent passive> had no counters on it" is a permanent had counters condition
             * over any kind of counter and a count of none */
            rule! {
                [
                    ParserNode::PermanentPassive { permanent },
                    ParserNode::LexerToken(_had) = ParserNode::LexerToken(had()),
                    ParserNode::LexerToken(Token::EnglishNegation(intermediate::EnglishNegation::No {
                        #[cfg(feature = "spanned_tree")]
                        span: _no_span,
                    })),
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Counter {
                        #[cfg(feature = "spanned_tree")]
                        span: _counter_span,
                    })),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::On {
                        #[cfg(feature = "spanned_tree")]
                        span: _on_span,
                    })),
                    ParserNode::LexerToken(Token::EnglishPronoun(_pronoun))
                        = ParserNode::LexerToken(pronoun),
                ] => ParserNode::Condition { condition } => {
                    Ok(ParserNode::Condition {
                        condition: conditional::Condition::PermanentHadCounters(
                            conditional::ConditionPermanentHadCounters {
                                permanent: permanent.clone(),
                                amount: none_at_all(
                                    #[cfg(feature = "spanned_tree")]
                                    _no_span,
                                ),
                                counter: conditional::ConditionCounterKind::AnyCounter {
                                    #[cfg(feature = "spanned_tree")]
                                    span: *_counter_span,
                                },
                                #[cfg(feature = "spanned_tree")]
                                span: permanent.span().merge(&_pronoun.span()),
                            },
                        ),
                    })
                }
            }
        })
        .collect::<Vec<_>>();

    stated_kind
        .into_iter()
        .chain(unnamed_kind)
        .chain(negated_stated_kind)
        .chain(negated_unnamed_kind)
}
