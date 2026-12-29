use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_lexer::terminal;
use boseiju_tree::ability_tree::number;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "the number of <permanent active>" counts the permanents matching that reference.
         *
         * The lexer fuses "the number" into a single `Number::ThatNumber` token (it is matched
         * before the bare article, as `lex` prefers the longest word run), so the words of the
         * phrase are `ThatNumber` then the preposition "of".
         *
         * The counted reference is the *active* one, as the bare plural the counting phrase
         * takes ("the number of creatures you control") is the implicit-"all" active
         * quantifier, exactly as "for each <permanent active>" already reads it.
         *
         * The words are part of the rule on purpose: a bare permanent reference is *not* a
         * number, and letting it reduce to one would make every permanent in the corpus also
         * parse as a count. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::Number(intermediate::Number::ThatNumber {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::PermanentActive {
                    permanent: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::GameStateNumber {
                number: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::Number(intermediate::Number::ThatNumber {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of { .. })),
                    ParserNode::PermanentActive { permanent },
                ] => Ok(ParserNode::GameStateNumber {
                    number: number::GameStateNumber::NumberOfActivePermanents(
                        number::game_state_number::NumberOfActivePermanents {
                            permanent: permanent.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: permanent.span().merge(start_span),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "the number of <specified card>" counts the cards matching that reference, as in "the
         * number of cards in your hand" or "the number of creature cards in all graveyards".
         *
         * A card is not a permanent [CR 110.1], so this cannot go through the permanent rule
         * above, and it is written against the bare `SpecifiedCard` rather than against a
         * quantified card reference on purpose. "the number of" *is* the quantification, so the
         * noun phrase it counts is always a bare plural with no quantifier of its own -- and
         * keying the rule on a quantified reference would also match everything the permanent
         * rule already matches, since a permanent reference lifts to a card one, giving two
         * derivations of every permanent count. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::Number(intermediate::Number::ThatNumber {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::SpecifiedCard {
                    card: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::GameStateNumber {
                number: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::Number(intermediate::Number::ThatNumber {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of { .. })),
                    ParserNode::SpecifiedCard { card },
                ] => Ok(ParserNode::GameStateNumber {
                    number: number::GameStateNumber::NumberOfCards(number::game_state_number::NumberOfCards {
                        card: card.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: card.span().merge(start_span),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* A count read off the game state is a number like any other. */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::GameStateNumber {
                number: Default::default(),
            }
            .id()]),
            merged: ParserNode::Number {
                number: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::GameStateNumber { number }] => Ok(ParserNode::Number {
                    number: number::Number::GameState(number::GameStateCountNumber {
                        count: Box::new(number.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: number.span(),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
    .chain(object_characteristic_rules())
    .chain(counter_count_rules())
    .chain(extreme_characteristic_rules())
    .chain(player_characteristic_rules())
}

/// The player property an "equal to your `<property>`" phrase reads, mapped from the token that
/// arrived.
///
/// The player twin of [`counted_characteristic`], and filtered the same way: the properties of
/// [`intermediate::PlayerProperties`] that are not an amount — "devotion", which is not a number
/// until a color is named, and "starting deck" and "opening hand", which are sets of cards — get
/// no rule, so a phrase naming one of them is not read as a number.
fn player_characteristic(
    property: &intermediate::PlayerProperties,
) -> Result<number::game_state_number::PlayerCharacteristicKind, &'static str> {
    use intermediate::PlayerProperties as Property;
    use number::game_state_number::PlayerCharacteristicKind as Characteristic;

    match property {
        Property::HandSize { .. } => Ok(Characteristic::HandSize {
            #[cfg(feature = "spanned_tree")]
            span: property.span(),
        }),
        Property::LifeTotal { .. } => Ok(Characteristic::LifeTotal {
            #[cfg(feature = "spanned_tree")]
            span: property.span(),
        }),
        Property::MaximumHandSize { .. } => Ok(Characteristic::MaximumHandSize {
            #[cfg(feature = "spanned_tree")]
            span: property.span(),
        }),
        Property::MinimumDeckSize { .. } => Ok(Characteristic::MinimumDeckSize {
            #[cfg(feature = "spanned_tree")]
            span: property.span(),
        }),
        Property::Speed { .. } => Ok(Characteristic::Speed {
            #[cfg(feature = "spanned_tree")]
            span: property.span(),
        }),
        Property::StartingHandSize { .. } => Ok(Characteristic::StartingHandSize {
            #[cfg(feature = "spanned_tree")]
            span: property.span(),
        }),
        Property::StartingLifeTotal { .. } => Ok(Characteristic::StartingLifeTotal {
            #[cfg(feature = "spanned_tree")]
            span: property.span(),
        }),
        _ => Err("Provided tokens do not match rule definition"),
    }
}

/// "your life total", "each player's speed": a numeric property of a single player.
///
/// The two rules are the player twins of the two in [`object_characteristic_rules`], and split
/// the same way. "your `<property>`" names no player of its own, so the player it belongs to is
/// the elided "you" and the possessive carries its span; every other wording names the player
/// outright and joins it with "'s", which lexes as `AmbiguousToken::ApostropheS`.
///
/// One rule pair is generated per property, because a `LexerToken` rule is keyed on the id of the
/// value its token carries. See `D-237`.
fn player_characteristic_rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        intermediate::PlayerProperties::HandSize {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::PlayerProperties::LifeTotal {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::PlayerProperties::MaximumHandSize {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::PlayerProperties::MinimumDeckSize {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::PlayerProperties::Speed {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::PlayerProperties::StartingHandSize {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::PlayerProperties::StartingLifeTotal {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ]
    .into_iter()
    .flat_map(|property| {
        [
            /* "your <property>" is the property of the ability's controller: the possessive names
             * no player of its own, so the reference is the elided "you" spanning the possessive
             * itself, exactly as the "its <characteristic>" rule above reads "its". */
            rule! {
                [
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                        #[cfg(feature = "spanned_tree")]
                        span: your_span,
                    })),
                    /* The id depends on which property this rule was generated for, and the
                     * pattern on the left only binds it -- hence the explicit id expression. */
                    ParserNode::LexerToken(Token::PlayerProperties(property))
                        = ParserNode::LexerToken(Token::PlayerProperties(property)),
                ] => ParserNode::GameStateNumber { number } => {
                    Ok(ParserNode::GameStateNumber {
                        number: number::GameStateNumber::PlayerCharacteristic(
                            number::game_state_number::PlayerCharacteristicValue {
                                player: Box::new(boseiju_tree::ability_tree::player::PlayerReference::You(
                                    boseiju_tree::ability_tree::player::You {
                                        #[cfg(feature = "spanned_tree")]
                                        span: *your_span,
                                    },
                                )),
                                characteristic: player_characteristic(property)?,
                                #[cfg(feature = "spanned_tree")]
                                span: your_span.merge(&property.span()),
                            },
                        ),
                    })
                }
            },
            /* "<player active>'s <property>" names the player outright, as in "each player's life
             * total" or "target opponent's maximum hand size". */
            rule! {
                [
                    ParserNode::PlayerActive { player },
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS {
                        #[cfg(feature = "spanned_tree")]
                        span: _apostrophe_span,
                    })),
                    ParserNode::LexerToken(Token::PlayerProperties(property))
                        = ParserNode::LexerToken(Token::PlayerProperties(property)),
                ] => ParserNode::GameStateNumber { number } => {
                    Ok(ParserNode::GameStateNumber {
                        number: number::GameStateNumber::PlayerCharacteristic(
                            number::game_state_number::PlayerCharacteristicValue {
                                player: Box::new(player.clone()),
                                characteristic: player_characteristic(property)?,
                                #[cfg(feature = "spanned_tree")]
                                span: player.span().merge(&property.span()),
                            },
                        ),
                    })
                }
            },
        ]
        .into_iter()
    })
}

/// Which end of the range a superlative asks for, mapped from the comparison token that arrived.
///
/// "highest" and "lowest" fold into the same two ends as "greatest" and "least", for the reason
/// [`number::game_state_number::Extremum`] gives: the two pairs differ in what is being compared,
/// not in the comparison. The other [`intermediate::EnglishComparison`] words — "most", "fewest",
/// "equal" — are not one end of a range of amounts and are not generated a rule, in the way
/// [`counted_characteristic`] leaves the card properties that are not an amount alone.
fn superlative_extremum(
    comparison: &intermediate::EnglishComparison,
) -> Result<number::game_state_number::Extremum, &'static str> {
    use intermediate::EnglishComparison as Comparison;
    use number::game_state_number::Extremum;

    match comparison {
        Comparison::Greatest { .. } | Comparison::Highest { .. } => Ok(Extremum::Greatest {
            #[cfg(feature = "spanned_tree")]
            span: comparison.span(),
        }),
        Comparison::Least { .. } | Comparison::Lowest { .. } => Ok(Extremum::Least {
            #[cfg(feature = "spanned_tree")]
            span: comparison.span(),
        }),
        _ => Err("Provided tokens do not match rule definition"),
    }
}

/// "the greatest power among creatures you control", "the least power among creatures they
/// control": one end of the range a numeric characteristic takes over a set of permanents.
///
/// The set is an *active* permanent reference, as in the "the number of `<permanent active>`"
/// rule above: the bare plural after "among" is the implicit-"all" active quantifier, which is
/// what carries "creatures they control", "creatures on the battlefield", "other creatures you
/// control" and "artifacts you control" with no rule of their own.
///
/// "the greatest" is two tokens and not one. The lexer fuses "the number" into
/// `Number::ThatNumber` but has no such token for a superlative, so the article is matched here.
///
/// One rule is generated per (superlative, characteristic) pair, because a `LexerToken` rule is
/// keyed on the id of the value its token carries. See `D-236`.
fn extreme_characteristic_rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    let superlatives = [
        intermediate::EnglishComparison::Greatest {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::EnglishComparison::Highest {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::EnglishComparison::Least {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::EnglishComparison::Lowest {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ];

    superlatives.into_iter().flat_map(|superlative| {
        [
            intermediate::CardProperty::Loyalty {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            intermediate::CardProperty::ManaValue {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            intermediate::CardProperty::Power {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            intermediate::CardProperty::Toughness {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
        ]
        .into_iter()
        .map(move |characteristic| {
            rule! {
                [
                    ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                        #[cfg(feature = "spanned_tree")]
                        span: the_span,
                    })),
                    /* Both tokens decide which id this rule is keyed on, and the patterns on the
                     * left only bind them -- hence the explicit id expressions. */
                    ParserNode::LexerToken(Token::EnglishComparison(superlative))
                        = ParserNode::LexerToken(Token::EnglishComparison(superlative)),
                    ParserNode::LexerToken(Token::CardProperty(characteristic))
                        = ParserNode::LexerToken(Token::CardProperty(characteristic)),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Among {
                        #[cfg(feature = "spanned_tree")]
                        span: _among_span,
                    })),
                    ParserNode::PermanentActive { permanent },
                ] => ParserNode::GameStateNumber { number } => {
                    Ok(ParserNode::GameStateNumber {
                        number: number::GameStateNumber::ExtremeCharacteristicAmong(
                            number::game_state_number::ExtremeCharacteristicAmong {
                                extremum: superlative_extremum(superlative)?,
                                characteristic: counted_characteristic(characteristic)?,
                                permanent: permanent.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: the_span.merge(&permanent.span()),
                            },
                        ),
                    })
                }
            }
        })
    })
}

/// "the number of +1/+1 counters on it", "each oil counter on this creature": how many counters
/// of one kind sit on a single object.
///
/// The two wordings read the same thing off the board and so build the same node, with two
/// lead-ins, exactly as the permanent counts above have one lead-in each.
///
/// The "each" wording reduces here *without* its "for": giving the count a node of its own means
/// every host of an amount reads a bare `"for" <game state number>` and gains the counter
/// wording at once, instead of each host respelling the whole phrase. The permanent form cannot
/// work that way, as there the "each" belongs to the reference and the reference has already
/// consumed it, which is why each host carries one rule per shape.
///
/// One rule pair is generated per counter kind because the lexer's counter token carries its
/// kind in its id, as [`crate::ability_tree::rules::deed::put_counters`] already does.
fn counter_count_rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    terminal::Counter::all().flat_map(|counter| {
        [
            /* "the number of <counter> on <permanent active>" counts the counters on that object.
             *
             * "the number" is one fused `Number::ThatNumber` token, as the permanent count above
             * spells out. */
            ParserRule {
                expanded: RuleLhs::new(&[
                    ParserNode::LexerToken(Token::Number(intermediate::Number::ThatNumber {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    }))
                    .id(),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    }))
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
                merged: ParserNode::GameStateNumber {
                    number: Default::default(),
                }
                .id(),
                reduction: |nodes: &[ParserNode]| match &nodes {
                    &[
                        ParserNode::LexerToken(Token::Number(intermediate::Number::ThatNumber {
                            #[cfg(feature = "spanned_tree")]
                                span: start_span,
                        })),
                        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of { .. })),
                        ParserNode::LexerToken(Token::Counter(counter)),
                        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::On { .. })),
                        ParserNode::PermanentActive { permanent },
                    ] => Ok(ParserNode::GameStateNumber {
                        number: number::GameStateNumber::NumberOfCounters(number::game_state_number::NumberOfCounters {
                            counter: *counter,
                            object: Box::new(permanent.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: permanent.span().merge(start_span),
                        }),
                    }),
                    _ => Err("Provided tokens do not match rule definition"),
                },
                creation_loc: ParserRuleDeclarationLocation::here(),
            },
            /* "each <counter> on <permanent active>" is the same count, as the "for each" wording
             * spells it. The "each" here quantifies the counters, not the object they sit on, so
             * it stays a bare `CountSpecifier` token rather than being folded into a reference. */
            ParserRule {
                expanded: RuleLhs::new(&[
                    ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    }))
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
                merged: ParserNode::GameStateNumber {
                    number: Default::default(),
                }
                .id(),
                reduction: |nodes: &[ParserNode]| match &nodes {
                    &[
                        ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                            #[cfg(feature = "spanned_tree")]
                                span: start_span,
                        })),
                        ParserNode::LexerToken(Token::Counter(counter)),
                        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::On { .. })),
                        ParserNode::PermanentActive { permanent },
                    ] => Ok(ParserNode::GameStateNumber {
                        number: number::GameStateNumber::NumberOfCounters(number::game_state_number::NumberOfCounters {
                            counter: *counter,
                            object: Box::new(permanent.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: permanent.span().merge(start_span),
                        }),
                    }),
                    _ => Err("Provided tokens do not match rule definition"),
                },
                creation_loc: ParserRuleDeclarationLocation::here(),
            },
        ]
        .into_iter()
    })
}

/// The characteristic an "equal to its <characteristic>" phrase reads, mapped from the card
/// property token that actually arrived.
///
/// A [`ParserRule::reduction`] is a plain `fn` pointer and so cannot close over the
/// characteristic its rule was generated for; `expanded` has already gated which token can
/// reach here, so matching it again is the same trick `deed/deal_damages.rs` uses for its
/// damage kind.
fn counted_characteristic(
    property: &intermediate::CardProperty,
) -> Result<number::game_state_number::ObjectCharacteristicKind, &'static str> {
    use intermediate::CardProperty;
    use number::game_state_number::ObjectCharacteristicKind as Characteristic;

    match property {
        CardProperty::Loyalty { .. } => Ok(Characteristic::Loyalty {
            #[cfg(feature = "spanned_tree")]
            span: property.span(),
        }),
        CardProperty::ManaValue { .. } => Ok(Characteristic::ManaValue {
            #[cfg(feature = "spanned_tree")]
            span: property.span(),
        }),
        CardProperty::Power { .. } => Ok(Characteristic::Power {
            #[cfg(feature = "spanned_tree")]
            span: property.span(),
        }),
        CardProperty::Toughness { .. } => Ok(Characteristic::Toughness {
            #[cfg(feature = "spanned_tree")]
            span: property.span(),
        }),
        _ => Err("Provided tokens do not match rule definition"),
    }
}

/// "its power", "that creature's mana value": a numeric characteristic of a single object.
///
/// The rules are generated over the four card properties that *are* an amount, not over
/// [`intermediate::CardProperty`] as a whole: "equal to its name" is not a number, and a rule
/// that accepted every card property here would read one as one. Note that
/// `CardProperty::ManaValue` is also the lexer's token for "mana cost", which is correct for
/// this slot, as "equal to its mana cost" is the old wording of the same number.
fn object_characteristic_rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        intermediate::CardProperty::Loyalty {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::CardProperty::ManaValue {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::CardProperty::Power {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::CardProperty::Toughness {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ]
    .into_iter()
    .flat_map(|characteristic| {
        [
            /* "its <characteristic>" is the characteristic of a previously mentionned object, as
             * in "it deals damage equal to its power to target creature". "its" names no object
             * of its own, so the object it belongs to is a previously mentionned one spanning
             * the possessive itself, exactly as the "its controller" rule in `player.rs`. */
            ParserRule {
                expanded: RuleLhs::new(&[
                    ParserNode::LexerToken(Token::EnglishPossessive(intermediate::EnglishPossessive::Its {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    }))
                    .id(),
                    ParserNode::LexerToken(Token::CardProperty(characteristic)).id(),
                ]),
                merged: ParserNode::GameStateNumber {
                    number: Default::default(),
                }
                .id(),
                reduction: |nodes: &[ParserNode]| match &nodes {
                    &[
                        ParserNode::LexerToken(Token::EnglishPossessive(intermediate::EnglishPossessive::Its {
                            #[cfg(feature = "spanned_tree")]
                                span: its_span,
                        })),
                        ParserNode::LexerToken(Token::CardProperty(characteristic)),
                    ] => Ok(ParserNode::GameStateNumber {
                        number: number::GameStateNumber::ObjectCharacteristic(
                            number::game_state_number::ObjectCharacteristicValue {
                                object: Box::new(boseiju_tree::ability_tree::object::Permanent::PreviouslyMentionned(
                                    boseiju_tree::ability_tree::object::PreviouslyMentionned {
                                        #[cfg(feature = "spanned_tree")]
                                        span: *its_span,
                                    },
                                )),
                                characteristic: counted_characteristic(characteristic)?,
                                #[cfg(feature = "spanned_tree")]
                                span: its_span.merge(&characteristic.span()),
                            },
                        ),
                    }),
                    _ => Err("Provided tokens do not match rule definition"),
                },
                creation_loc: ParserRuleDeclarationLocation::here(),
            },
            /* "<permanent active>'s <characteristic>" names the object outright, as in "it deals
             * damage equal to that creature's power". The possessive "'s" lexes as
             * `AmbiguousToken::ApostropheS`, as the "<object>'s controller" rule already spells. */
            ParserRule {
                expanded: RuleLhs::new(&[
                    ParserNode::PermanentActive {
                        permanent: Default::default(),
                    }
                    .id(),
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    }))
                    .id(),
                    ParserNode::LexerToken(Token::CardProperty(characteristic)).id(),
                ]),
                merged: ParserNode::GameStateNumber {
                    number: Default::default(),
                }
                .id(),
                reduction: |nodes: &[ParserNode]| match &nodes {
                    &[
                        ParserNode::PermanentActive { permanent },
                        ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS { .. })),
                        ParserNode::LexerToken(Token::CardProperty(characteristic)),
                    ] => Ok(ParserNode::GameStateNumber {
                        number: number::GameStateNumber::ObjectCharacteristic(
                            number::game_state_number::ObjectCharacteristicValue {
                                object: Box::new(permanent.clone()),
                                characteristic: counted_characteristic(characteristic)?,
                                #[cfg(feature = "spanned_tree")]
                                span: permanent.span().merge(&characteristic.span()),
                            },
                        ),
                    }),
                    _ => Err("Provided tokens do not match rule definition"),
                },
                creation_loc: ParserRuleDeclarationLocation::here(),
            },
        ]
        .into_iter()
    })
}
