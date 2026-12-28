use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "put <card> onto the battlefield" and "put <card> into your hand" are the same deed with
     * the destination zone deciding the preposition, so the two rules below are written once and
     * generated for both. "to" is left out: it is the preposition "return" takes, and the two
     * rules at the top of `rules()` already carry it.
     *
     * "on" is the third, and it is the one an *end* of a zone takes: "put target artifact on the
     * bottom of its owner's library", "put the rest on top of your library in any order". The
     * end is a `ZoneReference` of its own (`PositionInZone`), so nothing here has to know about
     * it -- the preposition is all that was missing. */
    let put_prepositions = [
        intermediate::EnglishPreposition::Onto {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::EnglishPreposition::Into {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::EnglishPreposition::On {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ];
    let put_rules = put_prepositions
        .into_iter()
        .flat_map(|preposition| {
            [
                /* "put <active card> <preposition> <zone>" is an active move card deed: "put it
                 * onto the battlefield.", "put it into your hand."
                 *
                 * The source zone is left unsaid -- "it" may be in a library, a hand or a
                 * graveyard depending on the sentence before it -- so `from` is `Anywhere`, the
                 * zone reference that already means "the text did not say", located empty at the
                 * verb the way an elided node is. */
                rule! {
                    [
                        ParserNode::LexerToken(Token::ActionKeyword(intermediate::TensedActionKeyword {
                            token: intermediate::ActionKeyword::Put {
                                #[cfg(feature = "spanned_tree")]
                                span: put_span,
                            },
                            tense: boseiju_lexer::Tense::BaseForm,
                        })),
                        ParserNode::CardActive { card },
                        /* The id depends on which preposition this rule was generated for, and
                         * the pattern below only binds it -- hence the explicit id expression. */
                        ParserNode::LexerToken(Token::EnglishPreposition(_preposition))
                            = ParserNode::LexerToken(Token::EnglishPreposition(preposition)),
                        ParserNode::ZoneReference { zone: to_zone },
                    ] => ParserNode::DeedMoveCardActive { deed } => {
                        Ok(ParserNode::DeedMoveCardActive {
                            deed: boseiju_tree::ability_tree::deed::move_card::MoveCard {
                                card: card.clone(),
                                from: boseiju_tree::ability_tree::zone::ZoneReference::Anywhere(
                                    boseiju_tree::ability_tree::zone::Anywhere {
                                        #[cfg(feature = "spanned_tree")]
                                        span: put_span.empty_at_end(),
                                    },
                                ),
                                to: to_zone.clone(),
                                controller: None,
                                state: None,
                                until: None,
                                #[cfg(feature = "spanned_tree")]
                                span: put_span.merge(&to_zone.span()),
                            },
                        })
                    }
                },
                /* "put <active card> from <zone> <preposition> <zone>" names the source zone as
                 * well: "put target creature card from your graveyard onto the battlefield." */
                rule! {
                    [
                        ParserNode::LexerToken(Token::ActionKeyword(intermediate::TensedActionKeyword {
                            token: intermediate::ActionKeyword::Put {
                                #[cfg(feature = "spanned_tree")]
                                span: put_span,
                            },
                            tense: boseiju_lexer::Tense::BaseForm,
                        })),
                        ParserNode::CardActive { card },
                        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::From {
                            #[cfg(feature = "spanned_tree")]
                            span: _from_span,
                        })),
                        ParserNode::ZoneReference { zone: from_zone },
                        ParserNode::LexerToken(Token::EnglishPreposition(_preposition))
                            = ParserNode::LexerToken(Token::EnglishPreposition(preposition)),
                        ParserNode::ZoneReference { zone: to_zone },
                    ] => ParserNode::DeedMoveCardActive { deed } => {
                        Ok(ParserNode::DeedMoveCardActive {
                            deed: boseiju_tree::ability_tree::deed::move_card::MoveCard {
                                card: card.clone(),
                                from: from_zone.clone(),
                                to: to_zone.clone(),
                                controller: None,
                                state: None,
                                until: None,
                                #[cfg(feature = "spanned_tree")]
                                span: put_span.merge(&to_zone.span()),
                            },
                        })
                    }
                },
            ]
        })
        .collect::<Vec<_>>();

    /* "<active move card deed> <status word>" says what status the object has once it has moved:
     * "put it onto the battlefield tapped.", "return it to the battlefield tapped."
     *
     * Written over the finished deed, for the reason the "under <player>'s control" clause below
     * is: the status word follows the whole move however the move was spelled, so one rule per
     * word covers every spelling of it, and `..deed.clone()` keeps the rest. The deed the text
     * wrote without the word has `state: None`, so this rule fills it in.
     *
     * One rule per status word, because the id a rule is keyed on is the id of the *value* in the
     * token; the reduction is shared and reads the word back out of whichever token matched. */
    let move_states = [
        intermediate::CardState::Tapped {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::CardState::Untapped {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ];
    let state_rules = move_states
        .into_iter()
        .map(|card_state| ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::DeedMoveCardActive {
                    deed: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::CardState(card_state)).id(),
            ]),
            merged: ParserNode::DeedMoveCardActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::DeedMoveCardActive { deed },
                    ParserNode::LexerToken(Token::CardState(card_state)),
                ] => Ok(ParserNode::DeedMoveCardActive {
                    deed: boseiju_tree::ability_tree::deed::move_card::MoveCard {
                        state: Some(Box::new(
                            moved_card_state(card_state).ok_or("Provided tokens do not match rule definition")?,
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: deed.span().merge(&card_state.span()),
                        ..deed.clone()
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    [
        /* "return <active permanent> to <zone>" is an active move card deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Return {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::PermanentActive {
                    permanent: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::ZoneReference {
                    zone: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedMoveCardActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Return {
                        #[cfg(feature = "spanned_tree")]
                            span: return_span,
                    })),
                    ParserNode::PermanentActive { permanent },
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To { .. })),
                    ParserNode::ZoneReference { zone: to_zone },
                ] => Ok(ParserNode::DeedMoveCardActive {
                    deed: boseiju_tree::ability_tree::deed::move_card::MoveCard {
                        card: permanent.to_card(),
                        from: boseiju_tree::ability_tree::zone::ZoneReference::TheBattlefield(
                            boseiju_tree::ability_tree::zone::TheBattlefield {
                                #[cfg(feature = "spanned_tree")]
                                span: permanent.span().empty_at_end(),
                            },
                        ),
                        to: to_zone.clone(),
                        controller: None,
                        state: None,
                        until: None,
                        #[cfg(feature = "spanned_tree")]
                        span: to_zone.span().merge(return_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "return <active card> from <zone> to <zone>" is an active move card deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Return {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::CardActive {
                    card: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::From {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::ZoneReference {
                    zone: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::ZoneReference {
                    zone: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedMoveCardActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Return {
                        #[cfg(feature = "spanned_tree")]
                            span: return_span,
                    })),
                    ParserNode::CardActive { card },
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::From { .. })),
                    ParserNode::ZoneReference { zone: from_zone },
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To { .. })),
                    ParserNode::ZoneReference { zone: to_zone },
                ] => Ok(ParserNode::DeedMoveCardActive {
                    deed: boseiju_tree::ability_tree::deed::move_card::MoveCard {
                        card: card.clone(),
                        from: from_zone.clone(),
                        to: to_zone.clone(),
                        controller: None,
                        state: None,
                        until: None,
                        #[cfg(feature = "spanned_tree")]
                        span: to_zone.span().merge(return_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "exile <active permanent>" is an active move card deed to exile */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Exile {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::PermanentActive {
                    permanent: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedMoveCardActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Exile {
                        #[cfg(feature = "spanned_tree")]
                            span: exile_span,
                    })),
                    ParserNode::PermanentActive { permanent },
                ] => Ok(ParserNode::DeedMoveCardActive {
                    deed: boseiju_tree::ability_tree::deed::move_card::MoveCard {
                        card: permanent.to_card(),
                        from: boseiju_tree::ability_tree::zone::ZoneReference::TheBattlefield(
                            boseiju_tree::ability_tree::zone::TheBattlefield {
                                #[cfg(feature = "spanned_tree")]
                                span: exile_span.empty_at_end(),
                            },
                        ),
                        to: boseiju_tree::ability_tree::zone::ZoneReference::Exile(boseiju_tree::ability_tree::zone::Exile {
                            #[cfg(feature = "spanned_tree")]
                            span: *exile_span,
                        }),
                        controller: None,
                        state: None,
                        until: None,
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(exile_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "exile <active card>" is an active move card deed to exile, for a card that is not on
         * the battlefield: "exile that card.", "exile target card from your hand.", "exile that
         * creature card."
         *
         * The sibling rule above is written over a permanent and so can name `from` as the
         * battlefield. A card can be anywhere, and where the text does say -- "target card from
         * your hand" -- it says it as a zone specifier *inside* the card phrase, never as a
         * clause of the deed. So `from` is `Anywhere`, the zone reference that already means
         * "the text did not say" in the "put <active card> <preposition> <zone>" rule above,
         * located empty at the verb the way an elided node is. */
        rule! {
            [
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Exile {
                    #[cfg(feature = "spanned_tree")]
                    span: exile_span,
                })),
                ParserNode::CardActive { card },
            ] => ParserNode::DeedMoveCardActive { deed } => {
                Ok(ParserNode::DeedMoveCardActive {
                    deed: boseiju_tree::ability_tree::deed::move_card::MoveCard {
                        card: card.clone(),
                        from: boseiju_tree::ability_tree::zone::ZoneReference::Anywhere(
                            boseiju_tree::ability_tree::zone::Anywhere {
                                #[cfg(feature = "spanned_tree")]
                                span: exile_span.empty_at_end(),
                            },
                        ),
                        to: boseiju_tree::ability_tree::zone::ZoneReference::Exile(boseiju_tree::ability_tree::zone::Exile {
                            #[cfg(feature = "spanned_tree")]
                            span: *exile_span,
                        }),
                        controller: None,
                        state: None,
                        until: None,
                        #[cfg(feature = "spanned_tree")]
                        span: card.span().merge(exile_span),
                    },
                })
            }
        },
        /* "exile <passive card>" is a passive move card deed to exile: the cost reading of
         * the active rule above, as in "{1}{g}, exile two cards from your graveyard:",
         * "{4}{u/r}, exile this card from your graveyard:" and "evoke—exile a red card from
         * your hand."
         *
         * Same split as "sacrifice <passive permanent>": the wording of a cost and the
         * wording of an imperative are the same, and only the context tells them apart --
         * the passive deed is the one that reduces to an `AtomicCost`, the active one the
         * one that reduces to a player action. So both readings are offered and whichever
         * fits its surroundings is the one that completes.
         *
         * `from` is `Anywhere` for the reason the active card rule gives: where the card
         * comes from is written as a zone specifier inside the card phrase, never as a
         * clause of the deed. */
        rule! {
            [
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Exile {
                    #[cfg(feature = "spanned_tree")]
                    span: exile_span,
                })),
                ParserNode::CardPassive { card },
            ] => ParserNode::DeedMoveCardPassive { deed } => {
                Ok(ParserNode::DeedMoveCardPassive {
                    deed: boseiju_tree::ability_tree::deed::move_card::MoveCard {
                        card: card.clone(),
                        from: boseiju_tree::ability_tree::zone::ZoneReference::Anywhere(
                            boseiju_tree::ability_tree::zone::Anywhere {
                                #[cfg(feature = "spanned_tree")]
                                span: exile_span.empty_at_end(),
                            },
                        ),
                        to: boseiju_tree::ability_tree::zone::ZoneReference::Exile(boseiju_tree::ability_tree::zone::Exile {
                            #[cfg(feature = "spanned_tree")]
                            span: *exile_span,
                        }),
                        controller: None,
                        state: None,
                        until: None,
                        #[cfg(feature = "spanned_tree")]
                        span: card.span().merge(exile_span),
                    },
                })
            }
        },
        /* "exile <passive permanent>" is the same cost over a permanent, which is what a
         * card exiling itself says: "{t}, exile this artifact:", "{2}, {t}, exile ~:".
         *
         * `from` is the battlefield rather than `Anywhere`, as in the active permanent rule
         * above: a permanent only exists on the battlefield [CR 110.1], so the zone is known
         * even though no word carries it. */
        rule! {
            [
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Exile {
                    #[cfg(feature = "spanned_tree")]
                    span: exile_span,
                })),
                ParserNode::PermanentPassive { permanent },
            ] => ParserNode::DeedMoveCardPassive { deed } => {
                Ok(ParserNode::DeedMoveCardPassive {
                    deed: boseiju_tree::ability_tree::deed::move_card::MoveCard {
                        card: permanent.to_card(),
                        from: boseiju_tree::ability_tree::zone::ZoneReference::TheBattlefield(
                            boseiju_tree::ability_tree::zone::TheBattlefield {
                                #[cfg(feature = "spanned_tree")]
                                span: exile_span.empty_at_end(),
                            },
                        ),
                        to: boseiju_tree::ability_tree::zone::ZoneReference::Exile(boseiju_tree::ability_tree::zone::Exile {
                            #[cfg(feature = "spanned_tree")]
                            span: *exile_span,
                        }),
                        controller: None,
                        state: None,
                        until: None,
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(exile_span),
                    },
                })
            }
        },
        /* "exile <zone>" names the zone where the deed's own grammar expects an object:
         * "exile target player's graveyard." (Ravenous Trap, Tormod's Crypt, Angel of
         * Finality), "exile that player's graveyard." (Go Blank), "exile each opponent's
         * graveyard." (Phyrexian Scriptures).
         *
         * A zone is not a game object and cannot be moved [CR 400.1], so what the sentence
         * means is every card in it: the deed is a move of all the cards the zone holds, out
         * of that zone and into exile. The two sibling rules above already read "exile all
         * cards in target player's graveyard." into exactly this shape, so the reduction
         * rebuilds that shape rather than inventing a second one -- the count is `All` and
         * the zone becomes a zone specifier on an unqualified card, both spanning nothing at
         * the start of the zone phrase, because no word in the text carries either.
         *
         * `from` is the zone itself, not `Anywhere`: unlike the card rule above, this
         * wording does say where the cards come from. */
        rule! {
            [
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Exile {
                    #[cfg(feature = "spanned_tree")]
                    span: exile_span,
                })),
                ParserNode::ZoneReference { zone },
            ] => ParserNode::DeedMoveCardActive { deed } => {
                use boseiju_tree::ability_tree::object;
                use boseiju_tree::ability_tree::object::specified_object::CardSpecifier;
                use boseiju_tree::ability_tree::object::specified_object::SpecifiedCard;
                use boseiju_tree::ability_tree::object::specified_object::Specifiers;
                use boseiju_tree::ability_tree::object::specified_object::ZoneSpecifier;

                let held_cards = SpecifiedCard {
                    kind: object::kind::CardKind::Card {
                        #[cfg(feature = "spanned_tree")]
                        span: zone.span().empty_at_start(),
                    },
                    specifiers: Some(Specifiers::Single(CardSpecifier::Zone(ZoneSpecifier {
                        zone: zone.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: zone.span(),
                    }))),
                    #[cfg(feature = "spanned_tree")]
                    span: zone.span(),
                };
                Ok(ParserNode::DeedMoveCardActive {
                    deed: boseiju_tree::ability_tree::deed::move_card::MoveCard {
                        card: object::Card::Reference(object::reference::CardReference {
                            quantifier: boseiju_tree::ability_tree::quantifier::ActiveQuantifier::All(
                                boseiju_tree::ability_tree::quantifier::All {
                                    #[cfg(feature = "spanned_tree")]
                                    span: zone.span().empty_at_start(),
                                },
                            ),
                            card: held_cards,
                            #[cfg(feature = "spanned_tree")]
                            span: zone.span(),
                        }),
                        from: zone.clone(),
                        to: boseiju_tree::ability_tree::zone::ZoneReference::Exile(boseiju_tree::ability_tree::zone::Exile {
                            #[cfg(feature = "spanned_tree")]
                            span: *exile_span,
                        }),
                        controller: None,
                        state: None,
                        until: None,
                        #[cfg(feature = "spanned_tree")]
                        span: zone.span().merge(exile_span),
                    },
                })
            }
        },
        /* "<active move card deed> under <player>'s control" says who controls the object once
         * it has moved: "return it to the battlefield under its owner's control.", "return that
         * card to the battlefield under that player's control."
         *
         * Written over the finished deed rather than inside each of the rules above, so that
         * every way of spelling the move -- "return <permanent> to <zone>", "return <card> from
         * <zone> to <zone>" and whatever is added later -- takes the clause for free. The deed
         * the text wrote without one has `controller: None`, so this rule fills it in; the
         * corpus never writes two, and the later clause is the one that would win. */
        rule! {
            [
                ParserNode::DeedMoveCardActive { deed },
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Under {
                    #[cfg(feature = "spanned_tree")]
                    span: _under_span,
                })),
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS {
                    #[cfg(feature = "spanned_tree")]
                    span: _apostrophe_span,
                })),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Control {
                        #[cfg(feature = "spanned_tree")]
                        span: control_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
            ] => ParserNode::DeedMoveCardActive { deed } => {
                Ok(ParserNode::DeedMoveCardActive {
                    deed: boseiju_tree::ability_tree::deed::move_card::MoveCard {
                        controller: Some(player.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: deed.span().merge(control_span),
                        ..deed.clone()
                    },
                })
            }
        },
        /* The same clause with the possessive pronoun, which has no apostrophe to match:
         * "return it to the battlefield under your control." */
        rule! {
            [
                ParserNode::DeedMoveCardActive { deed },
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Under {
                    #[cfg(feature = "spanned_tree")]
                    span: _under_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                    #[cfg(feature = "spanned_tree")]
                    span: your_span,
                })),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Control {
                        #[cfg(feature = "spanned_tree")]
                        span: control_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
            ] => ParserNode::DeedMoveCardActive { deed } => {
                Ok(ParserNode::DeedMoveCardActive {
                    deed: boseiju_tree::ability_tree::deed::move_card::MoveCard {
                        controller: Some(boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: *your_span,
                            },
                        )),
                        #[cfg(feature = "spanned_tree")]
                        span: deed.span().merge(control_span),
                        ..deed.clone()
                    },
                })
            }
        },
        /* "<active move card deed> until <passive event>" says how long the object stays where
         * the deed put it: "exile target creature an opponent controls until this creature
         * leaves the battlefield." (Banisher Priest), "exile all creatures with power 5 or
         * greater until this artifact leaves the battlefield." (Aligned Hedron Network),
         * "exile that creature until ~ leaves the battlefield." (Hixus, Prison Warden).
         *
         * Written over the finished deed, like the two "under <player>'s control" rules above,
         * so that every spelling of the move and every quantifier on its object takes the clause
         * for free. The event is the generic passive-deed node rather than a
         * leave-the-battlefield in particular: an until-clause names an event, and that is the
         * node every event in the grammar goes through (D-172). */
        rule! {
            [
                ParserNode::DeedMoveCardActive { deed },
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Until {
                    #[cfg(feature = "spanned_tree")]
                    span: _until_span,
                })),
                ParserNode::DeedPassiveForm { deed: event },
            ] => ParserNode::DeedMoveCardActive { deed } => {
                Ok(ParserNode::DeedMoveCardActive {
                    deed: boseiju_tree::ability_tree::deed::move_card::MoveCard {
                        until: Some(Box::new(event.clone())),
                        #[cfg(feature = "spanned_tree")]
                        span: deed.span().merge(&event.span()),
                        ..deed.clone()
                    },
                })
            }
        },
    ]
    .into_iter()
    .chain(put_rules)
    .chain(state_rules)
}

/// The status a moved object can be written as having, paired with the permanent state node it
/// builds. Only the two a permanent's status can be [CR 110.5] -- the other 45 `CardState`
/// variants are not statuses and are never written after a move.
fn moved_card_state(card_state: &intermediate::CardState) -> Option<boseiju_tree::ability_tree::state::PermanentState> {
    use boseiju_tree::ability_tree::state;
    match card_state {
        intermediate::CardState::Tapped {
            #[cfg(feature = "spanned_tree")]
            span,
            ..
        } => Some(state::PermanentState::Tapped(state::PermanentTappedState {
            #[cfg(feature = "spanned_tree")]
            span: *span,
        })),
        intermediate::CardState::Untapped {
            #[cfg(feature = "spanned_tree")]
            span,
            ..
        } => Some(state::PermanentState::Untapped(state::PermanentUntappedState {
            #[cfg(feature = "spanned_tree")]
            span: *span,
        })),
        _ => None,
    }
}
