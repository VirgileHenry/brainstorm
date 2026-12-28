use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/* A spell takes specifiers on *both* sides of its noun, and the two sides are written in
 * different English: a colour or a supertype goes in front of it ("blue or black spells") while a
 * relative clause trails it ("spells your opponents control"). `specifiers_spell.rs` has the two
 * one-sided readings; this module is the one where both are written at once, which is what
 * "counter target red spell an opponent controls." and "this creature can't be the target of
 * black or red spells your opponents control." need.
 *
 * It is the exact shape `specified_creature/specifiers_creature_specifiers.rs` gives a creature,
 * down to `merge_specifiers` conjoining the two sides: everything said before the noun *and*
 * everything said after it describes the same spell. */

pub fn rules() -> impl Iterator<Item = ParserRule> {
    [
        /* "<spell specifiers> <spell kind> <spell specifiers>" makes a specified spell */
        rule! {
            [
                ParserNode::SpellSpecifiers { specifiers: leading },
                ParserNode::SpellKind { spell },
                ParserNode::SpellSpecifiers { specifiers: trailing },
            ] => ParserNode::SpecifiedSpell { spell } => {
                Ok(ParserNode::SpecifiedSpell {
                    spell: object::specified_object::SpecifiedSpell {
                        kind: spell.clone(),
                        specifiers: Some(leading.merge_specifiers(trailing.clone())),
                        #[cfg(feature = "spanned_tree")]
                        span: leading.span().merge(&trailing.span()),
                    },
                })
            }
        },
        /* "<spell specifiers> <spell kind> spell <spell specifiers>" is the same with the
         * explicit "spell" marker the type-named wordings keep, as in "red creature spells your
         * opponents control". */
        rule! {
            [
                ParserNode::SpellSpecifiers { specifiers: leading },
                ParserNode::SpellKind { spell },
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Spell {
                    #[cfg(feature = "spanned_tree")]
                    span: _spell_span,
                })),
                ParserNode::SpellSpecifiers { specifiers: trailing },
            ] => ParserNode::SpecifiedSpell { spell } => {
                Ok(ParserNode::SpecifiedSpell {
                    spell: object::specified_object::SpecifiedSpell {
                        kind: spell.clone(),
                        specifiers: Some(leading.merge_specifiers(trailing.clone())),
                        #[cfg(feature = "spanned_tree")]
                        span: leading.span().merge(&trailing.span()),
                    },
                })
            }
        },
    ]
    .into_iter()
}
