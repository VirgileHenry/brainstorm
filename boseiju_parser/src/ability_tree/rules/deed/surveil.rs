use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "surveil <number>" is an active surveil deed with an implicit "you" */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Surveil,
                        #[cfg(feature = "spanned_tree")]
                        span: surveil_span,
                    },
                })),
                ParserNode::Number { number },
            ] => ParserNode::DeedSurveilActive { deed } => {
                Ok(ParserNode::DeedSurveilActive {
                    deed: boseiju_tree::ability_tree::deed::surveil::SurveilActive {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: surveil_span.empty_at_start(),
                            },
                        ),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: surveil_span.merge(&number.span()),
                    },
                })
            }
        },
        /* "<active player reference> surveils <number>" is an active surveil deed */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Surveil,
                        #[cfg(feature = "spanned_tree")]
                        span: surveil_span,
                    },
                })),
                ParserNode::Number { number },
            ] => ParserNode::DeedSurveilActive { deed } => {
                Ok(ParserNode::DeedSurveilActive {
                    deed: boseiju_tree::ability_tree::deed::surveil::SurveilActive {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&number.span()),
                    },
                })
            }
        },
        /* "<active player reference> surveil <number>" is an active surveil deed.
         *
         * The bare infinitive is the inner clause of the causative "have <player> surveil <number>". */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Surveil,
                        #[cfg(feature = "spanned_tree")]
                        span: surveil_span,
                    },
                })),
                ParserNode::Number { number },
            ] => ParserNode::DeedSurveilActive { deed } => {
                Ok(ParserNode::DeedSurveilActive {
                    deed: boseiju_tree::ability_tree::deed::surveil::SurveilActive {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&number.span()),
                    },
                })
            }
        },
        /* "<passive player reference> surveils <number>" is a passive surveil deed */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Surveil,
                        #[cfg(feature = "spanned_tree")]
                        span: surveil_span,
                    },
                })),
                ParserNode::Number { number },
            ] => ParserNode::DeedSurveilPassive { deed } => {
                Ok(ParserNode::DeedSurveilPassive {
                    deed: boseiju_tree::ability_tree::deed::surveil::SurveilPassive {
                        player: player.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&number.span()),
                    },
                })
            }
        },
        /* "<passive player reference> surveil <number>" is a passive surveil deed */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Surveil,
                        #[cfg(feature = "spanned_tree")]
                        span: surveil_span,
                    },
                })),
                ParserNode::Number { number },
            ] => ParserNode::DeedSurveilPassive { deed } => {
                Ok(ParserNode::DeedSurveilPassive {
                    deed: boseiju_tree::ability_tree::deed::surveil::SurveilPassive {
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
