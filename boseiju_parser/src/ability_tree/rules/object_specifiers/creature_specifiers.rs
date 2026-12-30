use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = ParserRule> {
    /* <creature subtype> is a creature "subtype" specifier */
    let subtypes_to_specifiers = boseiju_lexer::terminal::CreatureSubtype::all()
        .map(|subtype| ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::CreatureSubtype(subtype)).id()]),
            merged: ParserNode::CreatureSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LexerToken(Token::CreatureSubtype(subtype))] => Ok(ParserNode::CreatureSpecifier {
                    specifier: object::specified_object::CreatureSpecifier::Subtype(
                        object::specified_object::CreatureSubtypeSpecifier {
                            subtype: *subtype,
                            #[cfg(feature = "spanned_tree")]
                            span: subtype.span(),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    let characteristic_specifiers = vec![
        /* "with mana value <number>" makes a mana value specifier */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::With {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::ManaValue {
                    #[cfg(feature = "spanned_tree")]
                    span: _mana_value_span,
                })),
                ParserNode::Number { number },
            ] => ParserNode::CreatureSpecifier { specifier } => {
                Ok(ParserNode::CreatureSpecifier {
                    specifier: object::specified_object::CreatureSpecifier::WithCharacteristic(
                        object::specified_object::CreatureCharacteristicSpecifier::ManaValue(
                            object::specified_object::CardManaValueSpecifier {
                                mana_value: number.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: number.span().merge(start_span),
                            },
                        ),
                    ),
                })
            }
        },
        /* "with power <number>" makes a power specifier */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::With {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::Power {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::CreatureSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::With {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::Power { .. })),
                    ParserNode::Number { number },
                ] => Ok(ParserNode::CreatureSpecifier {
                    specifier: object::specified_object::CreatureSpecifier::WithCharacteristic(
                        object::specified_object::CreatureCharacteristicSpecifier::Power(
                            object::specified_object::CreaturePowerSpecifier {
                                power: number.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: number.span().merge(start_span),
                            },
                        ),
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "with <keyword ability>" makes a keyword ability specifier */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::With {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::KeywordAbility {
                    keyword_ability: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::CreatureSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::With {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::KeywordAbility { keyword_ability },
                ] => Ok(ParserNode::CreatureSpecifier {
                    specifier: object::specified_object::CreatureSpecifier::WithCharacteristic(
                        object::specified_object::CreatureCharacteristicSpecifier::KeywordAbility(
                            object::specified_object::KeywordAbilitySpecifier {
                                keyword_ability: Box::new(keyword_ability.clone()),
                                #[cfg(feature = "spanned_tree")]
                                span: keyword_ability.span().merge(start_span),
                            },
                        ),
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "without <keyword ability>" picks out the creatures that lack it */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Without {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::KeywordAbility { keyword_ability },
            ] => ParserNode::CreatureSpecifier { specifier } => {
                Ok(ParserNode::CreatureSpecifier {
                    specifier: object::specified_object::CreatureSpecifier::WithoutKeywordAbility(
                        object::specified_object::WithoutKeywordAbilitySpecifier {
                            keyword_ability: Box::new(keyword_ability.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: keyword_ability.span().merge(start_span),
                        },
                    ),
                })
            }
        },
    ];

    let common_specifiers = vec![
        /* "<control specifier>" is a creature specifier */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::ControlSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::CreatureSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::ControlSpecifier { specifier }] => Ok(ParserNode::CreatureSpecifier {
                    specifier: object::specified_object::CreatureSpecifier::Control(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<color specifier>" is a creature specifier */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::ColorSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::CreatureSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::ColorSpecifier { specifier }] => Ok(ParserNode::CreatureSpecifier {
                    specifier: object::specified_object::CreatureSpecifier::Color(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<another specifier>" is a creature specifier */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::AnotherSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::CreatureSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::AnotherSpecifier { specifier }] => Ok(ParserNode::CreatureSpecifier {
                    specifier: object::specified_object::CreatureSpecifier::Another(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "on the battlefield" is a creature specifier, as in "for each Elf on the battlefield".
         *
         * It is keyed on these two tokens rather than lifting the `<preposition> <zone>`
         * specifier that `common_specifiers` already builds: the battlefield is the only zone a
         * *creature* can be in [CR 110.1] — a creature card in a graveyard is a card, not a
         * creature — so lifting that specifier wholesale would make "a creature in your
         * graveyard" grammatical, and every spurious derivation it bought could win the
         * ambiguity coin flip against the right one. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::On {
                    #[cfg(feature = "spanned_tree")]
                    span: on_span,
                })),
                ParserNode::LexerToken(Token::GlobalZone(intermediate::GlobalZone::TheBattlefield {
                    #[cfg(feature = "spanned_tree")]
                    span: battlefield_span,
                })),
            ] => ParserNode::CreatureSpecifier { specifier } => {
                Ok(ParserNode::CreatureSpecifier {
                    specifier: object::specified_object::CreatureSpecifier::Zone(object::specified_object::ZoneSpecifier {
                        zone: boseiju_tree::ability_tree::zone::ZoneReference::TheBattlefield(
                            boseiju_tree::ability_tree::zone::TheBattlefield {
                                #[cfg(feature = "spanned_tree")]
                                span: *battlefield_span,
                            },
                        ),
                        #[cfg(feature = "spanned_tree")]
                        span: on_span.merge(battlefield_span),
                    }),
                })
            }
        },
    ];

    /* "<choice specifier>" is a creature specifier: "a creature of their choice" */
    let choice_specifiers = vec![rule! {
        [
            ParserNode::ChoiceSpecifier { specifier },
        ] => ParserNode::CreatureSpecifier { specifier } => {
            Ok(ParserNode::CreatureSpecifier {
                specifier: object::specified_object::CreatureSpecifier::Choice(specifier.clone()),
            })
        }
    }];

    let merging_specifiers = vec![
        /* "<creature specifier>" on its own can make a creature specifiers node */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::CreatureSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::CreatureSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::CreatureSpecifier { specifier }] => Ok(ParserNode::CreatureSpecifiers {
                    specifiers: object::specified_object::Specifiers::Single(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<creature specifiers> <creature specifier>" -> and list, one factor longer (D-243) */
        rule! {
            [
                ParserNode::CreatureSpecifiers { specifiers },
                ParserNode::CreatureSpecifier { specifier },
            ] => ParserNode::CreatureSpecifiers { specifiers } => {
                Ok(ParserNode::CreatureSpecifiers {
                    specifiers: specifiers.add_factor_specifier(specifier.clone()),
                })
            }
        },
        /* "<creature specifier>, <creature specifier>" is the same and list written with the
         * comma oracle text sometimes puts between two factors of one noun phrase: "each
         * nonartifact, nonblack creature" says exactly what the juxtaposed form says. */
        rule! {
            [
                ParserNode::CreatureSpecifier { specifier: s1 },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::CreatureSpecifier { specifier: s2 },
            ] => ParserNode::CreatureSpecifiers { specifiers } => {
                Ok(ParserNode::CreatureSpecifiers {
                    specifiers: object::specified_object::Specifiers::And(object::specified_object::SpecifierAndList {
                        specifiers: [s1.clone(), s2.clone()].into_iter().collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: s1.span().merge(&s2.span()),
                    }),
                })
            }
        },
        /* "<creature specifier> or <creature specifier>" -> or list */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CreatureSpecifier {
                    specifier: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::CreatureSpecifier {
                    specifier: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::CreatureSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CreatureSpecifier { specifier: s1 },
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or { .. })),
                    ParserNode::CreatureSpecifier { specifier: s2 },
                ] => Ok(ParserNode::CreatureSpecifiers {
                    specifiers: object::specified_object::Specifiers::Or(object::specified_object::SpecifierOrList {
                        specifiers: [s1.clone(), s2.clone()].into_iter().collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: s1.span().merge(&s2.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<creature specifier> and/or <creature specifier>" is the same or list the rule above
         * builds. A specifier narrows what one object may *be*, so "and/or" and "or" say the same
         * thing here: "~ deals 1 damage to each white and/or blue creature." hits the white ones,
         * the blue ones and the white-and-blue ones alike, exactly as "each white or blue
         * creature" would, and the wording exists only to deny the reading where the two factors
         * have to hold at once. That is the D-147 argument one level down from the kind. */
        rule! {
            [
                ParserNode::CreatureSpecifier { specifier: s1 },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::AndOr {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_or_span,
                })),
                ParserNode::CreatureSpecifier { specifier: s2 },
            ] => ParserNode::CreatureSpecifiers { specifiers } => {
                Ok(ParserNode::CreatureSpecifiers {
                    specifiers: object::specified_object::Specifiers::Or(object::specified_object::SpecifierOrList {
                        specifiers: [s1.clone(), s2.clone()].into_iter().collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: s1.span().merge(&s2.span()),
                    }),
                })
            }
        },
    ];

    let relative_clause_specifiers = super::relative_clause::openers()
        .map(|opener| ParserRule {
            expanded: super::relative_clause::lhs(
                opener,
                ParserNode::CreatureSpecifiers {
                    specifiers: Default::default(),
                }
                .id(),
            ),
            merged: ParserNode::CreatureSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match nodes.last() {
                Some(ParserNode::CreatureSpecifiers { specifiers }) => Ok(ParserNode::CreatureSpecifiers {
                    specifiers: specifiers.clone(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    /* "<specifiers> that are <specifiers>" conjoins the clause with the postfix specifiers already
     * written on the same noun: "creatures you control that are enchanted get +1/+1." (Three
     * Dreams). See `super::relative_clause::lhs_after_specifiers`. */
    let trailing_relative_clause_specifiers = super::relative_clause::openers()
        .map(|opener| ParserRule {
            expanded: super::relative_clause::lhs_after_specifiers(
                opener,
                ParserNode::CreatureSpecifiers {
                    specifiers: Default::default(),
                }
                .id(),
            ),
            merged: ParserNode::CreatureSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match (nodes.first(), nodes.last()) {
                (
                    Some(ParserNode::CreatureSpecifiers { specifiers: leading }),
                    Some(ParserNode::CreatureSpecifiers { specifiers: trailing }),
                ) => Ok(ParserNode::CreatureSpecifiers {
                    specifiers: leading.merge_specifiers(trailing.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    [
        subtypes_to_specifiers,
        characteristic_specifiers,
        common_specifiers,
        choice_specifiers,
        merging_specifiers,
        relative_clause_specifiers,
        trailing_relative_clause_specifiers,
    ]
    .into_iter()
    .flatten()
}
