//! "<card> is a <specified card>" as a condition.
//!
//! The sentence that follows every "reveal the top card of your library": "if it's a land card,
//! put it onto the battlefield" (Explorer's Scope), "if it's a creature card, put it onto the
//! battlefield" (Call of the Wild), "if it's a nonland card, you may pay 2 life" (Wand of
//! Denial).
//!
//! The sibling of `creature_match_specifier.rs`, which reads the same words about a creature
//! ("if it's a Goblin"). That rule can only test a bare
//! [`boseiju_tree::ability_tree::object::specified_object::CreatureSpecifier`], because a
//! creature predicate written without its noun is a subtype and nothing else. A card predicate
//! names its type -- "a land card", "a creature card", "a nonland card" -- so the whole
//! [`ParserNode::SpecifiedCard`] is the predicate, which is also the noun phrase the sentence
//! writes.
//!
//! The article is consumed here rather than left to the quantifier rules: "a land card" on its
//! own already reduces to a counted [`ParserNode::CardPassive`], and reading the predicate that
//! way would make the condition "<card> is <one card>" -- a comparison of two card references
//! rather than a test of kind.

use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::conditional;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The two articles the predicate is written with, picked by the sound of the type word that
/// follows: "a land card" but "an artifact card".
///
/// The article says nothing the condition records, so both reduce to the same node; it is part
/// of the token's id, so a rule is generated for each.
fn articles() -> [Token; 2] {
    [
        Token::EnglishArticle(intermediate::EnglishArticle::A {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }),
        Token::EnglishArticle(intermediate::EnglishArticle::An {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }),
    ]
}

pub fn rules() -> impl Iterator<Item = ParserRule> {
    articles().into_iter().flat_map(|article| {
        [
            /* "<card passive> is a <specified card>" is a card is of kind condition */
            rule! {
                [
                    ParserNode::CardPassive { card },
                    ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                        token: intermediate::EnglishVerb::Be {
                            #[cfg(feature = "spanned_tree")]
                            span: _be_span,
                        },
                        tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    })),
                    /* The id depends on which article this rule was generated for, and the
                     * pattern below only binds it -- hence the explicit id expression. */
                    ParserNode::LexerToken(Token::EnglishArticle(_article))
                        = ParserNode::LexerToken(article.clone()),
                    ParserNode::SpecifiedCard { card: kind },
                ] => ParserNode::Condition { condition } => {
                    Ok(ParserNode::Condition {
                        condition: conditional::Condition::CardIsOfKind(conditional::ConditionCardIsOfKind {
                            card: card.clone(),
                            kind: kind.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: card.span().merge(&kind.span()),
                        }),
                    })
                }
            },
            /* "<card passive>'s a <specified card>" is the same condition written with the
             * contraction oracle text actually uses: "if it's a land card". */
            rule! {
                [
                    ParserNode::CardPassive { card },
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS {
                        #[cfg(feature = "spanned_tree")]
                        span: _apostrophe_span,
                    })),
                    ParserNode::LexerToken(Token::EnglishArticle(_article))
                        = ParserNode::LexerToken(article.clone()),
                    ParserNode::SpecifiedCard { card: kind },
                ] => ParserNode::Condition { condition } => {
                    Ok(ParserNode::Condition {
                        condition: conditional::Condition::CardIsOfKind(conditional::ConditionCardIsOfKind {
                            card: card.clone(),
                            kind: kind.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: card.span().merge(&kind.span()),
                        }),
                    })
                }
            },
        ]
    })
}
