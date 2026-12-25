use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/* "counter" and "counters" are the same untensed token, so the imperative and the
 * third person wordings are told apart by the shape of the rule alone: the
 * imperative has no subject written before the verb, the third person does. */
pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<active spell>" is a countered spell, as in "counter target spell" */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpellActive {
                spell: Default::default(),
            }
            .id()]),
            merged: ParserNode::CounteredSpell {
                spell: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpellActive { spell }] => Ok(ParserNode::CounteredSpell {
                    spell: boseiju_tree::ability_tree::deed::counter::CounteredSpell::ActiveSpell(spell.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive spell>" is a countered spell, as in "whenever a player counters a spell" */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::SpellPassive {
                spell: Default::default(),
            }
            .id()]),
            merged: ParserNode::CounteredSpell {
                spell: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::SpellPassive { spell }] => Ok(ParserNode::CounteredSpell {
                    spell: boseiju_tree::ability_tree::deed::counter::CounteredSpell::PassiveSpell(spell.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "counter <countered spell>" is an active counter deed with an implicit "you" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Counter {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::CounteredSpell {
                    spell: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedCounterActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Counter {
                        #[cfg(feature = "spanned_tree")]
                            span: counter_span,
                    })),
                    ParserNode::CounteredSpell { spell },
                ] => Ok(ParserNode::DeedCounterActive {
                    deed: boseiju_tree::ability_tree::deed::counter::CounterActive {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: counter_span.empty_at_start(),
                            },
                        ),
                        spell: spell.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: counter_span.merge(&spell.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active player reference> counters <countered spell>" is an active counter deed */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerActive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Counter {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::CounteredSpell {
                    spell: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedCounterActive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerActive { player },
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Counter { .. })),
                    ParserNode::CounteredSpell { spell },
                ] => Ok(ParserNode::DeedCounterActive {
                    deed: boseiju_tree::ability_tree::deed::counter::CounterActive {
                        player: player.clone(),
                        spell: spell.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&spell.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive player reference> counters <countered spell>" is a passive counter deed,
         * as in "whenever a player counters a spell" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PlayerPassive {
                    player: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Counter {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::CounteredSpell {
                    spell: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::DeedCounterPassive {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PlayerPassive { player },
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Counter { .. })),
                    ParserNode::CounteredSpell { spell },
                ] => Ok(ParserNode::DeedCounterPassive {
                    deed: boseiju_tree::ability_tree::deed::counter::CounterPassive {
                        player: player.clone(),
                        spell: spell.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&spell.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
}
