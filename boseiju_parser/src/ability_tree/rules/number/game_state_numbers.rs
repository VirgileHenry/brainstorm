use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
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
