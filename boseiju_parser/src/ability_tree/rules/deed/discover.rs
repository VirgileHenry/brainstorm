use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// "discover <number>" is [`super::scry`]'s shape with a different keyword: CR 701.52 takes one
/// number, the mana value cut-off, and the library is always the discovering player's own.
///
/// "discover X, where X is …" is the same deed over an X the trailing clause defines, so it is
/// left to the `where` rule rather than spelled as a wording of its own here.
pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "discover <number>" is an active discover deed with an implicit "you" */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Discover,
                        #[cfg(feature = "spanned_tree")]
                        span: discover_span,
                    },
                })),
                ParserNode::Number { number },
            ] => ParserNode::DeedDiscoverActive { deed } => {
                Ok(ParserNode::DeedDiscoverActive {
                    deed: boseiju_tree::ability_tree::deed::discover::DiscoverActive {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: discover_span.empty_at_start(),
                            },
                        ),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: discover_span.merge(&number.span()),
                    },
                })
            }
        },
        /* "<active player reference> discovers <number>" is an active discover deed */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Discover,
                        #[cfg(feature = "spanned_tree")]
                        span: _discover_span,
                    },
                })),
                ParserNode::Number { number },
            ] => ParserNode::DeedDiscoverActive { deed } => {
                Ok(ParserNode::DeedDiscoverActive {
                    deed: boseiju_tree::ability_tree::deed::discover::DiscoverActive {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&number.span()),
                    },
                })
            }
        },
        /* "<active player reference> discover <number>" is an active discover deed.
         *
         * The bare infinitive is the inner clause of the causative "have <player> discover <number>". */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Discover,
                        #[cfg(feature = "spanned_tree")]
                        span: _discover_span,
                    },
                })),
                ParserNode::Number { number },
            ] => ParserNode::DeedDiscoverActive { deed } => {
                Ok(ParserNode::DeedDiscoverActive {
                    deed: boseiju_tree::ability_tree::deed::discover::DiscoverActive {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&number.span()),
                    },
                })
            }
        },
        /* "<passive player reference> discovers <number>" is a passive discover deed */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Discover,
                        #[cfg(feature = "spanned_tree")]
                        span: _discover_span,
                    },
                })),
                ParserNode::Number { number },
            ] => ParserNode::DeedDiscoverPassive { deed } => {
                Ok(ParserNode::DeedDiscoverPassive {
                    deed: boseiju_tree::ability_tree::deed::discover::DiscoverPassive {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&number.span()),
                    },
                })
            }
        },
        /* "<passive player reference> discover <number>" is a passive discover deed */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Discover,
                        #[cfg(feature = "spanned_tree")]
                        span: _discover_span,
                    },
                })),
                ParserNode::Number { number },
            ] => ParserNode::DeedDiscoverPassive { deed } => {
                Ok(ParserNode::DeedDiscoverPassive {
                    deed: boseiju_tree::ability_tree::deed::discover::DiscoverPassive {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&number.span()),
                    },
                })
            }
        },
    ]
    .into_iter()
}
