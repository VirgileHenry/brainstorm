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
        /* "<spell specifiers> <spell kind>" makes a specified spell */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::SpellSpecifiers {
                    specifiers: Default::default(),
                }
                .id(),
                ParserNode::SpellKind {
                    spell: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::SpecifiedSpell {
                spell: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    /* Comment to avoid formmating on the same line */
                    ParserNode::SpellSpecifiers { specifiers },
                    ParserNode::SpellKind { spell },
                ] => Ok(ParserNode::SpecifiedSpell {
                    spell: object::specified_object::SpecifiedSpell {
                        kind: spell.clone(),
                        specifiers: Some(specifiers.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: specifiers.span().merge(&spell.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<spell kind> <spell specifiers>" makes a specified spell: unlike a color, the
         * specifiers a spell takes from a relative clause trail the noun ("spells you cast"). */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::SpellKind {
                    spell: Default::default(),
                }
                .id(),
                ParserNode::SpellSpecifiers {
                    specifiers: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::SpecifiedSpell {
                spell: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    /* Comment to avoid formmating on the same line */
                    ParserNode::SpellKind { spell },
                    ParserNode::SpellSpecifiers { specifiers },
                ] => Ok(ParserNode::SpecifiedSpell {
                    spell: object::specified_object::SpecifiedSpell {
                        kind: spell.clone(),
                        specifiers: Some(specifiers.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: spell.span().merge(&specifiers.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<spell specifiers> <spell kind> spell" makes a specified spell: the leading specifier
         * with the explicit "spell" marker after the kind, as in "counter target blue instant
         * spell." (Guttural Response) or "counter target red instant or sorcery spell."
         *
         * This was the one cell of the matrix nothing covered. "blue spell" is the leading rule
         * above with the bare `Spell` kind, "instant spell" is `spell.rs`'s kind-plus-marker
         * rule, and "blue instant spell" is both at once; the wordings that read fine without
         * this rule -- "blue creature spell" -- do so because "blue creature" is a specified
         * *permanent* and lifts to a spell kind whole, which the two non permanent types have no
         * way to do (see `object_kind/spell_kind.rs`). D-243's sibling one level down. */
        rule! {
            [
                ParserNode::SpellSpecifiers { specifiers },
                ParserNode::SpellKind { spell },
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Spell {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::SpecifiedSpell { spell } => {
                Ok(ParserNode::SpecifiedSpell {
                    spell: object::specified_object::SpecifiedSpell {
                        kind: spell.clone(),
                        specifiers: Some(specifiers.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: specifiers.span().merge(end_span),
                    },
                })
            }
        },
        /* "<spell kind> spell <spell specifiers>" makes a specified spell, the same trailing
         * specifiers with the explicit "spell" marker in between ("creature spells you cast"). */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::SpellKind {
                    spell: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Spell {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::SpellSpecifiers {
                    specifiers: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::SpecifiedSpell {
                spell: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::SpellKind { spell },
                    ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Spell { .. })),
                    ParserNode::SpellSpecifiers { specifiers },
                ] => Ok(ParserNode::SpecifiedSpell {
                    spell: object::specified_object::SpecifiedSpell {
                        kind: spell.clone(),
                        specifiers: Some(specifiers.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: spell.span().merge(&specifiers.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
}
