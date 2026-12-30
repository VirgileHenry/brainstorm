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
    let common_specifiers = vec![
        /* "<color specifier>" is a card specifier */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::ColorSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::CardSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::ColorSpecifier { specifier }] => Ok(ParserNode::CardSpecifier {
                    specifier: object::specified_object::CardSpecifier::Color(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<zone specifier>" is a card specifier: "a card from your graveyard" */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::ZoneSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::CardSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::ZoneSpecifier { specifier }] => Ok(ParserNode::CardSpecifier {
                    specifier: object::specified_object::CardSpecifier::Zone(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ];

    let characteristic_specifiers = vec![
        /* "with mana value <number>" makes a mana value specifier */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::With {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::ManaValue {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Number {
                    number: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::CardSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::With {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::ManaValue { .. })),
                    ParserNode::Number { number },
                ] => Ok(ParserNode::CardSpecifier {
                    specifier: object::specified_object::CardSpecifier::WithCharacteristic(
                        object::specified_object::CardCharacteristicSpecifier::ManaValue(
                            object::specified_object::CardManaValueSpecifier {
                                mana_value: number.clone(),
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
            merged: ParserNode::CardSpecifier {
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
                ] => Ok(ParserNode::CardSpecifier {
                    specifier: object::specified_object::CardSpecifier::WithCharacteristic(
                        object::specified_object::CardCharacteristicSpecifier::KeywordAbility(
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
    ];

    /* "<choice specifier>" is a card specifier: "a card of your choice" */
    let choice_specifiers = vec![rule! {
        [
            ParserNode::ChoiceSpecifier { specifier },
        ] => ParserNode::CardSpecifier { specifier } => {
            Ok(ParserNode::CardSpecifier {
                specifier: object::specified_object::CardSpecifier::Choice(specifier.clone()),
            })
        }
    }];

    let merging_specifiers = vec![
        /* "<card specifier>" on its own can make a card specifiers node */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::CardSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::CardSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::CardSpecifier { specifier }] => Ok(ParserNode::CardSpecifiers {
                    specifiers: object::specified_object::Specifiers::Single(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<card specifiers> <card specifier>" -> and list, one factor longer (D-243) */
        rule! {
            [
                ParserNode::CardSpecifiers { specifiers },
                ParserNode::CardSpecifier { specifier },
            ] => ParserNode::CardSpecifiers { specifiers } => {
                Ok(ParserNode::CardSpecifiers {
                    specifiers: specifiers.add_factor_specifier(specifier.clone()),
                })
            }
        },
        /* "<card specifier>, <card specifier>" is the same and list written with the comma oracle
         * text sometimes puts between two factors of one noun phrase: "for each noncreature,
         * nonland card in your graveyard" says exactly what the juxtaposed form says. */
        rule! {
            [
                ParserNode::CardSpecifier { specifier: s1 },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::CardSpecifier { specifier: s2 },
            ] => ParserNode::CardSpecifiers { specifiers } => {
                Ok(ParserNode::CardSpecifiers {
                    specifiers: object::specified_object::Specifiers::And(object::specified_object::SpecifierAndList {
                        specifiers: [s1.clone(), s2.clone()].into_iter().collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: s1.span().merge(&s2.span()),
                    }),
                })
            }
        },
        /* "<card specifier> or <card specifier>" -> or list */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CardSpecifier {
                    specifier: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::CardSpecifier {
                    specifier: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::CardSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CardSpecifier { specifier: s1 },
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or { .. })),
                    ParserNode::CardSpecifier { specifier: s2 },
                ] => Ok(ParserNode::CardSpecifiers {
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
        /* "<card specifier> and/or <card specifier>" is the same or list: at the specifier level
         * "and/or" says what "or" says, because a specifier narrows one object rather than
         * picking between objects. "for each artifact and/or enchantment card in your
         * graveyard". See the same rule in `creature_specifiers` for why, and D-147 for the kind
         * level above it. */
        rule! {
            [
                ParserNode::CardSpecifier { specifier: s1 },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::AndOr {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_or_span,
                })),
                ParserNode::CardSpecifier { specifier: s2 },
            ] => ParserNode::CardSpecifiers { specifiers } => {
                Ok(ParserNode::CardSpecifiers {
                    specifiers: object::specified_object::Specifiers::Or(object::specified_object::SpecifierOrList {
                        specifiers: [s1.clone(), s2.clone()].into_iter().collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: s1.span().merge(&s2.span()),
                    }),
                })
            }
        },
    ];

    /* "that's <specifiers>" is the same specifiers written as a contracted relative clause,
     * behind the noun instead of in front of it. See `super::relative_clause`. */
    let relative_clause_specifiers = super::relative_clause::openers()
        .map(|opener| ParserRule {
            expanded: super::relative_clause::lhs(
                opener,
                ParserNode::CardSpecifiers {
                    specifiers: Default::default(),
                }
                .id(),
            ),
            merged: ParserNode::CardSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match nodes.last() {
                Some(ParserNode::CardSpecifiers { specifiers }) => Ok(ParserNode::CardSpecifiers {
                    specifiers: specifiers.clone(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    /* "<specifiers> that are <specifiers>" conjoins the clause with the postfix specifiers already
     * written on the same noun: "exile all cards that are black or red from all graveyards."
     * (Nihil Spellbomb's cousins). See `super::relative_clause::lhs_after_specifiers`. */
    let trailing_relative_clause_specifiers = super::relative_clause::openers()
        .map(|opener| ParserRule {
            expanded: super::relative_clause::lhs_after_specifiers(
                opener,
                ParserNode::CardSpecifiers {
                    specifiers: Default::default(),
                }
                .id(),
            ),
            merged: ParserNode::CardSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match (nodes.first(), nodes.last()) {
                (
                    Some(ParserNode::CardSpecifiers { specifiers: leading }),
                    Some(ParserNode::CardSpecifiers { specifiers: trailing }),
                ) => Ok(ParserNode::CardSpecifiers {
                    specifiers: leading.merge_specifiers(trailing.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    [
        common_specifiers,
        characteristic_specifiers,
        choice_specifiers,
        merging_specifiers,
        relative_clause_specifiers,
        trailing_relative_clause_specifiers,
    ]
    .into_iter()
    .flatten()
}
