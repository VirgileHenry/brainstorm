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
    /* <artifact subtype> is a artifact "subtype" specifier */
    let subtypes_to_specifiers = boseiju_lexer::terminal::ArtifactSubtype::all()
        .map(|subtype| ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::ArtifactSubtype(subtype)).id()]),
            merged: ParserNode::ArtifactSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LexerToken(Token::ArtifactSubtype(subtype))] => Ok(ParserNode::ArtifactSpecifier {
                    specifier: object::specified_object::ArtifactSpecifier::Subtype(
                        object::specified_object::ArtifactSubtypeSpecifier {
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
        ] => ParserNode::ArtifactSpecifier { specifier } => {
            Ok(ParserNode::ArtifactSpecifier {
                specifier: object::specified_object::ArtifactSpecifier::ManaValue(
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
        /* "<control specifier>" is a artifact specifier */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::ControlSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::ArtifactSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::ControlSpecifier { specifier }] => Ok(ParserNode::ArtifactSpecifier {
                    specifier: object::specified_object::ArtifactSpecifier::Control(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<color specifier>" is a artifact specifier */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::ColorSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::ArtifactSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::ColorSpecifier { specifier }] => Ok(ParserNode::ArtifactSpecifier {
                    specifier: object::specified_object::ArtifactSpecifier::Color(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<another specifier>" is a artifact specifier */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::AnotherSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::ArtifactSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::AnotherSpecifier { specifier }] => Ok(ParserNode::ArtifactSpecifier {
                    specifier: object::specified_object::ArtifactSpecifier::Another(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "on the battlefield" is an artifact specifier, as in "for each artifact on the
         * battlefield".
         *
         * Keyed on these two tokens for the reason `creature_specifiers` spells out: the
         * battlefield is the only zone an artifact can be in [CR 110.1], so the generic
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
            ] => ParserNode::ArtifactSpecifier { specifier } => {
                Ok(ParserNode::ArtifactSpecifier {
                    specifier: object::specified_object::ArtifactSpecifier::Zone(object::specified_object::ZoneSpecifier {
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

    /* "<choice specifier>" is an artifact specifier: "an artifact of their choice" */
    let choice_specifiers = vec![rule! {
        [
            ParserNode::ChoiceSpecifier { specifier },
        ] => ParserNode::ArtifactSpecifier { specifier } => {
            Ok(ParserNode::ArtifactSpecifier {
                specifier: object::specified_object::ArtifactSpecifier::Choice(specifier.clone()),
            })
        }
    }];

    let merging_specifiers = vec![
        /* "<artifact specifier>" on its own can make a artifact specifiers node */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::ArtifactSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::ArtifactSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::ArtifactSpecifier { specifier }] => Ok(ParserNode::ArtifactSpecifiers {
                    specifiers: object::specified_object::Specifiers::Single(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<artifact specifiers> <artifact specifier>" -> and list, one factor longer (D-243) */
        rule! {
            [
                ParserNode::ArtifactSpecifiers { specifiers },
                ParserNode::ArtifactSpecifier { specifier },
            ] => ParserNode::ArtifactSpecifiers { specifiers } => {
                Ok(ParserNode::ArtifactSpecifiers {
                    specifiers: specifiers.add_factor_specifier(specifier.clone()),
                })
            }
        },
        /* "<artifact specifier>, <artifact specifier>" is the same and list written with the
         * comma oracle text sometimes puts between two factors of one noun phrase: "each
         * noncreature, non-equipment artifact" says exactly what the juxtaposed form says. */
        rule! {
            [
                ParserNode::ArtifactSpecifier { specifier: s1 },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::ArtifactSpecifier { specifier: s2 },
            ] => ParserNode::ArtifactSpecifiers { specifiers } => {
                Ok(ParserNode::ArtifactSpecifiers {
                    specifiers: object::specified_object::Specifiers::And(object::specified_object::SpecifierAndList {
                        specifiers: [s1.clone(), s2.clone()].into_iter().collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: s1.span().merge(&s2.span()),
                    }),
                })
            }
        },
        /* "<artifact specifier> or <artifact specifier>" -> or list */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::ArtifactSpecifier {
                    specifier: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::ArtifactSpecifier {
                    specifier: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::ArtifactSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::ArtifactSpecifier { specifier: s1 },
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or { .. })),
                    ParserNode::ArtifactSpecifier { specifier: s2 },
                ] => Ok(ParserNode::ArtifactSpecifiers {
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
        /* "<artifact specifier> and/or <artifact specifier>" is the same or list: at the
         * specifier level "and/or" says what "or" says, because a specifier narrows one object
         * rather than picking between objects. See the same rule in `creature_specifiers` for
         * why, and D-147 for the kind level above it. */
        rule! {
            [
                ParserNode::ArtifactSpecifier { specifier: s1 },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::AndOr {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_or_span,
                })),
                ParserNode::ArtifactSpecifier { specifier: s2 },
            ] => ParserNode::ArtifactSpecifiers { specifiers } => {
                Ok(ParserNode::ArtifactSpecifiers {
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
                ParserNode::ArtifactSpecifiers {
                    specifiers: Default::default(),
                }
                .id(),
            ),
            merged: ParserNode::ArtifactSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match nodes.last() {
                Some(ParserNode::ArtifactSpecifiers { specifiers }) => Ok(ParserNode::ArtifactSpecifiers {
                    specifiers: specifiers.clone(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    /* "<specifiers> that are <specifiers>" conjoins the clause with the postfix specifiers already
     * written on the same noun, as in "artifacts you control that are enchanted". See
     * `super::relative_clause::lhs_after_specifiers`. */
    let trailing_relative_clause_specifiers = super::relative_clause::openers()
        .map(|opener| ParserRule {
            expanded: super::relative_clause::lhs_after_specifiers(
                opener,
                ParserNode::ArtifactSpecifiers {
                    specifiers: Default::default(),
                }
                .id(),
            ),
            merged: ParserNode::ArtifactSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match (nodes.first(), nodes.last()) {
                (
                    Some(ParserNode::ArtifactSpecifiers { specifiers: leading }),
                    Some(ParserNode::ArtifactSpecifiers { specifiers: trailing }),
                ) => Ok(ParserNode::ArtifactSpecifiers {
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
