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

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<card kind>" makes a specified card  */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::CardKind {
                card: Default::default(),
            }
            .id()]),
            merged: ParserNode::SpecifiedCard {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::CardKind { card }] => Ok(ParserNode::SpecifiedCard {
                    card: object::specified_object::SpecifiedCard {
                        kind: card.clone(),
                        specifiers: None,
                        #[cfg(feature = "spanned_tree")]
                        span: card.span(),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<card kind> card" makes a specified card  */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CardKind {
                    card: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
            ]),
            merged: ParserNode::SpecifiedCard {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CardKind { card },
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                        #[cfg(feature = "spanned_tree")]
                            span: end_span,
                    })),
                ] => Ok(ParserNode::SpecifiedCard {
                    card: object::specified_object::SpecifiedCard {
                        kind: card.clone(),
                        specifiers: None,
                        #[cfg(feature = "spanned_tree")]
                        span: card.span().merge(end_span),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<card kind> <card specifiers>" makes a specified card, for the kinds that carry their
         * own noun: "a card from your graveyard", "a creature from your graveyard" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CardKind {
                    card: Default::default(),
                }
                .id(),
                ParserNode::CardSpecifiers {
                    specifiers: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::SpecifiedCard {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::CardKind { card }, ParserNode::CardSpecifiers { specifiers }] => Ok(ParserNode::SpecifiedCard {
                    card: object::specified_object::SpecifiedCard {
                        kind: card.clone(),
                        specifiers: Some(specifiers.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: card.span().merge(&specifiers.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<card kind> card <card specifiers>" makes a specified card, for the kinds that spell
         * the card marker: "a creature card from your graveyard" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CardKind {
                    card: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::CardSpecifiers {
                    specifiers: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::SpecifiedCard {
                card: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::CardKind { card },
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card { .. })),
                    ParserNode::CardSpecifiers { specifiers },
                ] => Ok(ParserNode::SpecifiedCard {
                    card: object::specified_object::SpecifiedCard {
                        kind: card.clone(),
                        specifiers: Some(specifiers.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: card.span().merge(&specifiers.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<card specifiers> <card kind>" makes a specified card: the specifiers can also be
         * written *before* the noun, as in "a green card" or "a nonland card" */
        rule! {
            [
                ParserNode::CardSpecifiers { specifiers },
                ParserNode::CardKind { card },
            ] => ParserNode::SpecifiedCard { card } => {
                Ok(ParserNode::SpecifiedCard {
                    card: object::specified_object::SpecifiedCard {
                        kind: card.clone(),
                        specifiers: Some(specifiers.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: specifiers.span().merge(&card.span()),
                    },
                })
            }
        },
        /* "<card specifiers> <card kind> <card specifiers>" makes a specified card, with the two
         * sides of the noun conjoined: "a green card from your graveyard" */
        rule! {
            [
                ParserNode::CardSpecifiers { specifiers: before },
                ParserNode::CardKind { card },
                ParserNode::CardSpecifiers { specifiers: after },
            ] => ParserNode::SpecifiedCard { card } => {
                Ok(ParserNode::SpecifiedCard {
                    card: object::specified_object::SpecifiedCard {
                        kind: card.clone(),
                        specifiers: Some(before.merge_specifiers(after.clone())),
                        #[cfg(feature = "spanned_tree")]
                        span: before.span().merge(&after.span()),
                    },
                })
            }
        },
        /* "<card specifiers> <card kind> card" makes a specified card, for the kinds that spell
         * the card marker: "a green instant card" */
        rule! {
            [
                ParserNode::CardSpecifiers { specifiers },
                ParserNode::CardKind { card },
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::SpecifiedCard { card } => {
                Ok(ParserNode::SpecifiedCard {
                    card: object::specified_object::SpecifiedCard {
                        kind: card.clone(),
                        specifiers: Some(specifiers.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: specifiers.span().merge(end_span),
                    },
                })
            }
        },
        /* "<card specifiers> <card kind> card <card specifiers>" makes a specified card:
         * "a green instant card in your graveyard" */
        rule! {
            [
                ParserNode::CardSpecifiers { specifiers: before },
                ParserNode::CardKind { card },
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: _marker_span,
                })),
                ParserNode::CardSpecifiers { specifiers: after },
            ] => ParserNode::SpecifiedCard { card } => {
                Ok(ParserNode::SpecifiedCard {
                    card: object::specified_object::SpecifiedCard {
                        kind: card.clone(),
                        specifiers: Some(before.merge_specifiers(after.clone())),
                        #[cfg(feature = "spanned_tree")]
                        span: before.span().merge(&after.span()),
                    },
                })
            }
        },
    ]
    .into_iter()
}
