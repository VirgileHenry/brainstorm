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

/// Joins two permanent kinds into one "one among" alternative, flattening a list that is
/// already open on the left.
///
/// Oracle text writes a disjunction of more than two kinds as a comma list closed by "or" --
/// "destroy target artifact, enchantment, or land." -- and reads left to right, so the
/// alternatives arrive one at a time with the accumulated list on the left. Appending to that
/// list rather than nesting a new one inside it keeps "artifact, enchantment, or land" a flat
/// three-way choice, which is what [`object::OneAmong::references`] is a list for. This is the
/// same helper `rules/object/creature/one_among.rs` applies to creature references, down to the
/// overflow error: twelve alternatives is [`boseiju_tree::MAX_CHILDREN_PER_NODE`].
fn one_among_permanent_kinds(
    left: &object::kind::PermanentKind,
    right: &object::kind::PermanentKind,
) -> Result<object::kind::PermanentKind, &'static str> {
    const TOO_MANY: &str = "Too many alternatives for a single one among reference";

    let mut references = boseiju_tree::HeapArrayVec::new();
    match left {
        object::kind::PermanentKind::OneAmong(alternatives) => {
            for alternative in alternatives.references.iter() {
                references.try_push(alternative.clone()).map_err(|_| TOO_MANY)?;
            }
        }
        left => references.try_push(left.clone()).map_err(|_| TOO_MANY)?,
    }
    references.try_push(right.clone()).map_err(|_| TOO_MANY)?;

    Ok(object::kind::PermanentKind::OneAmong(object::OneAmong {
        references,
        #[cfg(feature = "spanned_tree")]
        span: left.span().merge(&right.span()),
    }))
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "permanent" is the default permanent kind */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Permanent {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id()]),
            merged: ParserNode::PermanentKind {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Permanent {
                        #[cfg(feature = "spanned_tree")]
                        span,
                    })),
                ] => Ok(ParserNode::PermanentKind {
                    permanent: object::kind::PermanentKind::Permanent {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<specified artifact>" can be used as a permanent kind */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedArtifact {
                artifact: Default::default(),
            }
            .id()]),
            merged: ParserNode::PermanentKind {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedArtifact { artifact }] => Ok(ParserNode::PermanentKind {
                    permanent: object::kind::PermanentKind::Artifact(artifact.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<specified creature>" can be used as a permanent kind */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedCreature {
                creature: Default::default(),
            }
            .id()]),
            merged: ParserNode::PermanentKind {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedCreature { creature }] => Ok(ParserNode::PermanentKind {
                    permanent: object::kind::PermanentKind::Creature(creature.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<specified enchantment>" can be used as a permanent kind */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedEnchantment {
                enchantment: Default::default(),
            }
            .id()]),
            merged: ParserNode::PermanentKind {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedEnchantment { enchantment }] => Ok(ParserNode::PermanentKind {
                    permanent: object::kind::PermanentKind::Enchantment(enchantment.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<specified land>" can be used as a permanent kind */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedLand {
                land: Default::default(),
            }
            .id()]),
            merged: ParserNode::PermanentKind {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedLand { land }] => Ok(ParserNode::PermanentKind {
                    permanent: object::kind::PermanentKind::Land(land.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<specified planeswalker>" can be used as a permanent kind */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedPlaneswalker {
                planeswalker: Default::default(),
            }
            .id()]),
            merged: ParserNode::PermanentKind {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedPlaneswalker { planeswalker }] => Ok(ParserNode::PermanentKind {
                    permanent: object::kind::PermanentKind::Planeswalker(planeswalker.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<permanent kind> or <permanent kind>" makes a one among kind */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PermanentKind {
                    permanent: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::PermanentKind {
                    permanent: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::PermanentKind {
                permanent: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PermanentKind { permanent: c1 },
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or { .. })),
                    ParserNode::PermanentKind { permanent: c2 },
                ] => Ok(ParserNode::PermanentKind {
                    permanent: one_among_permanent_kinds(c1, c2)?,
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<permanent kind>, <permanent kind>" is the same one among kind written with the comma
         * oracle text separates the alternatives of a longer list with: "destroy target artifact,
         * enchantment, or land." is the "or" rule above over a list of three. */
        rule! {
            [
                ParserNode::PermanentKind { permanent: c1 },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::PermanentKind { permanent: c2 },
            ] => ParserNode::PermanentKind { permanent } => {
                Ok(ParserNode::PermanentKind {
                    permanent: one_among_permanent_kinds(c1, c2)?,
                })
            }
        },
        /* "<permanent kind>, or <permanent kind>" closes that list: oracle text keeps the serial
         * comma, so the last alternative of a three-way choice is written ", or land" and the
         * comma there is glue on the conjunction rather than a separator of its own. */
        rule! {
            [
                ParserNode::PermanentKind { permanent: c1 },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: _or_span,
                })),
                ParserNode::PermanentKind { permanent: c2 },
            ] => ParserNode::PermanentKind { permanent } => {
                Ok(ParserNode::PermanentKind {
                    permanent: one_among_permanent_kinds(c1, c2)?,
                })
            }
        },
    ]
    .into_iter()
}
