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
    /* <enchantment subtype> is a enchantment "subtype" specifier */
    let subtypes_to_specifiers = boseiju_lexer::terminal::EnchantmentSubtype::all()
        .map(|subtype| ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::EnchantmentSubtype(subtype)).id()]),
            merged: ParserNode::EnchantmentSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LexerToken(Token::EnchantmentSubtype(subtype))] => Ok(ParserNode::EnchantmentSpecifier {
                    specifier: object::specified_object::EnchantmentSpecifier::Subtype(
                        object::specified_object::EnchantmentSubtypeSpecifier {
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

    let characteristic_specifiers = vec![/* "with mana value <number>" makes a mana value specifier */ rule! {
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
        ] => ParserNode::EnchantmentSpecifier { specifier } => {
            Ok(ParserNode::EnchantmentSpecifier {
                specifier: object::specified_object::EnchantmentSpecifier::ManaValue(
                    object::specified_object::CardManaValueSpecifier {
                        mana_value: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: number.span().merge(start_span),
                    },
                ),
            })
        }
    }];

    let common_specifiers = vec![
        /* "<control specifier>" is a enchantment specifier */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::ControlSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::EnchantmentSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::ControlSpecifier { specifier }] => Ok(ParserNode::EnchantmentSpecifier {
                    specifier: object::specified_object::EnchantmentSpecifier::Control(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<color specifier>" is a enchantment specifier */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::ColorSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::EnchantmentSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::ColorSpecifier { specifier }] => Ok(ParserNode::EnchantmentSpecifier {
                    specifier: object::specified_object::EnchantmentSpecifier::Color(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<another specifier>" is a enchantment specifier */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::AnotherSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::EnchantmentSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::AnotherSpecifier { specifier }] => Ok(ParserNode::EnchantmentSpecifier {
                    specifier: object::specified_object::EnchantmentSpecifier::Another(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "on the battlefield" is an enchantment specifier, as in "for each Aura on the
         * battlefield".
         *
         * Keyed on these two tokens for the reason `creature_specifiers` spells out: the
         * battlefield is the only zone an enchantment can be in [CR 110.1], so the generic
         * `<preposition> <zone>` specifier must not lift here. */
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
            ] => ParserNode::EnchantmentSpecifier { specifier } => {
                Ok(ParserNode::EnchantmentSpecifier {
                    specifier: object::specified_object::EnchantmentSpecifier::Zone(object::specified_object::ZoneSpecifier {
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

    /* "<choice specifier>" is an enchantment specifier: "an enchantment of their choice" */
    let choice_specifiers = vec![rule! {
        [
            ParserNode::ChoiceSpecifier { specifier },
        ] => ParserNode::EnchantmentSpecifier { specifier } => {
            Ok(ParserNode::EnchantmentSpecifier {
                specifier: object::specified_object::EnchantmentSpecifier::Choice(specifier.clone()),
            })
        }
    }];

    let merging_specifiers = vec![
        /* "<enchantment specifier>" on its own can make a enchantment specifiers node */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::EnchantmentSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::EnchantmentSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::EnchantmentSpecifier { specifier }] => Ok(ParserNode::EnchantmentSpecifiers {
                    specifiers: object::specified_object::Specifiers::Single(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<enchantment specifiers> <enchantment specifier>" -> and list, one factor longer
         * (D-243) */
        rule! {
            [
                ParserNode::EnchantmentSpecifiers { specifiers },
                ParserNode::EnchantmentSpecifier { specifier },
            ] => ParserNode::EnchantmentSpecifiers { specifiers } => {
                Ok(ParserNode::EnchantmentSpecifiers {
                    specifiers: specifiers.add_factor_specifier(specifier.clone()),
                })
            }
        },
        /* "<enchantment specifier>, <enchantment specifier>" is the same and list written with the
         * comma oracle text sometimes puts between two factors of one noun phrase, as in
         * "noncreature, nonland enchantments". */
        rule! {
            [
                ParserNode::EnchantmentSpecifier { specifier: s1 },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::EnchantmentSpecifier { specifier: s2 },
            ] => ParserNode::EnchantmentSpecifiers { specifiers } => {
                Ok(ParserNode::EnchantmentSpecifiers {
                    specifiers: object::specified_object::Specifiers::And(object::specified_object::SpecifierAndList {
                        specifiers: [s1.clone(), s2.clone()].into_iter().collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: s1.span().merge(&s2.span()),
                    }),
                })
            }
        },
        /* "<enchantment specifier> or <enchantment specifier>" -> or list */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::EnchantmentSpecifier {
                    specifier: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::EnchantmentSpecifier {
                    specifier: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::EnchantmentSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::EnchantmentSpecifier { specifier: s1 },
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or { .. })),
                    ParserNode::EnchantmentSpecifier { specifier: s2 },
                ] => Ok(ParserNode::EnchantmentSpecifiers {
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
        /* "<enchantment specifier> and/or <enchantment specifier>" is the same or list: at the
         * specifier level "and/or" says what "or" says, because a specifier narrows one object
         * rather than picking between objects. See the same rule in `creature_specifiers` for
         * why, and D-147 for the kind level above it. */
        rule! {
            [
                ParserNode::EnchantmentSpecifier { specifier: s1 },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::AndOr {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_or_span,
                })),
                ParserNode::EnchantmentSpecifier { specifier: s2 },
            ] => ParserNode::EnchantmentSpecifiers { specifiers } => {
                Ok(ParserNode::EnchantmentSpecifiers {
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
                ParserNode::EnchantmentSpecifiers {
                    specifiers: Default::default(),
                }
                .id(),
            ),
            merged: ParserNode::EnchantmentSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match nodes.last() {
                Some(ParserNode::EnchantmentSpecifiers { specifiers }) => Ok(ParserNode::EnchantmentSpecifiers {
                    specifiers: specifiers.clone(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    /* "<specifiers> that are <specifiers>" conjoins the clause with the postfix specifiers already
     * written on the same noun, as in "enchantments you control that are white". See
     * `super::relative_clause::lhs_after_specifiers`. */
    let trailing_relative_clause_specifiers = super::relative_clause::openers()
        .map(|opener| ParserRule {
            expanded: super::relative_clause::lhs_after_specifiers(
                opener,
                ParserNode::EnchantmentSpecifiers {
                    specifiers: Default::default(),
                }
                .id(),
            ),
            merged: ParserNode::EnchantmentSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match (nodes.first(), nodes.last()) {
                (
                    Some(ParserNode::EnchantmentSpecifiers { specifiers: leading }),
                    Some(ParserNode::EnchantmentSpecifiers { specifiers: trailing }),
                ) => Ok(ParserNode::EnchantmentSpecifiers {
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
