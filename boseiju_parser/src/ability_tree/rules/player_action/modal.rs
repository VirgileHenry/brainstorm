use crate::ability_tree::node::PlayerActionsInModal;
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
