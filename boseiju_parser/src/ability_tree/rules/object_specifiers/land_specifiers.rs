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
    /* <land subtype> is a land subtype specifier */
    let subtypes_to_specifiers = boseiju_lexer::terminal::LandSubtype::all()
        .map(|subtype| ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::LandSubtype(subtype)).id()]),
            merged: ParserNode::LandSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LexerToken(Token::LandSubtype(subtype))] => Ok(ParserNode::LandSpecifier {
                    specifier: object::specified_object::LandSpecifier::Subtype(object::specified_object::LandSubtypeSpecifier {
                        subtype: *subtype,
                        #[cfg(feature = "spanned_tree")]
                        span: subtype.span(),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    let common_specifiers = vec![
        /* "<control specifier>" is a land specifier */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::ControlSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::LandSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::ControlSpecifier { specifier }] => Ok(ParserNode::LandSpecifier {
                    specifier: object::specified_object::LandSpecifier::Control(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "on the battlefield" is a land specifier, as in "for each Forest on the battlefield".
         *
         * Keyed on these two tokens for the reason `creature_specifiers` spells out: the
         * battlefield is the only zone a land can be in [CR 110.1], so the generic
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
            ] => ParserNode::LandSpecifier { specifier } => {
                Ok(ParserNode::LandSpecifier {
                    specifier: object::specified_object::LandSpecifier::Zone(object::specified_object::ZoneSpecifier {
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

    /* "<choice specifier>" is a land specifier: "a land of their choice" */
    let choice_specifiers = vec![rule! {
        [
            ParserNode::ChoiceSpecifier { specifier },
        ] => ParserNode::LandSpecifier { specifier } => {
            Ok(ParserNode::LandSpecifier {
                specifier: object::specified_object::LandSpecifier::Choice(specifier.clone()),
            })
        }
    }];

    let merging_specifiers = vec![
        /* "<land specifier>" on its own can make a land specifiers node */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LandSpecifier {
                specifier: Default::default(),
            }
            .id()]),
            merged: ParserNode::LandSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LandSpecifier { specifier }] => Ok(ParserNode::LandSpecifiers {
                    specifiers: object::specified_object::Specifiers::Single(specifier.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<land specifiers> <land specifier>" -> and list, one factor longer (D-243) */
        rule! {
            [
                ParserNode::LandSpecifiers { specifiers },
                ParserNode::LandSpecifier { specifier },
            ] => ParserNode::LandSpecifiers { specifiers } => {
                Ok(ParserNode::LandSpecifiers {
                    specifiers: specifiers.add_factor_specifier(specifier.clone()),
                })
            }
        },
        /* "<land specifier>, <land specifier>" is the same and list written with the comma oracle
         * text sometimes puts between two factors of one noun phrase, as in "nonbasic, nonsnow
         * lands". */
        rule! {
            [
                ParserNode::LandSpecifier { specifier: s1 },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::LandSpecifier { specifier: s2 },
            ] => ParserNode::LandSpecifiers { specifiers } => {
                Ok(ParserNode::LandSpecifiers {
                    specifiers: object::specified_object::Specifiers::And(object::specified_object::SpecifierAndList {
                        specifiers: [s1.clone(), s2.clone()].into_iter().collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: s1.span().merge(&s2.span()),
                    }),
                })
            }
        },
        /* "<land specifier> or <land specifier>" -> or list */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LandSpecifier {
                    specifier: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LandSpecifier {
                    specifier: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::LandSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LandSpecifier { specifier: s1 },
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or { .. })),
                    ParserNode::LandSpecifier { specifier: s2 },
                ] => Ok(ParserNode::LandSpecifiers {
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
        /* "<land specifier> and/or <land specifier>" is the same or list: at the specifier level
         * "and/or" says what "or" says, because a specifier narrows one object rather than
         * picking between objects. See the same rule in `creature_specifiers` for why, and D-147
         * for the kind level above it. */
        rule! {
            [
                ParserNode::LandSpecifier { specifier: s1 },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::AndOr {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_or_span,
                })),
                ParserNode::LandSpecifier { specifier: s2 },
            ] => ParserNode::LandSpecifiers { specifiers } => {
                Ok(ParserNode::LandSpecifiers {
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
                ParserNode::LandSpecifiers {
                    specifiers: Default::default(),
                }
                .id(),
            ),
            merged: ParserNode::LandSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match nodes.last() {
                Some(ParserNode::LandSpecifiers { specifiers }) => Ok(ParserNode::LandSpecifiers {
                    specifiers: specifiers.clone(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    /* "<specifiers> that are <specifiers>" conjoins the clause with the postfix specifiers already
     * written on the same noun, as in "lands you control that are untapped". See
     * `super::relative_clause::lhs_after_specifiers`. */
    let trailing_relative_clause_specifiers = super::relative_clause::openers()
        .map(|opener| ParserRule {
            expanded: super::relative_clause::lhs_after_specifiers(
                opener,
                ParserNode::LandSpecifiers {
                    specifiers: Default::default(),
                }
                .id(),
            ),
            merged: ParserNode::LandSpecifiers {
                specifiers: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match (nodes.first(), nodes.last()) {
                (
                    Some(ParserNode::LandSpecifiers { specifiers: leading }),
                    Some(ParserNode::LandSpecifiers { specifiers: trailing }),
                ) => Ok(ParserNode::LandSpecifiers {
                    specifiers: leading.merge_specifiers(trailing.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    [
        subtypes_to_specifiers,
        common_specifiers,
        choice_specifiers,
        merging_specifiers,
        relative_clause_specifiers,
        trailing_relative_clause_specifiers,
    ]
    .into_iter()
    .flatten()
}
