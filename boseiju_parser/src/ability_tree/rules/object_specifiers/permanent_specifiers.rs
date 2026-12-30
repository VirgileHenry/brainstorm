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
        ] => ParserNode::PermanentSpecifier { specifier } => {
            Ok(ParserNode::PermanentSpecifier {
                specifier: object::specified_object::PermanentSpecifier::ManaValue(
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
        /* "<control specifier>" is a permanent specifier */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::ControlSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::PermanentSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::ControlSpecifier { specifier }] => Ok(ParserNode::PermanentSpecifier {
                    specifier: boseiju_tree::ability_tree::object::specified_object::PermanentSpecifier::Control(
                        specifier.clone(),
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<color specifier>" is a permanent specifier */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::ColorSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::PermanentSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::ColorSpecifier { specifier }] => Ok(ParserNode::PermanentSpecifier {
                    specifier: boseiju_tree::ability_tree::object::specified_object::PermanentSpecifier::Color(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<another specifier>" is a permanent specifier, as in "other permanents you control".
         *
         * The artifact, creature, enchantment and land specifier families all lift the
         * specifier this way; the permanent family was the one that did not, which is what
         * "other permanents you control have hexproof." died on. */
        rule! {
            [
                ParserNode::AnotherSpecifier { specifier },
            ] => ParserNode::PermanentSpecifier { specifier } => {
                Ok(ParserNode::PermanentSpecifier {
                    specifier: object::specified_object::PermanentSpecifier::Another(specifier.clone()),
                })
            }
        },
        /* "on the battlefield" is a permanent specifier, as in "for each permanent on the
         * battlefield".
         *
         * Keyed on these two tokens for the reason `creature_specifiers` spells out: the
         * battlefield is the only zone a permanent can be in [CR 110.1] — an object in any other
         * zone is a card, not a permanent — so the generic `<preposition> <zone>` specifier must
         * not lift here. */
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
            ] => ParserNode::PermanentSpecifier { specifier } => {
                Ok(ParserNode::PermanentSpecifier {
                    specifier: object::specified_object::PermanentSpecifier::Zone(object::specified_object::ZoneSpecifier {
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

    /* "<choice specifier>" is a permanent specifier: "a permanent of their choice" */
    let choice_specifiers = vec![rule! {
        [
            ParserNode::ChoiceSpecifier { specifier },
        ] => ParserNode::PermanentSpecifier { specifier } => {
            Ok(ParserNode::PermanentSpecifier {
                specifier: object::specified_object::PermanentSpecifier::Choice(specifier.clone()),
            })
        }
    }];

    let merging_specifiers = vec![
        /* "<permanent specifier>" on its own can make a permanent specifiers node */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::PermanentSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::PermanentSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::PermanentSpecifier { specifier }] => Ok(ParserNode::PermanentSpecifiers {
                    specifiers: object::specified_object::Specifiers::Single(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<permanent specifiers> <permanent specifier>" -> and list, one factor longer.
         *
         * Written left recursively rather than as the pair of singles it replaces, because the
         * factors of one noun phrase are not limited to two -- "nonblack nonartifact nonland
         * permanent" -- and because the left side may already be a *disjunction*: "blue or black
         * noncreature permanent" is each alternative of the or-list taken together with
         * "noncreature", which is exactly the distribution `Specifiers::add_factor_specifier`
         * performs. The pair of two singles is still derivable, through the lift rule above, and
         * still gives the same two-element and-list. See D-243. */
        rule! {
            [
                ParserNode::PermanentSpecifiers { specifiers },
                ParserNode::PermanentSpecifier { specifier },
            ] => ParserNode::PermanentSpecifiers { specifiers } => {
                Ok(ParserNode::PermanentSpecifiers {
                    specifiers: specifiers.add_factor_specifier(specifier.clone()),
                })
            }
        },
        /* "<permanent specifier>, <permanent specifier>" is the same and list written with the
         * comma oracle text sometimes puts between two factors of one noun phrase: "return all
         * noncreature, nonland permanents to their owners' hands." says exactly what the
         * juxtaposed "noncreature nonland permanents" says. */
        rule! {
            [
                ParserNode::PermanentSpecifier { specifier: s1 },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::PermanentSpecifier { specifier: s2 },
            ] => ParserNode::PermanentSpecifiers { specifiers } => {
                Ok(ParserNode::PermanentSpecifiers {
                    specifiers: object::specified_object::Specifiers::And(object::specified_object::SpecifierAndList {
                        specifiers: [s1.clone(), s2.clone()].into_iter().collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: s1.span().merge(&s2.span()),
                    }),
                })
            }
        },
        /* "<permanent specifier> or <permanent specifier>" -> or list */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PermanentSpecifier {
                    specifier: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::PermanentSpecifier {
                    specifier: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::PermanentSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PermanentSpecifier { specifier: s1 },
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or { .. })),
                    ParserNode::PermanentSpecifier { specifier: s2 },
                ] => Ok(ParserNode::PermanentSpecifiers {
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
        /* "<permanent specifier> and/or <permanent specifier>" is the same or list: at the
         * specifier level "and/or" says what "or" says, because a specifier narrows one object
         * rather than picking between objects. "you gain 1 life for each black and/or red
         * permanent target opponent controls." See the same rule in `creature_specifiers` for
         * why, and D-147 for the kind level above it. */
        rule! {
            [
                ParserNode::PermanentSpecifier { specifier: s1 },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::AndOr {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_or_span,
                })),
                ParserNode::PermanentSpecifier { specifier: s2 },
            ] => ParserNode::PermanentSpecifiers { specifiers } => {
                Ok(ParserNode::PermanentSpecifiers {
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
                ParserNode::PermanentSpecifiers {
                    specifiers: Default::default(),
                }
                .id(),
            ),
            merged: ParserNode::PermanentSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match nodes.last() {
                Some(ParserNode::PermanentSpecifiers { specifiers }) => Ok(ParserNode::PermanentSpecifiers {
                    specifiers: specifiers.clone(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    /* "<specifiers> that are <specifiers>" conjoins the clause with the postfix specifiers already
     * written on the same noun: "each player sacrifices all permanents they control that are one
     * or more colors." (All Is Dust). See `super::relative_clause::lhs_after_specifiers`. */
    let trailing_relative_clause_specifiers = super::relative_clause::openers()
        .map(|opener| ParserRule {
            expanded: super::relative_clause::lhs_after_specifiers(
                opener,
                ParserNode::PermanentSpecifiers {
                    specifiers: Default::default(),
                }
                .id(),
            ),
            merged: ParserNode::PermanentSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match (nodes.first(), nodes.last()) {
                (
                    Some(ParserNode::PermanentSpecifiers { specifiers: leading }),
                    Some(ParserNode::PermanentSpecifiers { specifiers: trailing }),
                ) => Ok(ParserNode::PermanentSpecifiers {
                    specifiers: leading.merge_specifiers(trailing.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    [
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
