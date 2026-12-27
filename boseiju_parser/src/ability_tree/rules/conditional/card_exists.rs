//! "there is <card reference>" as a condition: "if there's another creature on the battlefield"
//! (Shauku, Endbringer), "when there are no cards in your graveyard" (Immortal Coil), "unless
//! there is a mountain on the battlefield" (Glacial Crasher), "as long as there are seven or more
//! cards in your graveyard" (the threshold cards).
//!
//! The subject-less sibling of [`super::player_has_cards`], and written the same way: neither the
//! count nor the zone is an element of this rule, because both are already part of the card
//! reference -- the count is its quantifier and the zone is its specifier. One rule per copula
//! therefore reads "no cards in your graveyard", "a mountain on the battlefield" and "five or more
//! islands on the battlefield" alike.
//!
//! Three copulas, not the two of [`super::copula_ids`]: "there" takes the number of what follows
//! it, so the plural "there are" is needed next to the singular "there is" and its "there's"
//! contraction.

use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::conditional;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The copulas "there" is written with: "there are", "there is" and "there's".
fn existential_copulas() -> [Token; 3] {
    [
        Token::EnglishVerb(intermediate::TensedEnglishVerb {
            token: intermediate::EnglishVerb::Be {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            tense: boseiju_lexer::Tense::BaseForm,
        }),
        Token::EnglishVerb(intermediate::TensedEnglishVerb {
            token: intermediate::EnglishVerb::Be {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
        }),
        Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }),
    ]
}

pub fn rules() -> impl Iterator<Item = ParserRule> {
    existential_copulas().into_iter().map(|copula| {
        /* "there <copula> <card passive>" is a card exists condition */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPronoun(intermediate::EnglishPronoun::There {
                    #[cfg(feature = "spanned_tree")]
                    span: there_span,
                })),
                /* The copula this rule was generated for; the pattern reads all three the
                 * same way, so the id is the only thing that tells them apart. */
                ParserNode::LexerToken(_copula) = ParserNode::LexerToken(copula),
                ParserNode::CardPassive { card },
            ] => ParserNode::Condition { condition } => {
                Ok(ParserNode::Condition {
                    condition: conditional::Condition::CardExists(conditional::ConditionCardExists {
                        card: card.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: card.span().merge(there_span),
                    }),
                })
            }
        }
    })
}
