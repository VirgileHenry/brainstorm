//! The attachment written after the noun it restricts: "destroy target aura attached to a
//! creature.", "destroy all equipment attached to it.", "~ gets +2/+2 for each aura attached to
//! it."
//!
//! The lexer already reads "enchanted creature" and "equipped creature" as one word, which names
//! the *host* of the attachment. These rules read the other end of the same relation, written on
//! the Aura or Equipment itself and naming the host it hangs from.
//!
//! Two layers, the same wiring as `supertype_specifiers` and every other common specifier: the
//! tokens make an [`object::specified_object::AttachedToSpecifier`], and that specifier lifts into
//! the specifier enum of each family a word like "aura", "equipment" or "permanent" belongs to.
//! The families then place it with the "<kind> <specifiers>" rules they already have, which is
//! the position English puts the phrase in, so no placement rule is needed.
//!
//! The creature and land families are left out because nothing is attached to a creature *card*
//! type or to a land in the corpus -- an Aura is an enchantment, an Equipment an artifact, and
//! "all permanents attached to ..." is the one wording that names neither.

use crate::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "attached to <active permanent>" makes an attachment specifier, as in "destroy target
         * aura attached to a creature." The host is any permanent reference, so "it", "that
         * creature", "target creature" and "a creature you control" are all read by the one
         * rule. */
        rule! {
            [
                ParserNode::LexerToken(Token::CardState(intermediate::CardState::Attached {
                    #[cfg(feature = "spanned_tree")]
                    span: attached_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To {
                    #[cfg(feature = "spanned_tree")]
                    span: _to_span,
                })),
                ParserNode::PermanentActive { permanent },
            ] => ParserNode::AttachedToSpecifier { specifier } => {
                Ok(ParserNode::AttachedToSpecifier {
                    specifier: object::specified_object::AttachedToSpecifier {
                        host: Box::new(permanent.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: attached_span.merge(&permanent.span()),
                    },
                })
            }
        },
        /* "<attachment specifier>" is an artifact specifier, as in "equipment attached to it". */
        rule! {
            [
                ParserNode::AttachedToSpecifier { specifier },
            ] => ParserNode::ArtifactSpecifier { specifier } => {
                Ok(ParserNode::ArtifactSpecifier {
                    specifier: object::specified_object::ArtifactSpecifier::AttachedTo(specifier.clone()),
                })
            }
        },
        /* "<attachment specifier>" is an enchantment specifier, as in "aura attached to a
         * creature" and "curses attached to it". */
        rule! {
            [
                ParserNode::AttachedToSpecifier { specifier },
            ] => ParserNode::EnchantmentSpecifier { specifier } => {
                Ok(ParserNode::EnchantmentSpecifier {
                    specifier: object::specified_object::EnchantmentSpecifier::AttachedTo(specifier.clone()),
                })
            }
        },
        /* "<attachment specifier>" is a permanent specifier, as in "all permanents attached to
         * it". */
        rule! {
            [
                ParserNode::AttachedToSpecifier { specifier },
            ] => ParserNode::PermanentSpecifier { specifier } => {
                Ok(ParserNode::PermanentSpecifier {
                    specifier: object::specified_object::PermanentSpecifier::AttachedTo(specifier.clone()),
                })
            }
        },
    ]
    .into_iter()
}
