use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/* The deed of copying a spell on the stack, the stack sibling of `deed/counter.rs`: it takes the
 * same spell reference, and the same two participants, so the five rules below are that module's
 * five with one difference. "counter"/"counters" is a single untensed token, where "copy"/"copies"
 * is a tensed `PlayerAction`, so the wordings are told apart by the tense as well as by the shape:
 * the imperative "copy target instant or sorcery spell" writes no subject, "a player copies a
 * spell" writes one and agrees with it, and "you copy a spell" writes one and does not. */
pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<active spell>" is a copied spell, as in "copy target instant or sorcery spell" */
        rule! {
            [ParserNode::SpellActive { spell }] => ParserNode::CopiedSpell { spell } => {
                Ok(ParserNode::CopiedSpell {
                    spell: boseiju_tree::ability_tree::deed::copy::CopiedSpell::ActiveSpell(spell.clone()),
                })
            }
        },
        /* "<passive spell>" is a copied spell, as in "whenever you copy a spell" */
        rule! {
            [ParserNode::SpellPassive { spell }] => ParserNode::CopiedSpell { spell } => {
                Ok(ParserNode::CopiedSpell {
                    spell: boseiju_tree::ability_tree::deed::copy::CopiedSpell::PassiveSpell(spell.clone()),
                })
            }
        },
        /* "copy <copied spell>" is an active copy deed with an implicit "you" */
        rule! {
            [
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::PlayerAction::Copy {
                        #[cfg(feature = "spanned_tree")]
                        span: copy_span,
                    },
                })),
                ParserNode::CopiedSpell { spell },
            ] => ParserNode::DeedCopyActive { deed } => {
                Ok(ParserNode::DeedCopyActive {
                    deed: boseiju_tree::ability_tree::deed::copy::CopyActive {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: copy_span.empty_at_start(),
                            },
                        ),
                        spell: spell.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: copy_span.merge(&spell.span()),
                    },
                })
            }
        },
        /* "<active player reference> copies <copied spell>" is an active copy deed */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::PlayerAction::Copy {
                        #[cfg(feature = "spanned_tree")]
                        span: _copy_span,
                    },
                })),
                ParserNode::CopiedSpell { spell },
            ] => ParserNode::DeedCopyActive { deed } => {
                Ok(ParserNode::DeedCopyActive {
                    deed: boseiju_tree::ability_tree::deed::copy::CopyActive {
                        player: player.clone(),
                        spell: spell.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&spell.span()),
                    },
                })
            }
        },
        /* "<passive player reference> copies <copied spell>" is a passive copy deed,
         * as in "whenever a player copies a spell" */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::PlayerAction::Copy {
                        #[cfg(feature = "spanned_tree")]
                        span: _copy_span,
                    },
                })),
                ParserNode::CopiedSpell { spell },
            ] => ParserNode::DeedCopyPassive { deed } => {
                Ok(ParserNode::DeedCopyPassive {
                    deed: boseiju_tree::ability_tree::deed::copy::CopyPassive {
                        player: player.clone(),
                        spell: spell.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&spell.span()),
                    },
                })
            }
        },
        /* "<passive player reference> copy <copied spell>" is a passive copy deed too: the
         * second person does not agree, so "whenever you copy a spell" writes the bare form
         * where "whenever a player copies a spell" writes the third person one above. */
        rule! {
            [
                ParserNode::PlayerPassive { player },
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::PlayerAction::Copy {
                        #[cfg(feature = "spanned_tree")]
                        span: _copy_span,
                    },
                })),
                ParserNode::CopiedSpell { spell },
            ] => ParserNode::DeedCopyPassive { deed } => {
                Ok(ParserNode::DeedCopyPassive {
                    deed: boseiju_tree::ability_tree::deed::copy::CopyPassive {
                        player: player.clone(),
                        spell: spell.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&spell.span()),
                    },
                })
            }
        },
    ]
    .into_iter()
}
