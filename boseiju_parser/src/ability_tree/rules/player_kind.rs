use crate::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object::specified_object::Specifiers;
use boseiju_tree::ability_tree::player;
use idris::Idris;

use super::ParserRule;
use super::ParserRuleDeclarationLocation;
use super::RuleLhs;

/// The countless readings of a player noun.
///
/// These are deliberately written against the bare noun, with no quantifier of their
/// own: a [`player::PlayerKind`] only ever stands as an alternative under a
/// quantifier that the whole enumeration shares, as in "target player or
/// planeswalker". The counted readings "target player" and "each opponent" keep
/// going through `rules/player.rs`, which builds a whole
/// [`player::SpecifiedPlayer`] out of the quantifier and the same noun.
pub fn rules() -> impl Iterator<Item = ParserRule> {
    [
        /* "player" names every player, with nothing narrowing it down */
        rule! {
            [
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Player {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::PlayerKind { kind } => {
                Ok(ParserNode::PlayerKind {
                    kind: player::PlayerKind {
                        specifiers: None,
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    },
                })
            }
        },
        /* "opponent" is a player narrowed down by the "opponent" specifier, the same
         * specifier the counted "target opponent" reading builds. */
        rule! {
            [
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::Opponent {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::PlayerKind { kind } => {
                Ok(ParserNode::PlayerKind {
                    kind: player::PlayerKind {
                        specifiers: Some(Specifiers::Single(player::player_specifier::PlayerSpecifier::Opponent(
                            player::player_specifier::OpponentSpecifier {
                                #[cfg(feature = "spanned_tree")]
                                span: *span,
                            },
                        ))),
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    },
                })
            }
        },
    ]
    .into_iter()
}
