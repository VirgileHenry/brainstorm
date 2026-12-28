use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// "amass <creature type> <number>" is [`super::scry`]'s shape with the creature type the Army
/// takes inserted between the keyword and the amount [CR 701.44].
///
/// The type is never elided in the corpus — every printing writes "amass Orcs 2", "amass Zombies
/// X", "amass Goblins 1" — so the three-token sequence is the only form, and the type is a child
/// of the deed because it is what the created token gets and what an existing Army keeps.
pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "amass <creature subtype> <number>" is an active amass deed with an implicit "you" */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Amass,
                        #[cfg(feature = "spanned_tree")]
                        span: amass_span,
                    },
                })),
                ParserNode::CreatureSubtype { subtype },
                ParserNode::Number { number },
            ] => ParserNode::DeedAmassActive { deed } => {
                Ok(ParserNode::DeedAmassActive {
                    deed: boseiju_tree::ability_tree::deed::amass::AmassActive {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: amass_span.empty_at_start(),
                            },
                        ),
                        army_type: subtype.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: amass_span.merge(&number.span()),
                    },
                })
            }
        },
        /* "<active player reference> amasses <creature subtype> <number>" is an active amass deed */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Amass,
                        #[cfg(feature = "spanned_tree")]
                        span: _amass_span,
                    },
                })),
                ParserNode::CreatureSubtype { subtype },
                ParserNode::Number { number },
            ] => ParserNode::DeedAmassActive { deed } => {
                Ok(ParserNode::DeedAmassActive {
                    deed: boseiju_tree::ability_tree::deed::amass::AmassActive {
                        player: player.clone(),
                        army_type: subtype.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&number.span()),
                    },
                })
            }
        },
        /* "<active player reference> amass <creature subtype> <number>" is an active amass deed.
         *
         * The bare infinitive is the inner clause of the causative "have <player> amass …". */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Amass,
                        #[cfg(feature = "spanned_tree")]
                        span: _amass_span,
                    },
                })),
                ParserNode::CreatureSubtype { subtype },
                ParserNode::Number { number },
            ] => ParserNode::DeedAmassActive { deed } => {
                Ok(ParserNode::DeedAmassActive {
                    deed: boseiju_tree::ability_tree::deed::amass::AmassActive {
                        player: player.clone(),
                        army_type: subtype.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&number.span()),
                    },
                })
            }
        },
        /* "<passive player reference> amasses <creature subtype> <number>" is a passive amass deed */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Amass,
                        #[cfg(feature = "spanned_tree")]
                        span: _amass_span,
                    },
                })),
                ParserNode::CreatureSubtype { subtype },
                ParserNode::Number { number },
            ] => ParserNode::DeedAmassPassive { deed } => {
                Ok(ParserNode::DeedAmassPassive {
                    deed: boseiju_tree::ability_tree::deed::amass::AmassPassive {
                        player: player.clone(),
                        army_type: subtype.clone(),
                        amount: number.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&number.span()),
                    },
                })
            }
        },
        /* "<passive player reference> amass <creature subtype> <number>" is a passive amass deed */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Amass,
                        #[cfg(feature = "spanned_tree")]
                        span: _amass_span,
                    },
                })),
                ParserNode::CreatureSubtype { subtype },
                ParserNode::Number { number },
            ] => ParserNode::DeedAmassPassive { deed } => {
                Ok(ParserNode::DeedAmassPassive {
                    deed: boseiju_tree::ability_tree::deed::amass::AmassPassive {
                        player: player.clone(),
                        army_type: subtype.clone(),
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
