use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "scry <number>" is an active scry deed with an implicit "you" */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Scry,
                        #[cfg(feature = "spanned_tree")]
                        span: scry_span,
                    },
                })),
                ParserNode::Number { number },
            ] => ParserNode::DeedScryActive { deed } => {
                Ok(ParserNode::DeedScryActive {
                    deed: boseiju_tree::ability_tree::deed::scry::ScryActive {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: scry_span.empty_at_start(),
                            },
                        ),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: scry_span.merge(&number.span()),
                    },
                })
            }
        },
        /* "<active player reference> scries <number>" is an active scry deed */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Scry,
                        #[cfg(feature = "spanned_tree")]
                        span: _scry_span,
                    },
                })),
                ParserNode::Number { number },
            ] => ParserNode::DeedScryActive { deed } => {
                Ok(ParserNode::DeedScryActive {
                    deed: boseiju_tree::ability_tree::deed::scry::ScryActive {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&number.span()),
                    },
                })
            }
        },
        /* "<active player reference> scry <number>" is an active scry deed.
         *
         * The bare infinitive is the inner clause of the causative "have <player> scry <number>". */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Scry,
                        #[cfg(feature = "spanned_tree")]
                        span: _scry_span,
                    },
                })),
                ParserNode::Number { number },
            ] => ParserNode::DeedScryActive { deed } => {
                Ok(ParserNode::DeedScryActive {
                    deed: boseiju_tree::ability_tree::deed::scry::ScryActive {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&number.span()),
                    },
                })
            }
        },
        /* "<passive player reference> scries <number>" is a passive scry deed */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Scry,
                        #[cfg(feature = "spanned_tree")]
                        span: _scry_span,
                    },
                })),
                ParserNode::Number { number },
            ] => ParserNode::DeedScryPassive { deed } => {
                Ok(ParserNode::DeedScryPassive {
                    deed: boseiju_tree::ability_tree::deed::scry::ScryPassive {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&number.span()),
                    },
                })
            }
        },
        /* "<passive player reference> scry <number>" is a passive scry deed */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Scry,
                        #[cfg(feature = "spanned_tree")]
                        span: _scry_span,
                    },
                })),
                ParserNode::Number { number },
            ] => ParserNode::DeedScryPassive { deed } => {
                Ok(ParserNode::DeedScryPassive {
                    deed: boseiju_tree::ability_tree::deed::scry::ScryPassive {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&number.span()),
                    },
                })
            }
        },
        /* "<passive player reference> scry" names no amount, as in "whenever you scry, ...": the
         * event is the scrying, whatever the amount was, so the amount is the "any number" the
         * amountless "gain life" already uses, spanning nothing at the end of the verb. */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Scry,
                        #[cfg(feature = "spanned_tree")]
                        span: scry_span,
                    },
                })),
            ] => ParserNode::DeedScryPassive { deed } => {
                Ok(ParserNode::DeedScryPassive {
                    deed: boseiju_tree::ability_tree::deed::scry::ScryPassive {
                        player: player.clone(),
                        amount: boseiju_tree::ability_tree::number::Number::AnyNumber(
                            boseiju_tree::ability_tree::number::AnyNumber {
                                #[cfg(feature = "spanned_tree")]
                                span: scry_span.empty_at_end(),
                            },
                        ),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(scry_span),
                    },
                })
            }
        },
        /* "<passive player reference> scries" is the same amountless event in the third person,
         * as in "whenever a player scries, ...". */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Scry,
                        #[cfg(feature = "spanned_tree")]
                        span: scry_span,
                    },
                })),
            ] => ParserNode::DeedScryPassive { deed } => {
                Ok(ParserNode::DeedScryPassive {
                    deed: boseiju_tree::ability_tree::deed::scry::ScryPassive {
                        player: player.clone(),
                        amount: boseiju_tree::ability_tree::number::Number::AnyNumber(
                            boseiju_tree::ability_tree::number::AnyNumber {
                                #[cfg(feature = "spanned_tree")]
                                span: scry_span.empty_at_end(),
                            },
                        ),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(scry_span),
                    },
                })
            }
        },
    ]
    .into_iter()
}
