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

/// Builds the "one among" kind of "<damage receiver kind> or <damage receiver kind>".
///
/// The rule is binary, so "<a> or <b> or <c>" nests to the left: when the left
/// hand side already is a one among kind, its alternatives are spliced in
/// instead of nested, so that every alternative of a single enumeration ends up
/// as a sibling of the others.
fn one_among_receiver_kinds(
    left: &object::kind::DamageReceiverKind,
    right: &object::kind::DamageReceiverKind,
) -> Result<object::kind::DamageReceiverKind, &'static str> {
    const TOO_MANY: &str = "Too many alternatives for a single one among reference";

    let mut references = boseiju_tree::HeapArrayVec::new();
    match left {
        object::kind::DamageReceiverKind::OneAmong(alternatives) => {
            for alternative in alternatives.references.iter() {
                references.try_push(alternative.clone()).map_err(|_| TOO_MANY)?;
            }
        }
        left => references.try_push(left.clone()).map_err(|_| TOO_MANY)?,
    }
    references.try_push(right.clone()).map_err(|_| TOO_MANY)?;

    Ok(object::kind::DamageReceiverKind::OneAmong(object::OneAmong {
        references,
        #[cfg(feature = "spanned_tree")]
        span: left.span().merge(&right.span()),
    }))
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<creature kind>" can be used as a damage receiver kind */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedCreature {
                creature: Default::default(),
            }
            .id()]),
            merged: ParserNode::DamageReceiverKind {
                receiver: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedCreature { creature }] => Ok(ParserNode::DamageReceiverKind {
                    receiver: object::kind::DamageReceiverKind::Creature(creature.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<planeswalker kind>" can be used as a damage receiver kind */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpecifiedPlaneswalker {
                planeswalker: Default::default(),
            }
            .id()]),
            merged: ParserNode::DamageReceiverKind {
                receiver: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpecifiedPlaneswalker { planeswalker }] => Ok(ParserNode::DamageReceiverKind {
                    receiver: object::kind::DamageReceiverKind::Planeswalker(planeswalker.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<player specifier>" can be used as a damage receiver kind */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::PlayerActive {
                player: Default::default(),
            }
            .id()]),
            merged: ParserNode::DamageReceiverKind {
                receiver: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::PlayerActive { player }] => Ok(ParserNode::DamageReceiverKind {
                    receiver: object::kind::DamageReceiverKind::Player(player.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<player kind>" can be used as a damage receiver kind: the countless reading of
         * the player noun, which is what lets "target player or planeswalker" share its
         * single quantifier between the two alternatives. */
        rule! {
            [ParserNode::PlayerKind { kind }] => ParserNode::DamageReceiverKind { receiver } => {
                Ok(ParserNode::DamageReceiverKind {
                    receiver: object::kind::DamageReceiverKind::PlayerKind(kind.clone()),
                })
            }
        },
        /* "<damage receiver kind> or <damage receiver kind>" is one among those kinds.
         * The alternatives sit below the quantifier, because "target creature or
         * planeswalker" picks one target among two kinds, not one target per kind. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::DamageReceiverKind {
                    receiver: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::DamageReceiverKind {
                    receiver: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DamageReceiverKind {
                receiver: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::DamageReceiverKind { receiver: left },
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or { .. })),
                    ParserNode::DamageReceiverKind { receiver: right },
                ] => Ok(ParserNode::DamageReceiverKind {
                    receiver: one_among_receiver_kinds(left, right)?,
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<damage receiver kind> and/or <damage receiver kind>" is the same one among kind, for
         * the reason stated on `permanent_kind`'s "and/or" rule. */
        rule! {
            [
                ParserNode::DamageReceiverKind { receiver: left },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::AndOr {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_or_span,
                })),
                ParserNode::DamageReceiverKind { receiver: right },
            ] => ParserNode::DamageReceiverKind { receiver } => {
                Ok(ParserNode::DamageReceiverKind {
                    receiver: one_among_receiver_kinds(left, right)?,
                })
            }
        },
        /* "<damage receiver kind>, and/or <damage receiver kind>" closes a longer such list */
        rule! {
            [
                ParserNode::DamageReceiverKind { receiver: left },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::AndOr {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_or_span,
                })),
                ParserNode::DamageReceiverKind { receiver: right },
            ] => ParserNode::DamageReceiverKind { receiver } => {
                Ok(ParserNode::DamageReceiverKind {
                    receiver: one_among_receiver_kinds(left, right)?,
                })
            }
        },
    ]
    .into_iter()
}
