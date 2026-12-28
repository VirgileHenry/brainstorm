//! Rules for the choose-a-characteristic deed.
//!
//! "choose a creature type", "choose a color", "each player chooses a card name". The
//! object of the verb is a characteristic rather than an object reference, which is what
//! separates these sentences from "choose a creature" -- that one names a creature and is
//! a different deed entirely.

use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* Both indefinite articles, because the characteristic nouns the corpus writes start
     * with both kinds of sound: "choose a color", "choose an artifact card name". */
    let articles = [
        intermediate::EnglishArticle::A {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::EnglishArticle::An {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ];

    articles
        .into_iter()
        .flat_map(|article| {
            [
                /* "choose a <characteristic>" is an active choose deed with an implicit "you",
                 * the bare imperative every other deed gives the base form of its verb. */
                rule! {
                    [
                        ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                            tense: boseiju_lexer::Tense::BaseForm,
                            token: intermediate::PlayerAction::Choose {
                                #[cfg(feature = "spanned_tree")]
                                span: choose_span,
                            },
                        })),
                        /* The id depends on which article this rule was generated for, and the
                         * pattern below only binds it -- hence the explicit id expression. */
                        ParserNode::LexerToken(Token::EnglishArticle(_article))
                            = ParserNode::LexerToken(Token::EnglishArticle(article)),
                        ParserNode::Characteristic { characteristic },
                    ] => ParserNode::DeedChooseActive { deed } => {
                        Ok(ParserNode::DeedChooseActive {
                            deed: boseiju_tree::ability_tree::deed::choose::Choose {
                                player: boseiju_tree::ability_tree::player::PlayerReference::You(
                                    boseiju_tree::ability_tree::player::You {
                                        #[cfg(feature = "spanned_tree")]
                                        span: choose_span.empty_at_start(),
                                    },
                                ),
                                characteristic: characteristic.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: choose_span.merge(&characteristic.span()),
                            },
                        })
                    }
                },
                /* "<active player> chooses a <characteristic>", as in "target player chooses a
                 * card name". */
                rule! {
                    [
                        ParserNode::PlayerActive { player },
                        ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                            tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                            token: intermediate::PlayerAction::Choose {
                                #[cfg(feature = "spanned_tree")]
                                span: _choose_span,
                            },
                        })),
                        ParserNode::LexerToken(Token::EnglishArticle(_article))
                            = ParserNode::LexerToken(Token::EnglishArticle(article)),
                        ParserNode::Characteristic { characteristic },
                    ] => ParserNode::DeedChooseActive { deed } => {
                        Ok(ParserNode::DeedChooseActive {
                            deed: boseiju_tree::ability_tree::deed::choose::Choose {
                                player: player.clone(),
                                characteristic: characteristic.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: player.span().merge(&characteristic.span()),
                            },
                        })
                    }
                },
                /* "<passive player> chooses a <characteristic>", as in "each player chooses a
                 * creature type" -- "each player" counts passively, the same way
                 * `deed/sacrifice.rs` spells the two voices of its own subject. */
                rule! {
                    [
                        ParserNode::PlayerPassive { player },
                        ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                            tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                            token: intermediate::PlayerAction::Choose {
                                #[cfg(feature = "spanned_tree")]
                                span: _choose_span,
                            },
                        })),
                        ParserNode::LexerToken(Token::EnglishArticle(_article))
                            = ParserNode::LexerToken(Token::EnglishArticle(article)),
                        ParserNode::Characteristic { characteristic },
                    ] => ParserNode::DeedChoosePassive { deed } => {
                        Ok(ParserNode::DeedChoosePassive {
                            deed: boseiju_tree::ability_tree::deed::choose::Choose {
                                player: player.clone(),
                                characteristic: characteristic.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: player.span().merge(&characteristic.span()),
                            },
                        })
                    }
                },
            ]
        })
        .collect::<Vec<_>>()
        .into_iter()
}
