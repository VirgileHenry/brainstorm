use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object;
use boseiju_tree::ability_tree::quantifier::Quantifier;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Builds the "one among" reference of "<creature> or <creature>".
///
/// The rule is binary, so "<a> or <b> or <c>" nests to the left: when the left
/// hand side already is a one among reference, its alternatives are spliced in
/// instead of nested, so that every alternative of a single enumeration ends up
/// as a sibling of the others.
fn one_among_creatures<Q>(left: &object::Creature<Q>, right: &object::Creature<Q>) -> Result<object::Creature<Q>, &'static str>
where
    Q: Quantifier,
{
    const TOO_MANY: &str = "Too many alternatives for a single one among reference";

    let mut references = boseiju_tree::HeapArrayVec::new();
    match left {
        object::Creature::OneAmong(alternatives) => {
            for alternative in alternatives.references.iter() {
                references.try_push(alternative.clone()).map_err(|_| TOO_MANY)?;
            }
        }
        left => references.try_push(left.clone()).map_err(|_| TOO_MANY)?,
    }
    references.try_push(right.clone()).map_err(|_| TOO_MANY)?;

    Ok(object::Creature::OneAmong(object::OneAmong {
        references,
        #[cfg(feature = "spanned_tree")]
        span: left.span().merge(&right.span()),
    }))
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<active creature> or <active creature>" is one among those creatures */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CreatureActive {
                    creature: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::CreatureActive {
                    creature: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::CreatureActive {
                creature: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CreatureActive { creature: left },
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or { .. })),
                    ParserNode::CreatureActive { creature: right },
                ] => Ok(ParserNode::CreatureActive {
                    creature: one_among_creatures(left, right)?,
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive creature> or <passive creature>" is one among those creatures */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CreaturePassive {
                    creature: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::CreaturePassive {
                    creature: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::CreaturePassive {
                creature: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CreaturePassive { creature: left },
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or { .. })),
                    ParserNode::CreaturePassive { creature: right },
                ] => Ok(ParserNode::CreaturePassive {
                    creature: one_among_creatures(left, right)?,
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
}
