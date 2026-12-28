//! Rules for the choose-a-player deed.
//!
//! "as ~ enters, choose an opponent.", "choose target player.", "each player chooses an
//! opponent." The object of the verb is a player reference, which is what separates these
//! sentences from `deed/choose.rs` -- that one chooses a *characteristic* of a card, and a
//! player is not one.
//!
//! Both voices of the chosen player are written: "choose an opponent." counts one
//! passively, "choose target opponent." targets one. They are two nodes in the parser, so
//! each chooser wording below is spelled once per voice it is attested with, and the deed
//! records which one it got in its
//! [`boseiju_tree::ability_tree::deed::choose_player::ChosenPlayer`] child. Everything the
//! player rules already build comes free either way, including the qualified wordings
//! ("an opponent you don't control") the bare examples do not show.

use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = ParserRule> {
    [
        /* "choose <passive player>" is an active choose-player deed with an implicit "you",
         * the bare imperative every other deed gives the base form of its verb. */
        rule! {
            [
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::PlayerAction::Choose {
                        #[cfg(feature = "spanned_tree")]
                        span: choose_span,
                    },
                })),
                ParserNode::PlayerPassive { player },
            ] => ParserNode::DeedChoosePlayerActive { deed } => {
                Ok(ParserNode::DeedChoosePlayerActive {
                    deed: boseiju_tree::ability_tree::deed::choose_player::ChoosePlayer {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: choose_span.empty_at_start(),
                            },
                        ),
                        chosen: boseiju_tree::ability_tree::deed::choose_player::ChosenPlayer::Passive(
                            player.clone(),
                        ),
                        #[cfg(feature = "spanned_tree")]
                        span: choose_span.merge(&player.span()),
                    },
                })
            }
        },
        /* "choose <active player>", the same imperative over a targeted player: "choose
         * target opponent.", "choose two target players." */
        rule! {
            [
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::PlayerAction::Choose {
                        #[cfg(feature = "spanned_tree")]
                        span: choose_span,
                    },
                })),
                ParserNode::PlayerActive { player },
            ] => ParserNode::DeedChoosePlayerActive { deed } => {
                Ok(ParserNode::DeedChoosePlayerActive {
                    deed: boseiju_tree::ability_tree::deed::choose_player::ChoosePlayer {
                        player: boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: choose_span.empty_at_start(),
                            },
                        ),
                        chosen: boseiju_tree::ability_tree::deed::choose_player::ChosenPlayer::Active(
                            player.clone(),
                        ),
                        #[cfg(feature = "spanned_tree")]
                        span: choose_span.merge(&player.span()),
                    },
                })
            }
        },
        /* "<active player> chooses <passive player>", as in "target player chooses an
         * opponent". */
        rule! {
            [
                ParserNode::PlayerActive { player: chooser },
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::PlayerAction::Choose {
                        #[cfg(feature = "spanned_tree")]
                        span: _choose_span,
                    },
                })),
                ParserNode::PlayerPassive { player },
            ] => ParserNode::DeedChoosePlayerActive { deed } => {
                Ok(ParserNode::DeedChoosePlayerActive {
                    deed: boseiju_tree::ability_tree::deed::choose_player::ChoosePlayer {
                        player: chooser.clone(),
                        chosen: boseiju_tree::ability_tree::deed::choose_player::ChosenPlayer::Passive(
                            player.clone(),
                        ),
                        #[cfg(feature = "spanned_tree")]
                        span: chooser.span().merge(&player.span()),
                    },
                })
            }
        },
        /* "<passive player> chooses <passive player>", as in "each player chooses an
         * opponent" -- "each player" counts passively, the same way `deed/choose.rs` spells
         * the two voices of its own subject. */
        rule! {
            [
                ParserNode::PlayerPassive { player: chooser },
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::PlayerAction::Choose {
                        #[cfg(feature = "spanned_tree")]
                        span: _choose_span,
                    },
                })),
                ParserNode::PlayerPassive { player },
            ] => ParserNode::DeedChoosePlayerPassive { deed } => {
                Ok(ParserNode::DeedChoosePlayerPassive {
                    deed: boseiju_tree::ability_tree::deed::choose_player::ChoosePlayer {
                        player: chooser.clone(),
                        chosen: boseiju_tree::ability_tree::deed::choose_player::ChosenPlayer::Passive(
                            player.clone(),
                        ),
                        #[cfg(feature = "spanned_tree")]
                        span: chooser.span().merge(&player.span()),
                    },
                })
            }
        },
    ]
    .into_iter()
}
