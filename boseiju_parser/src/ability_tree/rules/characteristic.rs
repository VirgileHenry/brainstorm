//! Rules building [`boseiju_tree::ability_tree::characteristic::Characteristic`], the kind of
//! characteristic a card has a player choose.
//!
//! These are noun phrases only: "a creature type", "a color", "a card name". The article is
//! not part of them, because the two sentences that use them spell their determiner
//! differently -- "choose **a** creature type" against "**the chosen** type" -- and both of
//! those words belong to the sentence, not to the characteristic.

use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    let fixed_rules = vec![
        /* "type", with nothing saying which kind of type, as in "the chosen type".
         *
         * The reader half of the wording never repeats the kind of type: the ability that
         * made the choice already said it. */
        rule! {
            [
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Type {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::Characteristic { characteristic } => {
                Ok(ParserNode::Characteristic {
                    characteristic: boseiju_tree::ability_tree::characteristic::Characteristic::Type {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    },
                })
            }
        },
        /* "card type" is the characteristic of being an instant, a creature, a land, ... */
        rule! {
            [
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: card_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Type {
                    #[cfg(feature = "spanned_tree")]
                    span: type_span,
                })),
            ] => ParserNode::Characteristic { characteristic } => {
                Ok(ParserNode::Characteristic {
                    characteristic: boseiju_tree::ability_tree::characteristic::Characteristic::CardType {
                        #[cfg(feature = "spanned_tree")]
                        span: card_span.merge(type_span),
                    },
                })
            }
        },
        /* "color", as in "choose a color" and "the chosen color" */
        rule! {
            [
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Color {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::Characteristic { characteristic } => {
                Ok(ParserNode::Characteristic {
                    characteristic: boseiju_tree::ability_tree::characteristic::Characteristic::Color {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    },
                })
            }
        },
        /* "card name", as in "choose a card name" */
        rule! {
            [
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Card {
                    #[cfg(feature = "spanned_tree")]
                    span: card_span,
                })),
                ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::Name {
                    #[cfg(feature = "spanned_tree")]
                    span: name_span,
                })),
            ] => ParserNode::Characteristic { characteristic } => {
                Ok(ParserNode::Characteristic {
                    characteristic: boseiju_tree::ability_tree::characteristic::Characteristic::Name {
                        #[cfg(feature = "spanned_tree")]
                        span: card_span.merge(name_span),
                    },
                })
            }
        },
        /* "name" on its own, as in "the chosen name" -- the reader half again drops the noun
         * the setter spelled out. */
        rule! {
            [
                ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::Name {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::Characteristic { characteristic } => {
                Ok(ParserNode::Characteristic {
                    characteristic: boseiju_tree::ability_tree::characteristic::Characteristic::Name {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    },
                })
            }
        },
        /* "word", as in "choose a word" and "the chosen word" */
        rule! {
            [
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Word {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::Characteristic { characteristic } => {
                Ok(ParserNode::Characteristic {
                    characteristic: boseiju_tree::ability_tree::characteristic::Characteristic::Word {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    },
                })
            }
        },
        /* "basic land type", the five land types a basic land may have [CR 205.3i].
         *
         * Spelled on its own rather than as "basic" plus the land subtype rule below,
         * because the choice it offers is a strictly smaller one and the tree records
         * that as its own characteristic. */
        rule! {
            [
                ParserNode::LexerToken(Token::Supertype(boseiju_lexer::terminal::Supertype {
                    supertype: mtg_data::Supertype::Basic,
                    #[cfg(feature = "spanned_tree")]
                    span: basic_span,
                })),
                ParserNode::LexerToken(Token::CardType(boseiju_lexer::terminal::CardType {
                    card_type: mtg_data::CardType::Land,
                    #[cfg(feature = "spanned_tree")]
                    span: _land_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Type {
                    #[cfg(feature = "spanned_tree")]
                    span: type_span,
                })),
            ] => ParserNode::Characteristic { characteristic } => {
                Ok(ParserNode::Characteristic {
                    characteristic: boseiju_tree::ability_tree::characteristic::Characteristic::BasicLandType {
                        #[cfg(feature = "spanned_tree")]
                        span: basic_span.merge(type_span),
                    },
                })
            }
        },
    ];

    /* "<card type> type" is the characteristic of having one of that card type's subtypes
     * [CR 205.3]: "a creature type", "a land type", "a planeswalker type". Generated over
     * every card type, because which ones a card may ask for is a matter of what subtypes
     * exist, not of grammar. */
    let subtype_rules = boseiju_lexer::terminal::CardType::all().map(|card_type| {
        rule! {
            [
                /* The id depends on which card type this rule was generated for, and the
                 * pattern below only binds it -- hence the explicit id expression. */
                ParserNode::LexerToken(Token::CardType(card_type))
                    = ParserNode::LexerToken(Token::CardType(card_type)),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Type {
                    #[cfg(feature = "spanned_tree")]
                    span: type_span,
                })),
            ] => ParserNode::Characteristic { characteristic } => {
                Ok(ParserNode::Characteristic {
                    characteristic: boseiju_tree::ability_tree::characteristic::Characteristic::Subtype {
                        card_type: card_type.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: card_type.span.merge(type_span),
                    },
                })
            }
        }
    });

    fixed_rules.into_iter().chain(subtype_rules)
}
