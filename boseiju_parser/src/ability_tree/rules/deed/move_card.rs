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
                        counters: Default::default(),
                        order: None,
                        player: None,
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
                        counters: Default::default(),
                        order: None,
                        player: None,
                                #[cfg(feature = "spanned_tree")]
                                span: put_span.merge(&to_zone.span()),
                            },
                        })
                    }
                },
                /* "put <active card> back <preposition> <zone>" is the same move with the
                 * destination said twice: "put one of those cards back on top of your library.",
                 * "put the rest back on top of that player's library." "back" adds nothing the
                 * zone does not already say -- it is the adverb that makes the move a return --
                 * so nothing new is stored and only the span grows. */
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
                        ParserNode::LexerToken(Token::AdverbialPositional(intermediate::AdverbialPositional::Back {
                            #[cfg(feature = "spanned_tree")]
                            span: _back_span,
                        })),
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
                                counters: Default::default(),
                                order: None,
                                player: None,
                                #[cfg(feature = "spanned_tree")]
                                span: put_span.merge(&to_zone.span()),
                            },
                        })
                    }
                },
                /* "<active card> <preposition> <zone>", with no verb at all, is the second half of
                 * a move whose verb is written once for both halves: "put one of them into your
                 * hand and the rest into your graveyard.", "put all goblin cards revealed this way
                 * into your hand and the rest on the bottom of your library in any order."
                 *
                 * English gapping leaves the second conjunct with its own object and its own
                 * destination and nothing else, and `MoveCard` records no verb -- the deed is the
                 * move, not the word that asked for it -- so the conjunct is a complete move of
                 * its own and needs nothing from the half before it. That is what makes this one
                 * rule enough: the conjunction itself is the imperative list's "and", the "in any
                 * order" tail below applies to this deed the way it applies to any other, and so
                 * do the status, the counters and the "under <player>'s control" clauses.
                 *
                 * The source zone is unsaid here for the reason it is unsaid in the "put <card>
                 * <preposition> <zone>" rule above, and is `Anywhere` located empty at the start
                 * of the card the way an elided node is. */
                rule! {
                    [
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
                                        span: card.span().empty_at_start(),
                                    },
                                ),
                                to: to_zone.clone(),
                                controller: None,
                                state: None,
                                until: None,
                                counters: Default::default(),
                                order: None,
                                player: None,
                                #[cfg(feature = "spanned_tree")]
                                span: card.span().merge(&to_zone.span()),
                            },
                        })
                    }
                },
            ]
        })
        .collect::<Vec<_>>();

    /* "<active move card deed> in <order>" says how several cards a single move takes are
     * arranged in the ordered zone they land in: "put the rest on the bottom of your library in
     * any order.", "look at the top three cards of your library, then put them back in any
     * order." (Ponder).
     *
     * Written over the finished deed, the way the status and the until clauses below are: the
     * phrase follows the whole move however the move was spelled, so one rule per order covers
     * every spelling of it and `..deed.clone()` keeps the rest. The deed the text wrote without
     * the phrase has `order: None`, so this rule fills it in.
     *
     * Two rules, one per order, because the id a rule is keyed on is the id of the *value* in the
     * token: "in a random order" is the other thing a move says here. */
    let orders = [
        boseiju_lexer::terminal::Order::Chosen {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        boseiju_lexer::terminal::Order::Random {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ];
    let order_rules = orders
        .into_iter()
        .map(|order| {
            rule! {
                [
                    ParserNode::DeedMoveCardActive { deed },
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::In {
                        #[cfg(feature = "spanned_tree")]
                        span: _in_span,
                    })),
                    /* The id depends on which order this rule was generated for, and the pattern
                     * below only binds it -- hence the explicit id expression. */
                    ParserNode::LexerToken(Token::Order(_order))
                        = ParserNode::LexerToken(Token::Order(order)),
                ] => ParserNode::DeedMoveCardActive { deed } => {
                    Ok(ParserNode::DeedMoveCardActive {
                        deed: boseiju_tree::ability_tree::deed::move_card::MoveCard {
                            order: Some(*_order),
                            #[cfg(feature = "spanned_tree")]
                            span: deed.span().merge(&_order.span()),
                            ..deed.clone()
                        },
                    })
                }
            }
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

    /* "<active move card deed> with <counters> on <pronoun>" says what counters the object has
     * once it has moved: "return target creature card from your graveyard to the battlefield with
     * a finality counter on it.", "exile ~ with three time counters on it.", "return this card
     * from your graveyard to the battlefield tapped with two +1/+1 counters on it." -- the last
     * one by chaining onto the "tapped" rule above, whose output is a move card deed again.
     *
     * Written over the finished deed for the reason the status and the "under <player>'s control"
     * rules are: the clause follows the whole move however the move was spelled. The counters
     * themselves are the `CounterOnPermanent` node `deed/put_counters.rs` builds, which is what
     * keeps this to two rules instead of one per counter kind (D-179).
     *
     * Two rules, one per pronoun, because the id a rule is keyed on is the id of the *value* in
     * the token: the plural "on them" is written when the move took several objects at once
     * ("return those cards to the battlefield with a +1/+1 counter on them"). */
    let counter_pronouns = [
        intermediate::EnglishPronoun::It {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::EnglishPronoun::Them {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ];
    let counter_rules = counter_pronouns
        .into_iter()
        .map(|pronoun| {
            rule! {
                [
                    ParserNode::DeedMoveCardActive { deed },
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::With {
                        #[cfg(feature = "spanned_tree")]
                        span: _with_span,
                    })),
                    ParserNode::CounterOnPermanent { counters },
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::On {
                        #[cfg(feature = "spanned_tree")]
                        span: _on_span,
                    })),
                    /* The id depends on which pronoun this rule was generated for, and the
                     * pattern below only binds it -- hence the explicit id expression. */
                    ParserNode::LexerToken(Token::EnglishPronoun(_pronoun))
                        = ParserNode::LexerToken(Token::EnglishPronoun(pronoun)),
                ] => ParserNode::DeedMoveCardActive { deed } => {
                    let mut moved_counters = deed.counters.clone();
                    moved_counters
                        .try_push(counters.clone())
                        .map_err(|_| "A move card deed cannot name that many kinds of counter")?;
                    Ok(ParserNode::DeedMoveCardActive {
                        deed: boseiju_tree::ability_tree::deed::move_card::MoveCard {
                            counters: moved_counters,
                            #[cfg(feature = "spanned_tree")]
                            span: deed.span().merge(&_pronoun.span()),
                            ..deed.clone()
                        },
                    })
                }
            }
        })
        .collect::<Vec<_>>();

    /* "<passive permanent> is put into <zone>" and "<passive card> is put into <zone>" are the
     * passive voice of the "put <active card> into <zone>" rule above, and they are the form
     * every zone-change trigger is written in: "whenever a creature is put into a graveyard from
     * the battlefield, ...", "when this card is put into your graveyard from your library, ...".
     * An event is a passive-form deed, so the trigger needs the move written with the object that
     * changed zone as the subject of the clause rather than as the object of the verb.
     *
     * "put" is its own past participle, so the lexer hands it over in the base form here too and
     * the passive voice is carried entirely by the "is"/"are" in front of it. A tense is part of
     * a token's id, so the singular and the plural are two generated rules rather than one rule
     * matching both.
     *
     * Only "into" is generated. "are put on <object>" outnumbers it in the corpus and is not this
     * deed at all -- it is the counters being put on a permanent, which `deed/put_counters.rs`
     * reads -- and a move written with "on" names an end of an ordered zone ("on the bottom of
     * its owner's library"), which the active rules above already carry.
     *
     * Where the object came from is left to the "from <zone>" rule below, which fills it in when
     * the clause names it. What stands here is what the active rules put when nothing names it:
     * `Anywhere` for a card, which may have been in any zone, and the battlefield for a
     * permanent, which can only have been there [CR 110.1]. */
    let put_into_be_verbs = [
        boseiju_lexer::Tense::ThirdPersonSingularPresent,
        boseiju_lexer::Tense::BaseForm,
    ]
    .map(|tense| intermediate::TensedEnglishVerb {
        token: intermediate::EnglishVerb::Be {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        tense,
    });
    let put_into_rules = put_into_be_verbs
        .into_iter()
        .flat_map(|be| {
            [
                /* "<passive permanent> is put into <zone>" */
                rule! {
                    [
                        ParserNode::PermanentPassive { permanent },
                        /* The id depends on the tense this rule was generated for, and the
                         * pattern below only binds it -- hence the explicit id expression. */
                        ParserNode::LexerToken(Token::EnglishVerb(_be))
                            = ParserNode::LexerToken(Token::EnglishVerb(be)),
                        ParserNode::LexerToken(Token::ActionKeyword(intermediate::TensedActionKeyword {
                            token: intermediate::ActionKeyword::Put {
                                #[cfg(feature = "spanned_tree")]
                                span: put_span,
                            },
                            tense: boseiju_lexer::Tense::BaseForm,
                        })),
                        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Into {
                            #[cfg(feature = "spanned_tree")]
                            span: _,
                        })),
                        ParserNode::ZoneReference { zone: to_zone },
                    ] => ParserNode::DeedMoveCardPassive { deed } => {
                        Ok(ParserNode::DeedMoveCardPassive {
                            deed: boseiju_tree::ability_tree::deed::move_card::MoveCard {
                                card: permanent.to_card(),
                                from: boseiju_tree::ability_tree::zone::ZoneReference::TheBattlefield(
                                    boseiju_tree::ability_tree::zone::TheBattlefield {
                                        #[cfg(feature = "spanned_tree")]
                                        span: put_span.empty_at_start(),
                                    },
                                ),
                                to: to_zone.clone(),
                                controller: None,
                                state: None,
                                until: None,
                        counters: Default::default(),
                        order: None,
                        player: None,
                                #[cfg(feature = "spanned_tree")]
                                span: permanent.span().merge(&to_zone.span()),
                            },
                        })
                    }
                },
                /* "<passive card> is put into <zone>" */
                rule! {
                    [
                        ParserNode::CardPassive { card },
                        ParserNode::LexerToken(Token::EnglishVerb(_be))
                            = ParserNode::LexerToken(Token::EnglishVerb(be)),
                        ParserNode::LexerToken(Token::ActionKeyword(intermediate::TensedActionKeyword {
                            token: intermediate::ActionKeyword::Put {
                                #[cfg(feature = "spanned_tree")]
                                span: put_span,
                            },
                            tense: boseiju_lexer::Tense::BaseForm,
                        })),
                        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Into {
                            #[cfg(feature = "spanned_tree")]
                            span: _,
                        })),
                        ParserNode::ZoneReference { zone: to_zone },
                    ] => ParserNode::DeedMoveCardPassive { deed } => {
                        Ok(ParserNode::DeedMoveCardPassive {
                            deed: boseiju_tree::ability_tree::deed::move_card::MoveCard {
                                card: card.clone(),
                                from: boseiju_tree::ability_tree::zone::ZoneReference::Anywhere(
                                    boseiju_tree::ability_tree::zone::Anywhere {
                                        #[cfg(feature = "spanned_tree")]
                                        span: put_span.empty_at_start(),
                                    },
                                ),
                                to: to_zone.clone(),
                                controller: None,
                                state: None,
                                until: None,
                        counters: Default::default(),
                        order: None,
                        player: None,
                                #[cfg(feature = "spanned_tree")]
                                span: card.span().merge(&to_zone.span()),
                            },
                        })
                    }
                },
            ]
        })
        .collect::<Vec<_>>();

    [
        /* "<passive move card deed> from <zone>" names the zone the object was moved out of:
         * "is put into a graveyard from the battlefield", "is put into your graveyard from your
         * library", "is put into a graveyard from anywhere".
         *
         * Written over the finished deed, the way the "under <player>'s control" and the status
         * word clauses below are: the source clause follows the whole move however the move was
         * spelled, and `..deed.clone()` keeps the rest. The deed the text wrote without the
         * clause carries the unsaid source its own rule chose, so this rule replaces it with the
         * one the text names. */
        rule! {
            [
                ParserNode::DeedMoveCardPassive { deed },
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::From {
                    #[cfg(feature = "spanned_tree")]
                    span: _,
                })),
                ParserNode::ZoneReference { zone: from_zone },
            ] => ParserNode::DeedMoveCardPassive { deed } => {
                Ok(ParserNode::DeedMoveCardPassive {
                    deed: boseiju_tree::ability_tree::deed::move_card::MoveCard {
                        from: from_zone.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: deed.span().merge(&from_zone.span()),
                        ..deed.clone()
                    },
                })
            }
        },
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
                        counters: Default::default(),
                        order: None,
                        player: None,
                        #[cfg(feature = "spanned_tree")]
                        span: to_zone.span().merge(return_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "return <passive permanent> to <zone>" is a passive move card deed: the cost reading
         * of the rule above.
         *
         * "Return an unblocked attacker you control to hand:", "return a land you control to its
         * owner's hand:" and "return this enchantment to its owner's hand:" are around eighty
         * printings between them, and until now nothing built the bounce as a *passive* deed, so
         * `cost/atomic_cost.rs` -- which already accepts a `DeedMoveCardPassive` -- had nothing
         * to take. The passive reading also admits the object the cost actually names: "a land
         * you control" is a passive permanent, which the active rule above cannot hold.
         *
         * `from` is the battlefield for the reason the "exile <passive permanent>" rule below
         * gives: a permanent only exists there [CR 110.1], so the zone is known even though no
         * word carries it. */
        rule! {
            [
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Return {
                    #[cfg(feature = "spanned_tree")]
                    span: return_span,
                })),
                ParserNode::PermanentPassive { permanent },
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To {
                    #[cfg(feature = "spanned_tree")]
                    span: _to_span,
                })),
                ParserNode::ZoneReference { zone: to_zone },
            ] => ParserNode::DeedMoveCardPassive { deed } => {
                Ok(ParserNode::DeedMoveCardPassive {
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
                        counters: Default::default(),
                        order: None,
                        player: None,
                        #[cfg(feature = "spanned_tree")]
                        span: to_zone.span().merge(return_span),
                    },
                })
            }
        },
        /* "return <active card> to <zone>" is an active move card deed, the card twin of the
         * permanent rule above: "return that card to its owner's hand.", "return this card to
         * your hand.", "return that card to the battlefield under your control."
         *
         * The two rules it sits between read a permanent returned to a zone and a card returned
         * *from* a named zone; a card returned with no source named had neither, which is the
         * wording every "when enchanted creature dies, return that card to ..." aura writes --
         * the creature left the battlefield as the trigger fired, so the card the deed moves is
         * no longer a permanent and no clause says where it is.
         *
         * `from` is `Anywhere` for the reason the "put <active card> into <zone>" rule gives: the
         * text did not say, and a card may be anywhere. The permanent rule above can say
         * `TheBattlefield` instead only because a permanent can be nowhere else [CR 110.1]. */
        rule! {
            [
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Return {
                    #[cfg(feature = "spanned_tree")]
                    span: return_span,
                })),
                ParserNode::CardActive { card },
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To {
                    #[cfg(feature = "spanned_tree")]
                    span: _,
                })),
                ParserNode::ZoneReference { zone: to_zone },
            ] => ParserNode::DeedMoveCardActive { deed } => {
                Ok(ParserNode::DeedMoveCardActive {
                    deed: boseiju_tree::ability_tree::deed::move_card::MoveCard {
                        card: card.clone(),
                        from: boseiju_tree::ability_tree::zone::ZoneReference::Anywhere(
                            boseiju_tree::ability_tree::zone::Anywhere {
                                #[cfg(feature = "spanned_tree")]
                                span: return_span.empty_at_end(),
                            },
                        ),
                        to: to_zone.clone(),
                        controller: None,
                        state: None,
                        until: None,
                        counters: Default::default(),
                        order: None,
                        player: None,
                        #[cfg(feature = "spanned_tree")]
                        span: return_span.merge(&to_zone.span()),
                    },
                })
            }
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
                        counters: Default::default(),
                        order: None,
                        player: None,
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
                        counters: Default::default(),
                        order: None,
                        player: None,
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
                        counters: Default::default(),
                        order: None,
                        player: None,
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
                        counters: Default::default(),
                        order: None,
                        player: None,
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
                        counters: Default::default(),
                        order: None,
                        player: None,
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
                        counters: Default::default(),
                        order: None,
                        player: None,
                        #[cfg(feature = "spanned_tree")]
                        span: zone.span().merge(exile_span),
                    },
                })
            }
        },
        /* "<active player> exiles <active card>" is the same move with its subject written out:
         * "target player exiles a card from their graveyard." (Relic of Progenitus, Graveyard
         * Shovel), "each opponent exiles the top card of their library." (Fathom Feeder), "target
         * opponent exiles two cards from their hand." (Vessel of Malignity).
         *
         * The imperative "exile <active card>" above reads the same move with no subject, and the
         * two are not the same sentence: the player the text names is the one who makes whatever
         * choice the move leaves open, so this rule fills in `player` where the imperative leaves
         * it `None` (D-250).
         *
         * The verb is a different token in the two forms -- the imperative "exile" is an
         * `AmbiguousToken`, the inflected "exiles" a `KeywordAction` -- so the tense is what
         * tells the subject-bearing form apart, not a lookahead.
         *
         * `from` is `Anywhere` for the reason the imperative card rule gives: where the card comes
         * from is written as a zone specifier inside the card phrase ("a card from their
         * graveyard"), never as a clause of the deed. */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Exile,
                        #[cfg(feature = "spanned_tree")]
                        span: exile_span,
                    },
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
                        counters: Default::default(),
                        order: None,
                        player: Some(player.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&card.span()),
                    },
                })
            }
        },
        /* "<active player> exiles <active permanent>" is the same sentence over a permanent, as
         * in "target opponent exiles a creature they control." (Debt to the Kami) and "target
         * opponent exiles an enchantment they control."
         *
         * Split from the card rule exactly as the imperative pair above is split, and for the
         * same reason: a permanent only exists on the battlefield [CR 110.1], so `from` is known
         * even though no word carries it. */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Exile,
                        #[cfg(feature = "spanned_tree")]
                        span: exile_span,
                    },
                })),
                ParserNode::PermanentActive { permanent },
            ] => ParserNode::DeedMoveCardActive { deed } => {
                Ok(ParserNode::DeedMoveCardActive {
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
                        counters: Default::default(),
                        order: None,
                        player: Some(player.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&permanent.span()),
                    },
                })
            }
        },
        /* "<passive player> exiles <passive card>" is the cost reading of the two rules above,
         * which is how a subordinate clause writes the same sentence: "counter target spell unless
         * its controller exiles all cards from their graveyard." (Grip of Amnesia), "at the
         * beginning of your upkeep, sacrifice this creature unless you exile the top creature card
         * of your graveyard." (Barrow Ghoul).
         *
         * Same split as "exile <passive card>" beside "exile <active card>", and as
         * `deed/discard.rs`'s four rules: the wording of a cost and the wording of an imperative
         * are the same, and only the context tells them apart, so both readings are offered and
         * whichever fits its surroundings completes. */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Exile,
                        #[cfg(feature = "spanned_tree")]
                        span: exile_span,
                    },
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
                        counters: Default::default(),
                        order: None,
                        player: Some(player.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&card.span()),
                    },
                })
            }
        },
        /* "<passive player> exiles <passive permanent>" is the same cost over a permanent, as in
         * "unless that player exiles a creature they control".
         *
         * `from` is the battlefield rather than `Anywhere`, as in every other permanent rule
         * here: a permanent only exists on the battlefield [CR 110.1]. */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Exile,
                        #[cfg(feature = "spanned_tree")]
                        span: exile_span,
                    },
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
                        counters: Default::default(),
                        order: None,
                        player: Some(player.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&permanent.span()),
                    },
                })
            }
        },
        /* "<passive player> exile <passive card>" is the same cost clause with a second-person
         * subject, which English writes with the bare verb: "discard a card unless you exile a
         * historic card from your graveyard." (Urza's Tome), "sacrifice this creature unless you
         * exile the top creature card of your graveyard." (Barrow Ghoul), "whenever you exile a
         * card from your graveyard, ..."
         *
         * A separate rule from the two above rather than a tense of them, because the bare verb is
         * a different token: "exile" is an `AmbiguousToken`, "exiles" a `KeywordAction`. Only the
         * passive reading is written, because a spelled-out "you exile ..." is never an imperative
         * in Oracle text -- the imperative drops the subject, and the rule that reads the bare
         * verb with no subject at all is already above. */
        rule! {
            [
                ParserNode::PlayerPassive { player },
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
                        counters: Default::default(),
                        order: None,
                        player: Some(player.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&card.span()),
                    },
                })
            }
        },
        /* "<passive player> exile <passive permanent>" is the same clause over a permanent, as in
         * "whenever you exile another creature you control".
         *
         * `from` is the battlefield rather than `Anywhere`, as in every other permanent rule
         * here: a permanent only exists on the battlefield [CR 110.1]. */
        rule! {
            [
                ParserNode::PlayerPassive { player },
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
                        counters: Default::default(),
                        order: None,
                        player: Some(player.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&permanent.span()),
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
        /* "put <active card> back" is the move that names no destination at all, because the
         * sentence in front of it already did: "look at the top three cards of your library, then
         * put them back in any order." (Ponder), "when this land enters, look at the top three
         * cards of your library, then put them back in any order." (Halimar Depths).
         *
         * The destination is the zone the cards were just taken out of, which is
         * `ZoneReference::OriginZone` (D-219) rather than the `Anywhere` the "put" rules write
         * for an unsaid *source*: "back" says where they go, it does not leave it unsaid. The
         * source itself is unsaid here, so it gets the same `Anywhere` every "put" rule gives it.
         *
         * The order the cards go back in is the "in any order" phrase, which the rules above add
         * on top of the finished deed. */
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
                ParserNode::LexerToken(Token::AdverbialPositional(intermediate::AdverbialPositional::Back {
                    #[cfg(feature = "spanned_tree")]
                    span: back_span,
                })),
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
                        to: boseiju_tree::ability_tree::zone::ZoneReference::OriginZone(
                            boseiju_tree::ability_tree::zone::OriginZone {
                                #[cfg(feature = "spanned_tree")]
                                span: *back_span,
                            },
                        ),
                        controller: None,
                        state: None,
                        until: None,
                        counters: Default::default(),
                        order: None,
                        player: None,
                        #[cfg(feature = "spanned_tree")]
                        span: put_span.merge(back_span),
                    },
                })
            }
        },
    ]
    .into_iter()
    .chain(put_rules)
    .chain(put_into_rules)
    .chain(state_rules)
    .chain(counter_rules)
    .chain(order_rules)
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
