use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// "investigate" is the amountless member of the mill / scry / surveil family: CR 701.33 is
/// "create a Clue token", so the keyword stands alone and the rules here are
/// [`super::scry`]'s with the `Number` taken out.
///
/// The corpus writes it bare on 60 abilities ("investigate.", "{4}, {T}: investigate.",
/// "whenever ~ attacks, investigate.") against 5 for "investigate twice" and a handful of
/// "investigate X times" / "investigate once for each …", which repeat the whole deed rather
/// than naming an amount inside it and are left to a repetition rule.
pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "investigate" is an active investigate deed with an implicit "you" */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Investigate,
                        #[cfg(feature = "spanned_tree")]
                        span: investigate_span,
                    },
                })),
            ] => ParserNode::DeedInvestigateActive { deed } => {
                Ok(ParserNode::DeedInvestigateActive {
                    deed: boseiju_tree::ability_tree::deed::investigate::InvestigateActive {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: investigate_span.empty_at_start(),
                            },
                        ),
                        #[cfg(feature = "spanned_tree")]
                        span: *investigate_span,
                    },
                })
            }
        },
        /* "<active player reference> investigates" is an active investigate deed */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Investigate,
                        #[cfg(feature = "spanned_tree")]
                        span: investigate_span,
                    },
                })),
            ] => ParserNode::DeedInvestigateActive { deed } => {
                Ok(ParserNode::DeedInvestigateActive {
                    deed: boseiju_tree::ability_tree::deed::investigate::InvestigateActive {
                        player: player.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(investigate_span),
                    },
                })
            }
        },
        /* "<active player reference> investigate" is an active investigate deed.
         *
         * The bare infinitive is the inner clause of the causative "have <player> investigate". */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Investigate,
                        #[cfg(feature = "spanned_tree")]
                        span: investigate_span,
                    },
                })),
            ] => ParserNode::DeedInvestigateActive { deed } => {
                Ok(ParserNode::DeedInvestigateActive {
                    deed: boseiju_tree::ability_tree::deed::investigate::InvestigateActive {
                        player: player.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(investigate_span),
                    },
                })
            }
        },
        /* "<passive player reference> investigates" is a passive investigate deed */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Investigate,
                        #[cfg(feature = "spanned_tree")]
                        span: investigate_span,
                    },
                })),
            ] => ParserNode::DeedInvestigatePassive { deed } => {
                Ok(ParserNode::DeedInvestigatePassive {
                    deed: boseiju_tree::ability_tree::deed::investigate::InvestigatePassive {
                        player: player.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(investigate_span),
                    },
                })
            }
        },
        /* "<passive player reference> investigate" is a passive investigate deed */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Investigate,
                        #[cfg(feature = "spanned_tree")]
                        span: investigate_span,
                    },
                })),
            ] => ParserNode::DeedInvestigatePassive { deed } => {
                Ok(ParserNode::DeedInvestigatePassive {
                    deed: boseiju_tree::ability_tree::deed::investigate::InvestigatePassive {
                        player: player.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(investigate_span),
                    },
                })
            }
        },
    ]
    .into_iter()
}
