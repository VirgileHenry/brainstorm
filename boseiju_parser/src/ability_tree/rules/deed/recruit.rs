use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// "recruit" is the second amountless member of the family [`super::investigate`] opened: it
/// means "draw a card, then discard a card, and create a 1/1 white Human Soldier creature token
/// if the discarded card was a nonland card", which names no quantity.
///
/// So these are [`super::investigate`]'s rules with the keyword swapped.
pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "recruit" is an active recruit deed with an implicit "you" */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Recruit,
                        #[cfg(feature = "spanned_tree")]
                        span: recruit_span,
                    },
                })),
            ] => ParserNode::DeedRecruitActive { deed } => {
                Ok(ParserNode::DeedRecruitActive {
                    deed: boseiju_tree::ability_tree::deed::recruit::RecruitActive {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: recruit_span.empty_at_start(),
                            },
                        ),
                        #[cfg(feature = "spanned_tree")]
                        span: *recruit_span,
                    },
                })
            }
        },
        /* "<active player reference> recruits" is an active recruit deed */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Recruit,
                        #[cfg(feature = "spanned_tree")]
                        span: recruit_span,
                    },
                })),
            ] => ParserNode::DeedRecruitActive { deed } => {
                Ok(ParserNode::DeedRecruitActive {
                    deed: boseiju_tree::ability_tree::deed::recruit::RecruitActive {
                        player: player.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(recruit_span),
                    },
                })
            }
        },
        /* "<active player reference> recruit" is an active recruit deed.
         *
         * The bare infinitive is the inner clause of the causative "have <player> recruit". */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Recruit,
                        #[cfg(feature = "spanned_tree")]
                        span: recruit_span,
                    },
                })),
            ] => ParserNode::DeedRecruitActive { deed } => {
                Ok(ParserNode::DeedRecruitActive {
                    deed: boseiju_tree::ability_tree::deed::recruit::RecruitActive {
                        player: player.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(recruit_span),
                    },
                })
            }
        },
        /* "<passive player reference> recruits" is a passive recruit deed */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Recruit,
                        #[cfg(feature = "spanned_tree")]
                        span: recruit_span,
                    },
                })),
            ] => ParserNode::DeedRecruitPassive { deed } => {
                Ok(ParserNode::DeedRecruitPassive {
                    deed: boseiju_tree::ability_tree::deed::recruit::RecruitPassive {
                        player: player.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(recruit_span),
                    },
                })
            }
        },
        /* "<passive player reference> recruit" is a passive recruit deed */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Recruit,
                        #[cfg(feature = "spanned_tree")]
                        span: recruit_span,
                    },
                })),
            ] => ParserNode::DeedRecruitPassive { deed } => {
                Ok(ParserNode::DeedRecruitPassive {
                    deed: boseiju_tree::ability_tree::deed::recruit::RecruitPassive {
                        player: player.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(recruit_span),
                    },
                })
            }
        },
    ]
    .into_iter()
}
