use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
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
                        merged: ParserNode::DeedDealDamagesActive {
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
                            ] => Ok(ParserNode::DeedDealDamagesActive {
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
                        merged: ParserNode::DeedDealDamagesActive {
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
                            ] => Ok(ParserNode::DeedDealDamagesActive {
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
                        merged: ParserNode::DeedDealDamagesActive {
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
                            ] => Ok(ParserNode::DeedDealDamagesActive {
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
                        merged: ParserNode::DeedDealDamagesActive {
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
                            ] => Ok(ParserNode::DeedDealDamagesActive {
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
                        merged: ParserNode::DeedDealDamagesActive {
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
                            ] => Ok(ParserNode::DeedDealDamagesActive {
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
        .chain(passive_source_rules())
        .chain(is_dealt_damages_rules())
        .chain(coordinated_damages_rules())
}

/// Copies a deal-damages deed and appends one more damage instance to it.
///
/// The deed already holds a *list* of `DamagesDealt` and has only ever been built with one
/// element, because no rule appended to it. A deed cannot hold more damage instances than a node
/// can hold children, so an over long coordination is a rule that does not apply rather than a
/// panic, exactly as in `rules/imperative_list.rs`.
fn append_damages_dealt(
    deed: &boseiju_tree::ability_tree::deed::deal_damages::DealDamagesActive,
    to: &boseiju_tree::ability_tree::object::DamageReceiver,
    amount: &boseiju_tree::ability_tree::number::Number,
    kind: &terminal::DamageKind,
) -> Result<boseiju_tree::ability_tree::deed::deal_damages::DealDamagesActive, &'static str> {
    let mut damages = deed.damages.clone();
    damages
        .try_push(boseiju_tree::ability_tree::deed::deal_damages::DamagesDealt {
            to: to.clone(),
            amount: amount.clone(),
            kind: kind.clone(),
            #[cfg(feature = "spanned_tree")]
            span: amount.span().merge(&to.span()),
        })
        .map_err(|_| "Too many damages dealt in a single deal damages deed")?;

    Ok(boseiju_tree::ability_tree::deed::deal_damages::DealDamages {
        source: deed.source.clone(),
        damages,
        #[cfg(feature = "spanned_tree")]
        span: deed.span().merge(&to.span()),
    })
}

/// "<deal damages deed> and <number> <damages> to <active damage receiver>" — a second amount
/// dealt to a second receiver by the same source, as in "~ deals 4 damage to any target and 2
/// damage to you" or "~ deals 2 damage to target creature and 2 damage to that creature's
/// controller".
///
/// One event or several is not what the wording decides -- CR 119.3 settles that from the numbers
/// -- and the tree does not have to: `DealDamages` has carried a *list* of `DamagesDealt` from the
/// start, for exactly this, and every rule above it happens to build a one element list because
/// none of them reads a coordination. So this needs no new node and no change to an existing one;
/// it is the append the list was shaped for.
///
/// The rule is left recursive over the whole deed rather than over a pair of damage instances,
/// which is what lets it reach a third and a fourth coordinand for free and what keeps the source
/// where it already is -- the second clause never repeats it, so there is nothing to agree.
///
/// Only the active voice: a passive source coordinating two amounts ("whenever a creature deals 2
/// damage to you and 1 damage to …") is a wording the corpus does not write, triggers naming one
/// damage instance each.
fn coordinated_damages_rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    terminal::DamageKind::all().map(|damage_kind| {
        rule! {
            [
                ParserNode::DeedDealDamagesActive { deed: prior },
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::Number { number },
                ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind))
                    = ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind)),
                ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                    intermediate::EnglishPreposition::To {
                        #[cfg(feature = "spanned_tree")]
                        span: _to_span,
                    },
                )),
                ParserNode::DamageReceiver { receiver },
            ] => ParserNode::DeedDealDamagesActive { deed } => {
                Ok(ParserNode::DeedDealDamagesActive {
                    deed: append_damages_dealt(prior, receiver, number, damage_kind)?,
                })
            }
        }
    })
}

/// "<passive permanent> is dealt <damages>", the deed seen from the object taking the hit.
///
/// `enrage` and every "whenever this creature is dealt damage" card write it this way, and
/// the corpus writes it about a permanent and only a permanent -- "this creature",
/// "enchanted creature", "equipped creature", "a creature you control", "a dragon you
/// control", `~`. No source is named, which is why this builds `IsDealtDamages` rather
/// than a `DealDamages` with a hole where the source goes.
///
/// "is" is `EnglishVerb::Be` in the third person singular and "dealt" is
/// `ActionKeyword::Deal` in the simple past, exactly the pair `deed/destroy.rs` matches
/// for "<permanent> is destroyed"; the base form of "be" is spelled too, for the plural
/// subject of "whenever creatures you control are dealt damage".
fn is_dealt_damages_rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    terminal::DamageKind::all().flat_map(|damage_kind| {
        [
            boseiju_lexer::Tense::ThirdPersonSingularPresent,
            boseiju_lexer::Tense::BaseForm,
        ]
        .into_iter()
        .flat_map(move |be_tense| {
            [
                /* "<passive permanent> is dealt <damages>", the amount implicit */
                rule! {
                    [
                        ParserNode::PermanentPassive { permanent },
                        ParserNode::LexerToken(boseiju_lexer::Token::EnglishVerb(intermediate::TensedEnglishVerb {
                            tense: _be_tense,
                            token: intermediate::EnglishVerb::Be {
                                #[cfg(feature = "spanned_tree")]
                                span: _be_span,
                            },
                        })) = ParserNode::LexerToken(boseiju_lexer::Token::EnglishVerb(intermediate::TensedEnglishVerb {
                            tense: be_tense,
                            token: intermediate::EnglishVerb::Be {
                                #[cfg(feature = "spanned_tree")]
                                span: Default::default(),
                            },
                        })),
                        ParserNode::LexerToken(boseiju_lexer::Token::ActionKeyword(intermediate::TensedActionKeyword {
                            tense: boseiju_lexer::Tense::SimplePast,
                            token: intermediate::ActionKeyword::Deal {
                                #[cfg(feature = "spanned_tree")]
                                span: _dealt_span,
                            },
                        })),
                        ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind))
                            = ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind)),
                    ] => ParserNode::DeedIsDealtDamagesPassive { deed } => {
                        Ok(ParserNode::DeedIsDealtDamagesPassive {
                            deed: boseiju_tree::ability_tree::deed::deal_damages::IsDealtDamages {
                                object: permanent.clone(),
                                amount: boseiju_tree::ability_tree::number::Number::AnyNumber(
                                    boseiju_tree::ability_tree::number::AnyNumber {
                                        #[cfg(feature = "spanned_tree")]
                                        span: damage_kind.span().empty_at_start(),
                                    },
                                ),
                                kind: damage_kind.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: permanent.span().merge(&damage_kind.span()),
                            },
                        })
                    }
                },
                /* "<passive permanent> is dealt <number> <damages>", as in "is dealt 3 or more damage" */
                rule! {
                    [
                        ParserNode::PermanentPassive { permanent },
                        ParserNode::LexerToken(boseiju_lexer::Token::EnglishVerb(intermediate::TensedEnglishVerb {
                            tense: _be_tense,
                            token: intermediate::EnglishVerb::Be {
                                #[cfg(feature = "spanned_tree")]
                                span: _be_span,
                            },
                        })) = ParserNode::LexerToken(boseiju_lexer::Token::EnglishVerb(intermediate::TensedEnglishVerb {
                            tense: be_tense,
                            token: intermediate::EnglishVerb::Be {
                                #[cfg(feature = "spanned_tree")]
                                span: Default::default(),
                            },
                        })),
                        ParserNode::LexerToken(boseiju_lexer::Token::ActionKeyword(intermediate::TensedActionKeyword {
                            tense: boseiju_lexer::Tense::SimplePast,
                            token: intermediate::ActionKeyword::Deal {
                                #[cfg(feature = "spanned_tree")]
                                span: _dealt_span,
                            },
                        })),
                        ParserNode::Number { number },
                        ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind))
                            = ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind)),
                    ] => ParserNode::DeedIsDealtDamagesPassive { deed } => {
                        Ok(ParserNode::DeedIsDealtDamagesPassive {
                            deed: boseiju_tree::ability_tree::deed::deal_damages::IsDealtDamages {
                                object: permanent.clone(),
                                amount: number.clone(),
                                kind: damage_kind.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: permanent.span().merge(&damage_kind.span()),
                            },
                        })
                    }
                },
            ]
        })
    })
}

