//! Discard deeds.
//!
//! The discarded object is read as a [`ParserNode::SpecifiedCard`], not as the bare "card"
//! token: "discard a card", "discard a creature card" and "discard a nonland card" are one
//! construction with one noun phrase in it, and the noun phrase is the thing that varies. The
//! plain wording still lands here, because "card" on its own is already the default card kind.

use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "discard <number> <specified card>" is an active discard deed with an implicit "you" */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Discard,
                        #[cfg(feature = "spanned_tree")]
                        span: discard_span,
                    },
                })),
                ParserNode::Number { number },
                ParserNode::SpecifiedCard { card },
            ] => ParserNode::DeedDiscardActive { deed } => {
                Ok(ParserNode::DeedDiscardActive {
                    deed: boseiju_tree::ability_tree::deed::discard::DiscardActive {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: discard_span.empty_at_start(),
                            },
                        ),
                        amount: number.clone(),
                        card: card.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: discard_span.merge(&card.span()),
                    },
                })
            }
        },
        /* "discard <number> <specified card>" is a passive discard deed with an implicit "you".
         *
         * The same wording already has the active reading right above, and the two live side
         * by side for the reason [`super::sacrifice`] spells out: in a cost
         * ("discard a card: draw a card.") only the passive deed reduces to an `AtomicCost`,
         * and in an imperative ("discard a card.") only the active deed reduces to a
         * `PlayerAction`, so what surrounds the wording picks the reading. */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Discard,
                        #[cfg(feature = "spanned_tree")]
                        span: discard_span,
                    },
                })),
                ParserNode::Number { number },
                ParserNode::SpecifiedCard { card },
            ] => ParserNode::DeedDiscardPassive { deed } => {
                Ok(ParserNode::DeedDiscardPassive {
                    deed: boseiju_tree::ability_tree::deed::discard::DiscardPassive {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: discard_span.empty_at_start(),
                            },
                        ),
                        amount: number.clone(),
                        card: card.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: discard_span.merge(&card.span()),
                    },
                })
            }
        },
        /* "<active player reference> discards <number> <specified card>" is an active discard */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Discard,
                        #[cfg(feature = "spanned_tree")]
                        span: _discard_span,
                    },
                })),
                ParserNode::Number { number },
                ParserNode::SpecifiedCard { card },
            ] => ParserNode::DeedDiscardActive { deed } => {
                Ok(ParserNode::DeedDiscardActive {
                    deed: boseiju_tree::ability_tree::deed::discard::DiscardActive {
                        player: player.clone(),
                        amount: number.clone(),
                        card: card.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&card.span()),
                    },
                })
            }
        },
        /* "<active player reference> discard <number> <specified card>" is an active discard.
         *
         * The bare infinitive is the inner clause of the causative
         * "have <player> discard <number>". */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Discard,
                        #[cfg(feature = "spanned_tree")]
                        span: _discard_span,
                    },
                })),
                ParserNode::Number { number },
                ParserNode::SpecifiedCard { card },
            ] => ParserNode::DeedDiscardActive { deed } => {
                Ok(ParserNode::DeedDiscardActive {
                    deed: boseiju_tree::ability_tree::deed::discard::DiscardActive {
                        player: player.clone(),
                        amount: number.clone(),
                        card: card.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&card.span()),
                    },
                })
            }
        },
        /* "<passive player reference> discards <number> <specified card>" is a passive discard */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Discard,
                        #[cfg(feature = "spanned_tree")]
                        span: _discard_span,
                    },
                })),
                ParserNode::Number { number },
                ParserNode::SpecifiedCard { card },
            ] => ParserNode::DeedDiscardPassive { deed } => {
                Ok(ParserNode::DeedDiscardPassive {
                    deed: boseiju_tree::ability_tree::deed::discard::DiscardPassive {
                        player: player.clone(),
                        amount: number.clone(),
                        card: card.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&card.span()),
                    },
                })
            }
        },
        /* "<passive player reference> discard <number> <specified card>" is a passive discard */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Discard,
                        #[cfg(feature = "spanned_tree")]
                        span: _discard_span,
                    },
                })),
                ParserNode::Number { number },
                ParserNode::SpecifiedCard { card },
            ] => ParserNode::DeedDiscardPassive { deed } => {
                Ok(ParserNode::DeedDiscardPassive {
                    deed: boseiju_tree::ability_tree::deed::discard::DiscardPassive {
                        player: player.clone(),
                        amount: number.clone(),
                        card: card.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&card.span()),
                    },
                })
            }
        },
    ]
    .into_iter()
}
