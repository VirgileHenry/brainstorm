use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<cost>: <spell ability>" makes an activated ability */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::Cost {
                    cost: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Colons {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::SpellAbility {
                    ability: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::WrittenAbility {
                ability: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::Cost { cost },
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Colons { .. })),
                    ParserNode::SpellAbility { ability },
                ] => Ok(ParserNode::WrittenAbility {
                    ability: boseiju_tree::ability_tree::ability::WrittenAbility::Activated(
                        boseiju_tree::ability_tree::ability::activated::ActivatedAbility {
                            effect: ability.clone(),
                            cost: cost.clone(),
                            restriction: None,
                            #[cfg(feature = "spanned_tree")]
                            span: cost.span().merge(&ability.span),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "<cost>: <spell ability>. <activation restriction>" is the same activated ability
         * carrying its activation instruction (CR 113.3b).
         *
         * The restriction is taken here, together with the cost and the effect, rather than
         * bolted onto a finished written ability: a written ability is an enum whose id says
         * nothing about which variant it holds, so a rule reading "<written ability>.
         * <activation restriction>" would match a triggered or static ability too and could
         * only reject it from its reduction -- which fails the whole card. */
        rule! {
            [
                ParserNode::Cost { cost },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Colons {
                    #[cfg(feature = "spanned_tree")]
                    span: _colons_span,
                })),
                ParserNode::SpellAbility { ability },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Dot {
                    #[cfg(feature = "spanned_tree")]
                    span: _dot_span,
                })),
                ParserNode::ActivationRestriction { restriction },
            ] => ParserNode::WrittenAbility { ability } => {
                Ok(ParserNode::WrittenAbility {
                    ability: boseiju_tree::ability_tree::ability::WrittenAbility::Activated(
                        boseiju_tree::ability_tree::ability::activated::ActivatedAbility {
                            effect: ability.clone(),
                            cost: cost.clone(),
                            restriction: Some(restriction.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: cost.span().merge(&restriction.span()),
                        },
                    ),
                })
            }
        },
    ]
    .into_iter()
}