/// The same deed with the damage source named passively, as a trigger condition names it.
///
/// "whenever a creature deals combat damage to you", "whenever another creature you
/// control deals combat damage to a player", "whenever a human deals damage to you" --
/// the source is quantified with "a"/"another"/a count, which is the passive quantifier,
/// and nothing in `rules()` above accepts it: every wording there takes a `CardActive`.
/// Before this the only sources a damage trigger could name were the ones that also
/// derive actively (`~`, "this creature", "it"), which is why "whenever ~ deals combat
/// damage to a player" parsed and "whenever a creature deals combat damage to a player"
/// died on the verb.
///
/// Each wording of `rules()` is spelled once here, over the same two agreements, so the
/// passive voice is not a subset of the active one: `deed/passive_deeds.rs` now lifts
/// *this* node into `DeedPassiveForm`, and a wording missing here would be a wording no
/// trigger could use.
fn passive_source_rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    terminal::DamageKind::all().flat_map(|damage_kind| {
        [
            boseiju_lexer::Tense::ThirdPersonSingularPresent,
            boseiju_lexer::Tense::BaseForm,
        ]
        .into_iter()
        .flat_map(move |tense| {
            [
                /* "<passive source> deals <number> <damages> to <active damage receiver>" */
                rule! {
                    [
                        ParserNode::CardPassive { card },
                        ParserNode::LexerToken(boseiju_lexer::Token::ActionKeyword(intermediate::TensedActionKeyword {
                            tense: _tense,
                            token: intermediate::ActionKeyword::Deal {
                                #[cfg(feature = "spanned_tree")]
                                span: _deal_span,
                            },
                        })) = ParserNode::LexerToken(boseiju_lexer::Token::ActionKeyword(intermediate::TensedActionKeyword {
                            tense,
                            token: intermediate::ActionKeyword::Deal {
                                #[cfg(feature = "spanned_tree")]
                                span: Default::default(),
                            },
                        })),
                        ParserNode::Number { number },
                        ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind))
                            = ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind)),
                        ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                            intermediate::EnglishPreposition::To {
                                #[cfg(feature = "spanned_tree")]
                                span: _to_span,
                            },
                        )),
                        ParserNode::DamageReceiver { receiver },
                    ] => ParserNode::DeedDealDamagesPassive { deed } => {
                        Ok(ParserNode::DeedDealDamagesPassive {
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
                        })
                    }
                },
                /* "<passive source> deals <damages> equal to <number> to <active damage receiver>" */
                rule! {
                    [
                        ParserNode::CardPassive { card },
                        ParserNode::LexerToken(boseiju_lexer::Token::ActionKeyword(intermediate::TensedActionKeyword {
                            tense: _tense,
                            token: intermediate::ActionKeyword::Deal {
                                #[cfg(feature = "spanned_tree")]
                                span: _deal_span,
                            },
                        })) = ParserNode::LexerToken(boseiju_lexer::Token::ActionKeyword(intermediate::TensedActionKeyword {
                            tense,
                            token: intermediate::ActionKeyword::Deal {
                                #[cfg(feature = "spanned_tree")]
                                span: Default::default(),
                            },
                        })),
                        ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind))
                            = ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind)),
                        ParserNode::LexerToken(boseiju_lexer::Token::EnglishComparison(
                            intermediate::EnglishComparison::Equal {
                                #[cfg(feature = "spanned_tree")]
                                span: _equal_span,
                            },
                        )),
                        ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                            intermediate::EnglishPreposition::To {
                                #[cfg(feature = "spanned_tree")]
                                span: _first_to_span,
                            },
                        )),
                        ParserNode::Number { number },
                        ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                            intermediate::EnglishPreposition::To {
                                #[cfg(feature = "spanned_tree")]
                                span: _second_to_span,
                            },
                        )),
                        ParserNode::DamageReceiver { receiver },
                    ] => ParserNode::DeedDealDamagesPassive { deed } => {
                        Ok(ParserNode::DeedDealDamagesPassive {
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
                        })
                    }
                },
                /* "<passive source> deals <damages> to <active damage receiver> equal to <number>" */
                rule! {
                    [
                        ParserNode::CardPassive { card },
                        ParserNode::LexerToken(boseiju_lexer::Token::ActionKeyword(intermediate::TensedActionKeyword {
                            tense: _tense,
                            token: intermediate::ActionKeyword::Deal {
                                #[cfg(feature = "spanned_tree")]
                                span: _deal_span,
                            },
                        })) = ParserNode::LexerToken(boseiju_lexer::Token::ActionKeyword(intermediate::TensedActionKeyword {
                            tense,
                            token: intermediate::ActionKeyword::Deal {
                                #[cfg(feature = "spanned_tree")]
                                span: Default::default(),
                            },
                        })),
                        ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind))
                            = ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind)),
                        ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                            intermediate::EnglishPreposition::To {
                                #[cfg(feature = "spanned_tree")]
                                span: _first_to_span,
                            },
                        )),
                        ParserNode::DamageReceiver { receiver },
                        ParserNode::LexerToken(boseiju_lexer::Token::EnglishComparison(
                            intermediate::EnglishComparison::Equal {
                                #[cfg(feature = "spanned_tree")]
                                span: _equal_span,
                            },
                        )),
                        ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                            intermediate::EnglishPreposition::To {
                                #[cfg(feature = "spanned_tree")]
                                span: _second_to_span,
                            },
                        )),
                        ParserNode::Number { number },
                    ] => ParserNode::DeedDealDamagesPassive { deed } => {
                        Ok(ParserNode::DeedDealDamagesPassive {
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
                        })
                    }
                },
                /* "<passive source> deals <damages> to <active damage receiver>", the amount implicit */
                rule! {
                    [
                        ParserNode::CardPassive { card },
                        ParserNode::LexerToken(boseiju_lexer::Token::ActionKeyword(intermediate::TensedActionKeyword {
                            tense: _tense,
                            token: intermediate::ActionKeyword::Deal {
                                #[cfg(feature = "spanned_tree")]
                                span: _deal_span,
                            },
                        })) = ParserNode::LexerToken(boseiju_lexer::Token::ActionKeyword(intermediate::TensedActionKeyword {
                            tense,
                            token: intermediate::ActionKeyword::Deal {
                                #[cfg(feature = "spanned_tree")]
                                span: Default::default(),
                            },
                        })),
                        ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind))
                            = ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind)),
                        ParserNode::LexerToken(boseiju_lexer::Token::EnglishPreposition(
                            intermediate::EnglishPreposition::To {
                                #[cfg(feature = "spanned_tree")]
                                span: _to_span,
                            },
                        )),
                        ParserNode::DamageReceiver { receiver },
                    ] => ParserNode::DeedDealDamagesPassive { deed } => {
                        Ok(ParserNode::DeedDealDamagesPassive {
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
                        })
                    }
                },
                /* "<passive source> deals <damages>", both the amount and the receiver implicit */
                rule! {
                    [
                        ParserNode::CardPassive { card },
                        ParserNode::LexerToken(boseiju_lexer::Token::ActionKeyword(intermediate::TensedActionKeyword {
                            tense: _tense,
                            token: intermediate::ActionKeyword::Deal {
                                #[cfg(feature = "spanned_tree")]
                                span: _deal_span,
                            },
                        })) = ParserNode::LexerToken(boseiju_lexer::Token::ActionKeyword(intermediate::TensedActionKeyword {
                            tense,
                            token: intermediate::ActionKeyword::Deal {
                                #[cfg(feature = "spanned_tree")]
                                span: Default::default(),
                            },
                        })),
                        ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind))
                            = ParserNode::LexerToken(boseiju_lexer::Token::DamageKind(damage_kind)),
                    ] => ParserNode::DeedDealDamagesPassive { deed } => {
                        Ok(ParserNode::DeedDealDamagesPassive {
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
                        })
                    }
                },
            ]
        })
    })
}
