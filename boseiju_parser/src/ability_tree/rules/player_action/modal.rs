use crate::ability_tree::node::PlayerActionsInModal;
use crate::ability_tree::node::SameModeAllowance;
use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Copies a mode list and appends one more mode to it.
///
/// Used by the left recursive mode joining rule. A modal action cannot hold more modes
/// than a node can hold children, so an over long list of modes is a rule that does not
/// apply rather than a panic.
fn append_mode(
    modes: &PlayerActionsInModal,
    mode: &boseiju_tree::ability_tree::ability::spell::SpellAbility,
) -> Result<PlayerActionsInModal, &'static str> {
    let mut all_modes = modes.modes.clone();
    all_modes
        .try_push(mode.clone())
        .map_err(|_| "Too many modes in a single modal action")?;

    Ok(PlayerActionsInModal {
        modes: all_modes,
        #[cfg(feature = "spanned_tree")]
        span: modes.span.merge(&mode.span()),
    })
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* A single mode is presented on its own line, introduced by a bullet. The dot
         * that ends it is not part of it: it separates this mode from the next one, and
         * on the last mode it is the dot that ends the whole ability. */
        rule! {
            [
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::NewLine {
                    #[cfg(feature = "spanned_tree")]
                    span: _newline_span,
                })),
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Bullet {
                    #[cfg(feature = "spanned_tree")]
                    span: _bullet_span,
                })),
                ParserNode::SpellAbility { ability },
            ] => ParserNode::PlayerActionInModal { mode } => {
                Ok(ParserNode::PlayerActionInModal { mode: ability.clone() })
            }
        },
        /* "<mode>" is a mode list of one. */
        rule! {
            [
                ParserNode::PlayerActionInModal { mode },
            ] => ParserNode::PlayerActionsInModal { modes } => {
                let mut list = boseiju_tree::HeapArrayVec::new();
                list.push(mode.clone());
                Ok(ParserNode::PlayerActionsInModal {
                    modes: PlayerActionsInModal {
                        modes: list,
                        #[cfg(feature = "spanned_tree")]
                        span: mode.span(),
                    },
                })
            }
        },
        /* "<mode list>. <mode>" continues a mode list with one more mode. Written as
         * left recursion over the list so that any number of modes chains, and so that
         * a mode boundary has exactly one derivation. */
        rule! {
            [
                ParserNode::PlayerActionsInModal { modes },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Dot {
                    #[cfg(feature = "spanned_tree")]
                    span: _dot_span,
                })),
                ParserNode::PlayerActionInModal { mode },
            ] => ParserNode::PlayerActionsInModal { modes } => {
                Ok(ParserNode::PlayerActionsInModal { modes: append_mode(modes, mode)? })
            }
        },
        /* "you may choose the same mode more than once" is the clause that lets a modal
         * action reuse a mode. It says nothing the modal action does not already record
         * in its flag, so it reduces to a node of its own only to be consumed by the
         * frame rule below. */
        rule! {
            [
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::You {
                    #[cfg(feature = "spanned_tree")]
                    span: you_span,
                })),
                ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::May {
                    #[cfg(feature = "spanned_tree")]
                    span: _may_span,
                })),
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    token: intermediate::PlayerAction::Choose {
                        #[cfg(feature = "spanned_tree")]
                        span: _choose_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: _the_span,
                })),
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Same {
                    #[cfg(feature = "spanned_tree")]
                    span: _same_span,
                })),
                ParserNode::LexerToken(Token::Mode(intermediate::Mode::Mode {
                    #[cfg(feature = "spanned_tree")]
                    span: _mode_span,
                })),
                ParserNode::LexerToken(Token::EnglishComparison(intermediate::EnglishComparison::More {
                    #[cfg(feature = "spanned_tree")]
                    span: _more_span,
                })),
                ParserNode::LexerToken(Token::EnglishComparison(intermediate::EnglishComparison::Than {
                    #[cfg(feature = "spanned_tree")]
                    span: _than_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Once {
                    #[cfg(feature = "spanned_tree")]
                    span: once_span,
                })),
            ] => ParserNode::SameModeAllowance { allowance } => {
                Ok(ParserNode::SameModeAllowance {
                    allowance: SameModeAllowance {
                        #[cfg(feature = "spanned_tree")]
                        span: you_span.merge(once_span),
                    },
                })
            }
        },
        /* "choose <number>. <same mode allowance>. <mode list>" is the same modal player
         * action as the dashed frame below, with the modes allowed to repeat. The count
         * is followed by a dot rather than a dash exactly when that clause is there. */
        rule! {
            [
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    token: intermediate::PlayerAction::Choose {
                        #[cfg(feature = "spanned_tree")]
                        span: choose_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::Number { number },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Dot {
                    #[cfg(feature = "spanned_tree")]
                    span: _count_dot_span,
                })),
                ParserNode::SameModeAllowance { allowance: _allowance },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Dot {
                    #[cfg(feature = "spanned_tree")]
                    span: _allowance_dot_span,
                })),
                ParserNode::PlayerActionsInModal { modes },
            ] => ParserNode::PlayerAction { action } => {
                Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Modal(
                        boseiju_tree::ability_tree::player_action::modal::ModalAction {
                            mode_count: number.clone(),
                            can_choose_same_mode: true,
                            modes: modes.modes.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: choose_span.merge(&modes.span),
                        },
                    ),
                })
            }
        },
        /* "choose <number> — <mode list>" is a modal player action. */
        rule! {
            [
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    token: intermediate::PlayerAction::Choose {
                        #[cfg(feature = "spanned_tree")]
                        span: choose_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::Number { number },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::LongDash {
                    #[cfg(feature = "spanned_tree")]
                    span: _dash_span,
                })),
                ParserNode::PlayerActionsInModal { modes },
            ] => ParserNode::PlayerAction { action } => {
                Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Modal(
                        boseiju_tree::ability_tree::player_action::modal::ModalAction {
                            mode_count: number.clone(),
                            can_choose_same_mode: false,
                            modes: modes.modes.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: choose_span.merge(&modes.span),
                        },
                    ),
                })
            }
        },
    ]
    .into_iter()
}
