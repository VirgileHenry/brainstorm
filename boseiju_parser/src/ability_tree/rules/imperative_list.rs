use super::ParserRule;
use super::ParserRuleDeclarationLocation;
use crate::ParserNode;
use boseiju_derive::rule;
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

/* An imperative list joins the clauses *inside* one sentence, with "and", a bare
 * comma or ", then". It deliberately has no dot joiner: a dot ends a sentence,
 * and the clause after it may be a statement of any kind ("you may ...",
 * "if ..., ..."), which an imperative list cannot hold. Sentences are joined one
 * level up instead, in `rules/spell_ability.rs`. Having a dot joiner in both
 * places would give every dot joined card two derivations, which this parser
 * reports as an ambiguity, that is as a failure. */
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
    ];

    /* The closing clause of an enumeration of three or more: Oracle text writes the serial comma,
     * so the last clause of "you draw two cards, lose 2 life, and get {e}{e}." is joined with
     * ", and" where the ones before it took a bare comma. Written as left recursion over the list
     * for the same reason the bare comma joiner is: the enumeration can be any length.
     *
     * No ambiguity against the bare comma joiner above, which needs an imperative immediately
     * after the comma and so cannot swallow the "and". */
    let serial_comma = [
        /* "<imperative list>, and <imperative>" closes an enumeration */
        rule! {
            [
                ParserNode::ImperativeList { imperatives: list },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::Imperative { imperative },
            ] => ParserNode::ImperativeList { imperatives } => {
                Ok(ParserNode::ImperativeList {
                    imperatives: append_imperative(list, imperative)?,
                })
            }
        },
        /* "<imperative list>, and then <imperative>" closes an enumeration whose last clause
         * happens after the ones before it */
        rule! {
            [
                ParserNode::ImperativeList { imperatives: list },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Then {
                    #[cfg(feature = "spanned_tree")]
                    span: _then_span,
                })),
                ParserNode::Imperative { imperative },
            ] => ParserNode::ImperativeList { imperatives } => {
                Ok(ParserNode::ImperativeList {
                    imperatives: append_imperative(list, imperative)?,
                })
            }
        },
    ];

    [imperative_lists].into_iter().flatten().chain(serial_comma)
}
