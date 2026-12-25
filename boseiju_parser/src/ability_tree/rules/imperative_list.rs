use super::ParserRule;
use super::ParserRuleDeclarationLocation;
use crate::ParserNode;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Copies an imperative list and appends one more imperative to it.
///
/// Used by the left recursive joining rules. An imperative list cannot hold more
/// imperatives than a node can hold children, so an over long chain of clauses is
/// a rule that does not apply rather than a panic.
fn append_imperative(
    list: &boseiju_tree::ability_tree::imperative_list::ImperativeList,
    imperative: &boseiju_tree::ability_tree::imperative::Imperative,
) -> Result<boseiju_tree::ability_tree::imperative_list::ImperativeList, &'static str> {
    let mut imperatives = list.imperatives.clone();
    imperatives
        .try_push(imperative.clone())
        .map_err(|_| "Too many imperatives in a single imperative list")?;

    Ok(boseiju_tree::ability_tree::imperative_list::ImperativeList {
        imperatives,
        #[cfg(feature = "spanned_tree")]
        span: list.span().merge(&imperative.span()),
    })
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* All imperatives without an explicit executing player, so the owner of the effect is the executing player */
    let imperative_lists = vec![
        /* An imperative on its own can make a imperative list */
        ParserRule {
            expanded: super::RuleLhs::new(&[ParserNode::Imperative {
                imperative: Default::default(),
            }
            .id()]),
            merged: ParserNode::ImperativeList {
                imperatives: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::Imperative { imperative }] => Ok(ParserNode::ImperativeList {
                    imperatives: boseiju_tree::ability_tree::imperative_list::ImperativeList {
                        imperatives: {
                            let mut imperatives = boseiju_tree::HeapArrayVec::new();
                            imperatives.push(imperative.clone());
                            imperatives
                        },
                        #[cfg(feature = "spanned_tree")]
                        span: imperative.span(),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<imperative> and <imperative>" can make an imperative list */
        ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::Imperative {
                    imperative: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Imperative {
                    imperative: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::ImperativeList {
                imperatives: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::Imperative { imperative: imp1 },
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And { .. })),
                    ParserNode::Imperative { imperative: imp2 },
                ] => Ok(ParserNode::ImperativeList {
                    imperatives: boseiju_tree::ability_tree::imperative_list::ImperativeList {
                        imperatives: {
                            let mut imperatives = boseiju_tree::HeapArrayVec::new();
                            imperatives.push(imp1.clone());
                            imperatives.push(imp2.clone());
                            imperatives
                        },
                        #[cfg(feature = "spanned_tree")]
                        span: imp1.span().merge(&imp2.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<imperative list>, <imperative>" extends an imperative list with one more clause.
         * The corpus chains clauses with bare commas as freely as with "then"
         * ("search your library for a card, reveal it, then shuffle."), so the
         * comma joiners are written as left recursion over the list rather than
         * one rule per clause count. */
        ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::ImperativeList {
                    imperatives: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Imperative {
                    imperative: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::ImperativeList {
                imperatives: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::ImperativeList { imperatives: list },
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma { .. })),
                    ParserNode::Imperative { imperative },
                ] => Ok(ParserNode::ImperativeList {
                    imperatives: append_imperative(list, imperative)?,
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<imperative list>, then <imperative>" extends an imperative list with a
         * clause that happens after the ones before it */
        ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::ImperativeList {
                    imperatives: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Then {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Imperative {
                    imperative: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::ImperativeList {
                imperatives: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::ImperativeList { imperatives: list },
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma { .. })),
                    ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Then { .. })),
                    ParserNode::Imperative { imperative },
                ] => Ok(ParserNode::ImperativeList {
                    imperatives: append_imperative(list, imperative)?,
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<imperative>. then <imperative>" can make an imperative list */
        ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::Imperative {
                    imperative: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Dot {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Then {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Imperative {
                    imperative: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::ImperativeList {
                imperatives: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::Imperative { imperative: imp1 },
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Dot { .. })),
                    ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Then { .. })),
                    ParserNode::Imperative { imperative: imp2 },
                ] => Ok(ParserNode::ImperativeList {
                    imperatives: boseiju_tree::ability_tree::imperative_list::ImperativeList {
                        imperatives: {
                            let mut imperatives = boseiju_tree::HeapArrayVec::new();
                            imperatives.push(imp1.clone());
                            imperatives.push(imp2.clone());
                            imperatives
                        },
                        #[cfg(feature = "spanned_tree")]
                        span: imp1.span().merge(&imp2.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<imperative>. <imperative>" can make an imperative list */
        ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::Imperative {
                    imperative: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Dot {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Imperative {
                    imperative: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::ImperativeList {
                imperatives: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::Imperative { imperative: imp1 },
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Dot { .. })),
                    ParserNode::Imperative { imperative: imp2 },
                ] => Ok(ParserNode::ImperativeList {
                    imperatives: boseiju_tree::ability_tree::imperative_list::ImperativeList {
                        imperatives: {
                            let mut imperatives = boseiju_tree::HeapArrayVec::new();
                            imperatives.push(imp1.clone());
                            imperatives.push(imp2.clone());
                            imperatives
                        },
                        #[cfg(feature = "spanned_tree")]
                        span: imp1.span().merge(&imp2.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<imperative>. <imperative>. <imperative>" can make an imperative list */
        ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::Imperative {
                    imperative: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Dot {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Imperative {
                    imperative: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Dot {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Imperative {
                    imperative: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::ImperativeList {
                imperatives: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::Imperative { imperative: imp1 },
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Dot { .. })),
                    ParserNode::Imperative { imperative: imp2 },
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Dot { .. })),
                    ParserNode::Imperative { imperative: imp3 },
                ] => Ok(ParserNode::ImperativeList {
                    imperatives: boseiju_tree::ability_tree::imperative_list::ImperativeList {
                        imperatives: {
                            let mut imperatives = boseiju_tree::HeapArrayVec::new();
                            imperatives.push(imp1.clone());
                            imperatives.push(imp2.clone());
                            imperatives.push(imp3.clone());
                            imperatives
                        },
                        #[cfg(feature = "spanned_tree")]
                        span: imp1.span().merge(&imp3.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ];

    [imperative_lists].into_iter().flatten()
}
