use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Copies a spell ability and appends one more statement to its effects.
///
/// Used by the left recursive sentence joining rules. A spell ability cannot hold
/// more statements than a node can hold children, so an over long chain of
/// sentences is a rule that does not apply rather than a panic.
fn append_statement(
    ability: &boseiju_tree::ability_tree::ability::spell::SpellAbility,
    statement: &boseiju_tree::ability_tree::statement::Statement,
) -> Result<boseiju_tree::ability_tree::ability::spell::SpellAbility, &'static str> {
    let mut effects = ability.effects.clone();
    effects
        .try_push(statement.clone())
        .map_err(|_| "Too many statements in a single spell ability")?;

    Ok(boseiju_tree::ability_tree::ability::spell::SpellAbility {
        effects,
        #[cfg(feature = "spanned_tree")]
        span: ability.span().merge(&statement.span()),
    })
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<statement>" is a spell ability */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[ParserNode::Statement {
                statement: Default::default(),
            }
            .id()]),
            merged: ParserNode::SpellAbility {
                ability: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::Statement { statement }] => Ok(ParserNode::SpellAbility {
                    ability: {
                        let mut statements = boseiju_tree::HeapArrayVec::new();
                        statements.push(statement.clone());
                        boseiju_tree::ability_tree::ability::spell::SpellAbility {
                            effects: statements,
                            #[cfg(feature = "spanned_tree")]
                            span: statement.span(),
                        }
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "<spell ability>. <statement>" continues a spell ability with one more sentence.
         * A sentence boundary joins whole statements, not imperatives: the clause
         * after the dot may be of any statement kind ("... . you may draw a card.",
         * "... . if you control a creature, draw a card."), which an imperative list
         * cannot hold. Written as left recursion over the spell ability so that any
         * number of sentences chains, and so that a sentence boundary has exactly one
         * derivation. */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::SpellAbility {
                    ability: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Dot {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Statement {
                    statement: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::SpellAbility {
                ability: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::SpellAbility { ability },
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Dot { .. })),
                    ParserNode::Statement { statement },
                ] => Ok(ParserNode::SpellAbility {
                    ability: append_statement(ability, statement)?,
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "<spell ability>. then <statement>" continues a spell ability with a sentence
         * that happens after the ones before it */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::SpellAbility {
                    ability: Default::default(),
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
                ParserNode::Statement {
                    statement: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::SpellAbility {
                ability: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::SpellAbility { ability },
                    ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Dot { .. })),
                    ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Then { .. })),
                    ParserNode::Statement { statement },
                ] => Ok(ParserNode::SpellAbility {
                    ability: append_statement(ability, statement)?,
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "<spell ability>, then <statement>" is the same continuation written with a comma
         * instead of a sentence break: "mill three cards, then you may return a creature card
         * from your graveyard to your hand.", "scry 3, then you may reveal the top card of your
         * library."
         *
         * `imperative_list.rs` already joins ", then <imperative>" inside a sentence, which is
         * why "mill three cards, then draw a card." parses -- but an imperative list cannot hold
         * a `may`, and the corpus writes ", then you may" 142 times. The comma and the dot carry
         * the same meaning in front of "then" (one more thing, after the ones before it), so this
         * is the rule above with one token swapped, and it reaches every statement kind rather
         * than only the ones an imperative list can hold.
         *
         * Only the "then" form: a bare "<spell ability>, <statement>" would read every trigger
         * condition's comma as a sentence break. */
        rule! {
            [
                ParserNode::SpellAbility { ability },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Then {
                    #[cfg(feature = "spanned_tree")]
                    span: _then_span,
                })),
                ParserNode::Statement { statement },
            ] => ParserNode::SpellAbility { ability } => {
                Ok(ParserNode::SpellAbility {
                    ability: append_statement(ability, statement)?,
                })
            }
        },
        /* "<spell ability>" makes an ability */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[ParserNode::SpellAbility {
                ability: Default::default(),
            }
            .id()]),
            merged: ParserNode::WrittenAbility {
                ability: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpellAbility { ability }] => Ok(ParserNode::WrittenAbility {
                    ability: boseiju_tree::ability_tree::ability::WrittenAbility::Spell(
                        boseiju_tree::ability_tree::ability::spell::SpellAbility {
                            effects: ability.effects.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: ability.span(),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
}
