use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_lexer::terminal;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The unsaid subject of the imperative "put a +1/+1 counter on target creature."
///
/// The sentence names nobody, so the player is you and the node has no text of its own, hence an
/// empty span at the start of the verb. `rules/deed/sacrifice.rs` writes the same thing for the
/// same reason.
fn implicit_you<Q>(
    #[cfg(feature = "spanned_tree")] verb_span: &boseiju_span::Span,
) -> boseiju_tree::ability_tree::player::PlayerReference<Q>
where
    Q: boseiju_tree::ability_tree::quantifier::Quantifier,
{
    boseiju_tree::ability_tree::player::PlayerReference::You(boseiju_tree::ability_tree::player::You {
        #[cfg(feature = "spanned_tree")]
        span: verb_span.empty_at_start(),
    })
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "<player> put(s) <counters> on <permanent>" is a put-counters deed whose subject the text
     * names: "whenever you put one or more +1/+1 counters on a creature you control, ...",
     * "whenever an opponent puts a counter on a creature they control, ...".
     *
     * Unlike the two rules below these read the counters through `CounterOnPermanent` (D-179)
     * rather than spelling `<number> <counter>` out inline, so the family is four rules rather
     * than four per counter kind: one per tense the verb takes -- the base form after "you" and
     * "players", the third person singular after "an opponent" -- times the two voices, which
     * `PutCounters<Q>` ties together for the subject and the object alike. */
    let subject_rules = [
        boseiju_lexer::Tense::BaseForm,
        boseiju_lexer::Tense::ThirdPersonSingularPresent,
    ]
    .into_iter()
    .flat_map(|tense| {
        [
            rule! {
                [
                    ParserNode::PlayerActive { player } = ParserNode::PlayerActive { player: Default::default() },
                    ParserNode::LexerToken(Token::ActionKeyword(intermediate::TensedActionKeyword {
                        token: intermediate::ActionKeyword::Put {
                            #[cfg(feature = "spanned_tree")]
                            span: _put_span,
                        },
                        /* The tense decides the id, and the id side names it, so the pattern
                         * does not need to look at it again. */
                        tense: _,
                    })) = ParserNode::LexerToken(Token::ActionKeyword(intermediate::TensedActionKeyword {
                        token: intermediate::ActionKeyword::Put {
                            #[cfg(feature = "spanned_tree")]
                            span: Default::default(),
                        },
                        tense,
                    })),
                    ParserNode::CounterOnPermanent { counters },
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::On {
                        #[cfg(feature = "spanned_tree")]
                        span: _on_span,
                    })),
                    ParserNode::PermanentActive { permanent },
                ] => ParserNode::DeedPutCountersActive { deed } => {
                    Ok(ParserNode::DeedPutCountersActive {
                        deed: boseiju_tree::ability_tree::deed::put_counters::PutCounters {
                            player: player.clone(),
                            object: permanent.clone(),
                            counters: std::iter::once(counters.clone()).collect(),
                            #[cfg(feature = "spanned_tree")]
                            span: player.span().merge(&permanent.span()),
                        },
                    })
                }
            },
            rule! {
                [
                    ParserNode::PlayerPassive { player } = ParserNode::PlayerPassive { player: Default::default() },
                    ParserNode::LexerToken(Token::ActionKeyword(intermediate::TensedActionKeyword {
                        token: intermediate::ActionKeyword::Put {
                            #[cfg(feature = "spanned_tree")]
                            span: _put_span,
                        },
                        tense: _,
                    })) = ParserNode::LexerToken(Token::ActionKeyword(intermediate::TensedActionKeyword {
                        token: intermediate::ActionKeyword::Put {
                            #[cfg(feature = "spanned_tree")]
                            span: Default::default(),
                        },
                        tense,
                    })),
                    ParserNode::CounterOnPermanent { counters },
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::On {
                        #[cfg(feature = "spanned_tree")]
                        span: _on_span,
                    })),
                    ParserNode::PermanentPassive { permanent },
                ] => ParserNode::DeedPutCountersPassive { deed } => {
                    Ok(ParserNode::DeedPutCountersPassive {
                        deed: boseiju_tree::ability_tree::deed::put_counters::PutCounters {
                            player: player.clone(),
                            object: permanent.clone(),
                            counters: std::iter::once(counters.clone()).collect(),
                            #[cfg(feature = "spanned_tree")]
                            span: player.span().merge(&permanent.span()),
                        },
                    })
                }
            },
        ]
    })
    .collect::<Vec<_>>();

    let put_counters_rules = terminal::Counter::all()
        .flat_map(|counter| {
            [
                /* "put <number> <counter> on <active permanent reference>" is an active put counters deed */
                ParserRule {
                    expanded: RuleLhs::new(&[
                        ParserNode::LexerToken(Token::ActionKeyword(intermediate::TensedActionKeyword {
                            token: intermediate::ActionKeyword::Put {
                                #[cfg(feature = "spanned_tree")]
                                span: Default::default(),
                            },
                            tense: boseiju_lexer::Tense::BaseForm,
                        }))
                        .id(),
                        ParserNode::Number {
                            number: Default::default(),
                        }
                        .id(),
                        ParserNode::LexerToken(Token::Counter(counter)).id(),
                        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::On {
                            #[cfg(feature = "spanned_tree")]
                            span: Default::default(),
                        }))
                        .id(),
                        ParserNode::PermanentActive {
                            permanent: Default::default(),
                        }
                        .id(),
                    ]),
                    merged: ParserNode::DeedPutCountersActive {
                        deed: Default::default(),
                    }
                    .id(),
                    reduction: |nodes: &[ParserNode]| match &nodes {
                        &[
                            ParserNode::LexerToken(Token::ActionKeyword(intermediate::TensedActionKeyword {
                                token:
                                    intermediate::ActionKeyword::Put {
                                        #[cfg(feature = "spanned_tree")]
                                            span: put_span,
                                    },
                                tense: boseiju_lexer::Tense::BaseForm,
                            })),
                            ParserNode::Number { number },
                            ParserNode::LexerToken(Token::Counter(counter)),
                            ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::On { .. })),
                            ParserNode::PermanentActive { permanent },
                        ] => Ok(ParserNode::DeedPutCountersActive {
                            deed: boseiju_tree::ability_tree::deed::put_counters::PutCounters {
                                player: implicit_you(
                                    #[cfg(feature = "spanned_tree")]
                                    put_span,
                                ),
                                object: permanent.clone(),
                                counters: std::iter::once(boseiju_tree::ability_tree::deed::put_counters::CounterOnPermanent {
                                    amount: number.clone(),
                                    counter: boseiju_tree::ability_tree::deed::put_counters::CounterKind::NewCounter(
                                        counter.clone(),
                                    ),
                                    #[cfg(feature = "spanned_tree")]
                                    span: number.span().merge(&counter.span),
                                })
                                .collect(),
                                #[cfg(feature = "spanned_tree")]
                                span: permanent.span().merge(put_span),
                            },
                        }),
                        _ => Err("Provided tokens do not match rule definition"),
                    },
                    creation_loc: ParserRuleDeclarationLocation::here(),
                },
                /* "put <number> <counter> on <passive permanent reference>" is an passive put counters deed */
                ParserRule {
                    expanded: RuleLhs::new(&[
                        ParserNode::LexerToken(Token::ActionKeyword(intermediate::TensedActionKeyword {
                            token: intermediate::ActionKeyword::Put {
                                #[cfg(feature = "spanned_tree")]
                                span: Default::default(),
                            },
                            tense: boseiju_lexer::Tense::BaseForm,
                        }))
                        .id(),
                        ParserNode::Number {
                            number: Default::default(),
                        }
                        .id(),
                        ParserNode::LexerToken(Token::Counter(counter)).id(),
                        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::On {
                            #[cfg(feature = "spanned_tree")]
                            span: Default::default(),
                        }))
                        .id(),
                        ParserNode::PermanentPassive {
                            permanent: Default::default(),
                        }
                        .id(),
                    ]),
                    merged: ParserNode::DeedPutCountersPassive {
                        deed: Default::default(),
                    }
                    .id(),
                    reduction: |nodes: &[ParserNode]| match &nodes {
                        &[
                            ParserNode::LexerToken(Token::ActionKeyword(intermediate::TensedActionKeyword {
                                token:
                                    intermediate::ActionKeyword::Put {
                                        #[cfg(feature = "spanned_tree")]
                                            span: put_span,
                                    },
                                tense: boseiju_lexer::Tense::BaseForm,
                            })),
                            ParserNode::Number { number },
                            ParserNode::LexerToken(Token::Counter(counter)),
                            ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::On { .. })),
                            ParserNode::PermanentPassive { permanent },
                        ] => Ok(ParserNode::DeedPutCountersPassive {
                            deed: boseiju_tree::ability_tree::deed::put_counters::PutCounters {
                                player: implicit_you(
                                    #[cfg(feature = "spanned_tree")]
                                    put_span,
                                ),
                                object: permanent.clone(),
                                counters: std::iter::once(boseiju_tree::ability_tree::deed::put_counters::CounterOnPermanent {
                                    amount: number.clone(),
                                    counter: boseiju_tree::ability_tree::deed::put_counters::CounterKind::NewCounter(
                                        counter.clone(),
                                    ),
                                    #[cfg(feature = "spanned_tree")]
                                    span: number.span().merge(&counter.span),
                                })
                                .collect(),
                                #[cfg(feature = "spanned_tree")]
                                span: permanent.span().merge(put_span),
                            },
                        }),
                        _ => Err("Provided tokens do not match rule definition"),
                    },
                    creation_loc: ParserRuleDeclarationLocation::here(),
                },
            ]
        })
        .collect::<Vec<_>>();

    /* "<number> <counter>" is the amount and kind of counters a permanent is given: "a finality
     * counter", "two +1/+1 counters", "x oil counters".
     *
     * The two rules above spell this phrase out inline, which costs them one generated rule per
     * counter kind each. The corpus wants the same phrase after a move ("return it to the
     * battlefield with a finality counter on it") and after an etb ("~ enters tapped with six stun
     * counters on it"), so it is reduced to a node of its own here and each of those consumers is
     * then a single rule rather than another 504. See `## D-179`.
     *
     * The rules above are left as they are: they work, and rewriting them through this node is a
     * change to code the corpus already depends on. */
    let counter_on_permanent_rules = terminal::Counter::all()
        .map(|counter| {
            rule! {
                [
                    ParserNode::Number { number },
                    /* The id depends on which counter this rule was generated for, and the
                     * pattern below only binds it -- hence the explicit id expression. */
                    ParserNode::LexerToken(Token::Counter(counter)) = ParserNode::LexerToken(Token::Counter(counter)),
                ] => ParserNode::CounterOnPermanent { counters } => {
                    Ok(ParserNode::CounterOnPermanent {
                        counters: boseiju_tree::ability_tree::deed::put_counters::CounterOnPermanent {
                            amount: number.clone(),
                            counter: boseiju_tree::ability_tree::deed::put_counters::CounterKind::NewCounter(
                                counter.clone(),
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: number.span().merge(&counter.span),
                        },
                    })
                }
            }
        })
        .collect::<Vec<_>>();

    [subject_rules, put_counters_rules, counter_on_permanent_rules]
        .into_iter()
        .flatten()
}
