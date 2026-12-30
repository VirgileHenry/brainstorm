//! The block written after the noun it restricts: "destroy target creature blocking it.",
//! "creatures blocked by this creature".
//!
//! `state_specifiers.rs` already reads the bare combat words of "attacking creature" and
//! "blocking creature", which say only that the creature is in that state. These two rules read
//! the longer form, which names the creature on the other side of the block and is the
//! restriction the sentence is actually making.

use crate::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "blocking <active creature>" is a creature specifier, as in "destroy target creature
         * blocking it." The word is the same `CardState::Blocking` the prenominal rule reads;
         * what tells the two apart is whether a creature reference follows it. */
        rule! {
            [
                ParserNode::LexerToken(Token::CardState(intermediate::CardState::Blocking {
                    #[cfg(feature = "spanned_tree")]
                    span: blocking_span,
                })),
                ParserNode::CreatureActive { creature },
            ] => ParserNode::CreatureSpecifier { specifier } => {
                Ok(ParserNode::CreatureSpecifier {
                    specifier: object::specified_object::CreatureSpecifier::Blocking(
                        object::specified_object::BlockingSpecifier {
                            blocked: Box::new(creature.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: blocking_span.merge(&creature.span()),
                        },
                    ),
                })
            }
        },
        /* "blocked by <active creature>" is the other side of the same block, as in "creatures
         * blocked by this creature". "blocked" is a `CardActions::Blocks`, the verb, where
         * "blocking" is a state word, so the two rules read different tokens. */
        rule! {
            [
                ParserNode::LexerToken(Token::CardActions(intermediate::CardActions::Blocks {
                    #[cfg(feature = "spanned_tree")]
                    span: blocked_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::By {
                    #[cfg(feature = "spanned_tree")]
                    span: _by_span,
                })),
                ParserNode::CreatureActive { creature },
            ] => ParserNode::CreatureSpecifier { specifier } => {
                Ok(ParserNode::CreatureSpecifier {
                    specifier: object::specified_object::CreatureSpecifier::BlockedBy(
                        object::specified_object::BlockedBySpecifier {
                            blocker: Box::new(creature.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: blocked_span.merge(&creature.span()),
                        },
                    ),
                })
            }
        },
    ]
    .into_iter()
}
