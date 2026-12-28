use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// "shuffle" [CR 701.22], the clause that closes almost every library search.
///
/// The corpus writes it bare far more than anything else -- "then shuffle." ends "search your
/// library for a basic land card, put it onto the battlefield tapped, then shuffle." and its
/// 1100-odd siblings -- and CR 701.22c is what fills the object in: a player told to shuffle with
/// no object shuffles their own library. A handful of abilities say it outright instead ("shuffle
/// your library.", "that player shuffles their library."), so the zone is an optional child and
/// there are two rules for every subject rather than one.
///
/// The shape is otherwise [`super::investigate`]'s: the bare imperative with an implicit "you",
/// the third-person form after a player reference, and the bare infinitive that is the inner
/// clause of a causative "have <player> shuffle".
///
/// "shuffle <objects> into <zone>" is deliberately not here. Those abilities move cards into a
/// library and shuffle it in one breath ("shuffle ~ into its owner's library.", "shuffle their
/// graveyard into their library."), which is a move deed followed by this one, not this one with
/// an extra child.
pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "shuffle" is an active shuffle deed with an implicit "you" and an unsaid zone */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Shuffle,
                        #[cfg(feature = "spanned_tree")]
                        span: shuffle_span,
                    },
                })),
            ] => ParserNode::DeedShuffleActive { deed } => {
                Ok(ParserNode::DeedShuffleActive {
                    deed: boseiju_tree::ability_tree::deed::shuffle::ShuffleActive {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: shuffle_span.empty_at_start(),
                            },
                        ),
                        zone: None,
                        #[cfg(feature = "spanned_tree")]
                        span: *shuffle_span,
                    },
                })
            }
        },
        /* "shuffle <zone>" is an active shuffle deed with an implicit "you" */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Shuffle,
                        #[cfg(feature = "spanned_tree")]
                        span: shuffle_span,
                    },
                })),
                ParserNode::ZoneReference { zone },
            ] => ParserNode::DeedShuffleActive { deed } => {
                Ok(ParserNode::DeedShuffleActive {
                    deed: boseiju_tree::ability_tree::deed::shuffle::ShuffleActive {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: shuffle_span.empty_at_start(),
                            },
                        ),
                        zone: Some(zone.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: shuffle_span.merge(&zone.span()),
                    },
                })
            }
        },
        /* "<active player reference> shuffles" is an active shuffle deed with an unsaid zone */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Shuffle,
                        #[cfg(feature = "spanned_tree")]
                        span: shuffle_span,
                    },
                })),
            ] => ParserNode::DeedShuffleActive { deed } => {
                Ok(ParserNode::DeedShuffleActive {
                    deed: boseiju_tree::ability_tree::deed::shuffle::ShuffleActive {
                        player: player.clone(),
                        zone: None,
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(shuffle_span),
                    },
                })
            }
        },
        /* "<active player reference> shuffles <zone>" is an active shuffle deed */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Shuffle,
                        #[cfg(feature = "spanned_tree")]
                        span: _shuffle_span,
                    },
                })),
                ParserNode::ZoneReference { zone },
            ] => ParserNode::DeedShuffleActive { deed } => {
                Ok(ParserNode::DeedShuffleActive {
                    deed: boseiju_tree::ability_tree::deed::shuffle::ShuffleActive {
                        player: player.clone(),
                        zone: Some(zone.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&zone.span()),
                    },
                })
            }
        },
        /* "<active player reference> shuffle" is an active shuffle deed.
         *
         * The bare infinitive is the inner clause of the causative "have <player> shuffle". */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Shuffle,
                        #[cfg(feature = "spanned_tree")]
                        span: shuffle_span,
                    },
                })),
            ] => ParserNode::DeedShuffleActive { deed } => {
                Ok(ParserNode::DeedShuffleActive {
                    deed: boseiju_tree::ability_tree::deed::shuffle::ShuffleActive {
                        player: player.clone(),
                        zone: None,
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(shuffle_span),
                    },
                })
            }
        },
        /* "<passive player reference> shuffles" is a passive shuffle deed with an unsaid zone */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Shuffle,
                        #[cfg(feature = "spanned_tree")]
                        span: shuffle_span,
                    },
                })),
            ] => ParserNode::DeedShufflePassive { deed } => {
                Ok(ParserNode::DeedShufflePassive {
                    deed: boseiju_tree::ability_tree::deed::shuffle::ShufflePassive {
                        player: player.clone(),
                        zone: None,
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(shuffle_span),
                    },
                })
            }
        },
        /* "<passive player reference> shuffles <zone>" is a passive shuffle deed */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Shuffle,
                        #[cfg(feature = "spanned_tree")]
                        span: _shuffle_span,
                    },
                })),
                ParserNode::ZoneReference { zone },
            ] => ParserNode::DeedShufflePassive { deed } => {
                Ok(ParserNode::DeedShufflePassive {
                    deed: boseiju_tree::ability_tree::deed::shuffle::ShufflePassive {
                        player: player.clone(),
                        zone: Some(zone.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&zone.span()),
                    },
                })
            }
        },
    ]
    .into_iter()
}
