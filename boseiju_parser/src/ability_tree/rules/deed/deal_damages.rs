use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::intermediate;
use boseiju_lexer::terminal;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    terminal::DamageKind::all()
        .flat_map(|damage_kind| {
            /* Every wording below exists in two agreements: the finite "<source> deals ..." and the
             * bare infinitive "<source> deal ...", which is the inner clause of the causative
             * "have <source> deal ..." ("you may have this creature deal 3 damage to any target").
             * Both spell the same deed, so the rules differ only by the tense of the verb. */
            [
                boseiju_lexer::Tense::ThirdPersonSingularPresent,
                boseiju_lexer::Tense::BaseForm,
            ]
            .into_iter()
            .flat_map(move |tense| {
                [
                    /* "<source> deals <number> damages to <active damage receiver>" is a deals damage deed */
                    ParserRule {
                        expanded: RuleLhs::new(&[
                            ParserNode::CardActive {
                                card: Default::default(),
                            }
                            .id(),
                            ParserNode::LexerToken(boseiju_lexer::Token::ActionKeyword(intermediate::TensedActionKeyword {
                                tense,
                                token: intermediate::ActionKeyword::Deal {
                                    #[cfg(feature = "spanned_tree")]
                                    span: Default::default(),
                                },
                            }))
                            .id(),
                            ParserNode::Number {
                                number: Default::default(),
                            }
                            .id(),
                            ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind)).id(),
                            ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                                intermediate::EnglishPreposition::To {
                                    #[cfg(feature = "spanned_tree")]
                                    span: Default::default(),
                                },
                            ))
                            .id(),
                            ParserNode::DamageReceiver {
                                receiver: Default::default(),
                            }
                            .id(),
                        ]),
                        merged: ParserNode::DeedDealDamages {
                            deed: Default::default(),
                        }
                        .id(),
                        reduction: |nodes: &[ParserNode]| match &nodes {
                            &[
                                ParserNode::CardActive { card },
                                ParserNode::LexerToken(boseiju_lexer::Token::ActionKeyword(intermediate::TensedActionKeyword {
                                    /* either agreement, whichever one `expanded` let through */
                                    tense: _,
                                    token: intermediate::ActionKeyword::Deal { .. },
                                })),
                                ParserNode::Number { number },
                                ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind)),
                                ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                                    intermediate::EnglishPreposition::To { .. },
                                )),
                                ParserNode::DamageReceiver { receiver },
                            ] => Ok(ParserNode::DeedDealDamages {
                                deed: boseiju_tree::ability_tree::deed::deal_damages::DealDamages {
                                    source: card.clone(),
                                    damages: std::iter::once(boseiju_tree::ability_tree::deed::deal_damages::DamagesDealt {
                                        to: receiver.clone(),
                                        amount: number.clone(),
                                        kind: damage_kind.clone(),
                                        #[cfg(feature = "spanned_tree")]
                                        span: number.span().merge(&receiver.span()),
                                    })
                                    .collect(),
                                    #[cfg(feature = "spanned_tree")]
                                    span: card.span().merge(&receiver.span()),
                                },
                            }),
                            _ => Err("Provided tokens do not match rule definition"),
                        },
                        creation_loc: ParserRuleDeclarationLocation::here(),
                    },
                    /* "<source> deals <damages> equal to <number> to <active damage receiver>" is a deals
                     * damage deed whose amount is written after the noun.
                     *
                     * An amount that is an expression rather than a figure always trails the noun it
                     * counts ("deals damage equal to the number of artifacts you control to target
                     * player"), so the deed needs the mirrored word order, and the "equal to" words
                     * are consumed here. The second "to" is the receiver's own preposition. */
                    ParserRule {
                        expanded: RuleLhs::new(&[
                            ParserNode::CardActive {
                                card: Default::default(),
                            }
                            .id(),
                            ParserNode::LexerToken(boseiju_lexer::Token::ActionKeyword(intermediate::TensedActionKeyword {
                                tense,
                                token: intermediate::ActionKeyword::Deal {
                                    #[cfg(feature = "spanned_tree")]
                                    span: Default::default(),
                                },
                            }))
                            .id(),
                            ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind)).id(),
                            ParserNode::LexerToken(boseiju_lexer::Token::EnglishComparison(
                                intermediate::EnglishComparison::Equal {
                                    #[cfg(feature = "spanned_tree")]
                                    span: Default::default(),
                                },
                            ))
                            .id(),
                            ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                                intermediate::EnglishPreposition::To {
                                    #[cfg(feature = "spanned_tree")]
                                    span: Default::default(),
                                },
                            ))
                            .id(),
                            ParserNode::Number {
                                number: Default::default(),
                            }
                            .id(),
                            ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                                intermediate::EnglishPreposition::To {
                                    #[cfg(feature = "spanned_tree")]
                                    span: Default::default(),
                                },
                            ))
                            .id(),
                            ParserNode::DamageReceiver {
                                receiver: Default::default(),
                            }
                            .id(),
                        ]),
                        merged: ParserNode::DeedDealDamages {
                            deed: Default::default(),
                        }
                        .id(),
                        reduction: |nodes: &[ParserNode]| match &nodes {
                            &[
                                ParserNode::CardActive { card },
                                ParserNode::LexerToken(boseiju_lexer::Token::ActionKeyword(intermediate::TensedActionKeyword {
                                    /* either agreement, whichever one `expanded` let through */
                                    tense: _,
                                    token: intermediate::ActionKeyword::Deal { .. },
                                })),
                                ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind)),
                                ParserNode::LexerToken(boseiju_lexer::Token::EnglishComparison(
                                    intermediate::EnglishComparison::Equal { .. },
                                )),
                                ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                                    intermediate::EnglishPreposition::To { .. },
                                )),
                                ParserNode::Number { number },
                                ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                                    intermediate::EnglishPreposition::To { .. },
                                )),
                                ParserNode::DamageReceiver { receiver },
                            ] => Ok(ParserNode::DeedDealDamages {
                                deed: boseiju_tree::ability_tree::deed::deal_damages::DealDamages {
                                    source: card.clone(),
                                    damages: std::iter::once(boseiju_tree::ability_tree::deed::deal_damages::DamagesDealt {
                                        to: receiver.clone(),
                                        amount: number.clone(),
                                        kind: damage_kind.clone(),
                                        #[cfg(feature = "spanned_tree")]
                                        span: number.span().merge(&receiver.span()),
                                    })
                                    .collect(),
                                    #[cfg(feature = "spanned_tree")]
                                    span: card.span().merge(&receiver.span()),
                                },
                            }),
                            _ => Err("Provided tokens do not match rule definition"),
                        },
                        creation_loc: ParserRuleDeclarationLocation::here(),
                    },
                    /* "<source> deals <damages> to <active damage receiver> equal to <number>" is the same
                     * deed with the trailing amount pushed past the receiver.
                     *
                     * MTG writes both orders ("deals damage to target player equal to the number of
                     * artifacts you control" as well as "deals damage equal to … to target player"),
                     * so both are spelled, and they can never derive the same span. */
                    ParserRule {
                        expanded: RuleLhs::new(&[
                            ParserNode::CardActive {
                                card: Default::default(),
                            }
                            .id(),
                            ParserNode::LexerToken(boseiju_lexer::Token::ActionKeyword(intermediate::TensedActionKeyword {
                                tense,
                                token: intermediate::ActionKeyword::Deal {
                                    #[cfg(feature = "spanned_tree")]
                                    span: Default::default(),
                                },
                            }))
                            .id(),
                            ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind)).id(),
                            ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                                intermediate::EnglishPreposition::To {
                                    #[cfg(feature = "spanned_tree")]
                                    span: Default::default(),
                                },
                            ))
                            .id(),
                            ParserNode::DamageReceiver {
                                receiver: Default::default(),
                            }
                            .id(),
                            ParserNode::LexerToken(boseiju_lexer::Token::EnglishComparison(
                                intermediate::EnglishComparison::Equal {
                                    #[cfg(feature = "spanned_tree")]
                                    span: Default::default(),
                                },
                            ))
                            .id(),
                            ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                                intermediate::EnglishPreposition::To {
                                    #[cfg(feature = "spanned_tree")]
                                    span: Default::default(),
                                },
                            ))
                            .id(),
                            ParserNode::Number {
                                number: Default::default(),
                            }
                            .id(),
                        ]),
                        merged: ParserNode::DeedDealDamages {
                            deed: Default::default(),
                        }
                        .id(),
                        reduction: |nodes: &[ParserNode]| match &nodes {
                            &[
                                ParserNode::CardActive { card },
                                ParserNode::LexerToken(boseiju_lexer::Token::ActionKeyword(intermediate::TensedActionKeyword {
                                    /* either agreement, whichever one `expanded` let through */
                                    tense: _,
                                    token: intermediate::ActionKeyword::Deal { .. },
                                })),
                                ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind)),
                                ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                                    intermediate::EnglishPreposition::To { .. },
                                )),
                                ParserNode::DamageReceiver { receiver },
                                ParserNode::LexerToken(boseiju_lexer::Token::EnglishComparison(
                                    intermediate::EnglishComparison::Equal { .. },
                                )),
                                ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                                    intermediate::EnglishPreposition::To { .. },
                                )),
                                ParserNode::Number { number },
                            ] => Ok(ParserNode::DeedDealDamages {
                                deed: boseiju_tree::ability_tree::deed::deal_damages::DealDamages {
                                    source: card.clone(),
                                    damages: std::iter::once(boseiju_tree::ability_tree::deed::deal_damages::DamagesDealt {
                                        to: receiver.clone(),
                                        amount: number.clone(),
                                        kind: damage_kind.clone(),
                                        #[cfg(feature = "spanned_tree")]
                                        span: receiver.span().merge(&number.span()),
                                    })
                                    .collect(),
                                    #[cfg(feature = "spanned_tree")]
                                    span: card.span().merge(&number.span()),
                                },
                            }),
                            _ => Err("Provided tokens do not match rule definition"),
                        },
                        creation_loc: ParserRuleDeclarationLocation::here(),
                    },
                    /* "<source> deals <damages> to <active damage receiver>" is a deals damage deed with an implicit amount */
                    ParserRule {
                        expanded: RuleLhs::new(&[
                            ParserNode::CardActive {
                                card: Default::default(),
                            }
                            .id(),
                            ParserNode::LexerToken(boseiju_lexer::Token::ActionKeyword(intermediate::TensedActionKeyword {
                                tense,
                                token: intermediate::ActionKeyword::Deal {
                                    #[cfg(feature = "spanned_tree")]
                                    span: Default::default(),
                                },
                            }))
                            .id(),
                            ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind)).id(),
                            ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                                intermediate::EnglishPreposition::To {
                                    #[cfg(feature = "spanned_tree")]
                                    span: Default::default(),
                                },
                            ))
                            .id(),
                            ParserNode::DamageReceiver {
                                receiver: Default::default(),
                            }
                            .id(),
                        ]),
                        merged: ParserNode::DeedDealDamages {
                            deed: Default::default(),
                        }
                        .id(),
                        reduction: |nodes: &[ParserNode]| match &nodes {
                            &[
                                ParserNode::CardActive { card },
                                ParserNode::LexerToken(boseiju_lexer::Token::ActionKeyword(intermediate::TensedActionKeyword {
                                    /* either agreement, whichever one `expanded` let through */
                                    tense: _,
                                    token: intermediate::ActionKeyword::Deal { .. },
                                })),
                                ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind)),
                                ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                                    intermediate::EnglishPreposition::To { .. },
                                )),
                                ParserNode::DamageReceiver { receiver },
                            ] => Ok(ParserNode::DeedDealDamages {
                                deed: boseiju_tree::ability_tree::deed::deal_damages::DealDamages {
                                    source: card.clone(),
                                    damages: std::iter::once(boseiju_tree::ability_tree::deed::deal_damages::DamagesDealt {
                                        to: receiver.clone(),
                                        amount: boseiju_tree::ability_tree::number::Number::AnyNumber(
                                            boseiju_tree::ability_tree::number::AnyNumber {
                                                #[cfg(feature = "spanned_tree")]
                                                span: damage_kind.span().empty_at_start(),
                                            },
                                        ),
                                        kind: damage_kind.clone(),
                                        #[cfg(feature = "spanned_tree")]
                                        span: damage_kind.span().merge(&receiver.span()),
                                    })
                                    .collect(),
                                    #[cfg(feature = "spanned_tree")]
                                    span: card.span().merge(&receiver.span()),
                                },
                            }),
                            _ => Err("Provided tokens do not match rule definition"),
                        },
                        creation_loc: ParserRuleDeclarationLocation::here(),
                    },
                    /* "<source> deals damages" is a passive only deals damage deed */
                    ParserRule {
                        expanded: RuleLhs::new(&[
                            ParserNode::CardActive {
                                card: Default::default(),
                            }
                            .id(),
                            ParserNode::LexerToken(boseiju_lexer::Token::ActionKeyword(intermediate::TensedActionKeyword {
                                tense,
                                token: intermediate::ActionKeyword::Deal {
                                    #[cfg(feature = "spanned_tree")]
                                    span: Default::default(),
                                },
                            }))
                            .id(),
                            ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind)).id(),
                        ]),
                        merged: ParserNode::DeedDealDamages {
                            deed: Default::default(),
                        }
                        .id(),
                        reduction: |nodes: &[ParserNode]| match &nodes {
                            &[
                                ParserNode::CardActive { card },
                                ParserNode::LexerToken(boseiju_lexer::Token::ActionKeyword(intermediate::TensedActionKeyword {
                                    /* either agreement, whichever one `expanded` let through */
                                    tense: _,
                                    token: intermediate::ActionKeyword::Deal { .. },
                                })),
                                ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind)),
                            ] => Ok(ParserNode::DeedDealDamages {
                                deed: boseiju_tree::ability_tree::deed::deal_damages::DealDamages {
                                    source: card.clone(),
                                    damages: std::iter::once(boseiju_tree::ability_tree::deed::deal_damages::DamagesDealt {
                                        to: boseiju_tree::ability_tree::object::DamageReceiver::AnyTarget(
                                            boseiju_tree::ability_tree::object::AnyTarget {
                                                #[cfg(feature = "spanned_tree")]
                                                span: damage_kind.span().empty_at_end(),
                                            },
                                        ),
                                        amount: boseiju_tree::ability_tree::number::Number::AnyNumber(
                                            boseiju_tree::ability_tree::number::AnyNumber {
                                                #[cfg(feature = "spanned_tree")]
                                                span: damage_kind.span().empty_at_start(),
                                            },
                                        ),
                                        kind: damage_kind.clone(),
                                        #[cfg(feature = "spanned_tree")]
                                        span: damage_kind.span(),
                                    })
                                    .collect(),
                                    #[cfg(feature = "spanned_tree")]
                                    span: card.span().merge(&damage_kind.span()),
                                },
                            }),
                            _ => Err("Provided tokens do not match rule definition"),
                        },
                        creation_loc: ParserRuleDeclarationLocation::here(),
                    },
                ]
            })
        })
        .into_iter()
}
