//! "[<player>] gain(s) control of <permanent>".
//!
//! A control-change effect is a continuous effect [CR 613.1b, layer 2], so it lands in the
//! [`continuous_effect::ContinuousEffectKind`] slot rather than among the deeds, and that is
//! what makes the shapes the corpus writes one construction instead of several: a bare
//! continuous effect becomes a static ability ("you control enchanted creature" is the same
//! statement by another route), and one followed by a duration becomes a generated effect
//! ("gain control of target creature until end of turn.", 60-odd printings). Neither the
//! duration nor the "for as long as <condition>" tail is consumed here --
//! `rules/continuous_effect.rs` and `rules/player_action/generate_continuous_effect.rs` already
//! close an effect both ways, and `rules/time.rs` reads "this turn" forwards.
//!
//! The controller is a prefix rather than a field the construction may omit. "gain control of
//! target creature." names "you" by leaving it out, which is the implicit subject
//! `rules/deed/draw.rs` writes back as an empty [`player::You`]; "target player gains control of
//! ~." names one. Both spellings use the *same* `Gain` token, because `gain` and `gains` lex to
//! the tenseless [`intermediate::AmbiguousToken::Gain`], so the two rules differ only in whether
//! a player reference precedes it.

use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::continuous_effect::gain_control;
use boseiju_tree::ability_tree::player;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "gain control of <permanent>" is a control change to an implicit "you":
         * "gain control of target creature.", "gain control of all permanents you own." */
        rule! {
            [
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Gain {
                    #[cfg(feature = "spanned_tree")]
                    span: gain_span,
                })),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::EnglishVerb::Control {
                        #[cfg(feature = "spanned_tree")]
                        span: _control_span,
                    },
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: _of_span,
                })),
                ParserNode::PermanentActive { permanent },
            ] => ParserNode::GainControlEffect { effect } => {
                Ok(ParserNode::GainControlEffect {
                    effect: gain_control::GainControlEffect {
                        controller: player::PlayerReference::You(player::You {
                            #[cfg(feature = "spanned_tree")]
                            span: gain_span.empty_at_start(),
                        }),
                        object: permanent.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: gain_span.merge(&permanent.span()),
                    },
                })
            }
        },
        /* "<active player reference> gains control of <permanent>" names the new controller:
         * "target player gains control of ~.", "that player gains control of this creature." */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Gain {
                    #[cfg(feature = "spanned_tree")]
                    span: _gain_span,
                })),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::EnglishVerb::Control {
                        #[cfg(feature = "spanned_tree")]
                        span: _control_span,
                    },
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: _of_span,
                })),
                ParserNode::PermanentActive { permanent },
            ] => ParserNode::GainControlEffect { effect } => {
                Ok(ParserNode::GainControlEffect {
                    effect: gain_control::GainControlEffect {
                        controller: player.clone(),
                        object: permanent.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&permanent.span()),
                    },
                })
            }
        },
    ]
    .into_iter()
    .chain(control_rules())
}

/// "<player> control(s) <permanent>" states the control change rather than granting it:
/// "you control enchanted creature." (41 printings), "the monarch controls enchanted creature.",
/// "another player controls enchanted creature". It is the same control-change effect
/// "gain control of <permanent>" builds -- an aura that reads "you control enchanted creature"
/// is doing nothing a "gain control of" wording would not -- so it reduces to the same node and
/// reaches a static ability through [`crate::ability_tree::rules::continuous_effect`] the same
/// way.
///
/// Two rules, one per tense, because the subject decides which one the text writes: "you
/// control" but "the monarch controls". The condition reading of the very same words lives in
/// `rules/conditional/player_control_permanent.rs` and is keyed on the passive object nodes, so
/// the two never compete for the same derivation.
fn control_rules() -> [crate::ability_tree::rules::ParserRule; 2] {
    [
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::EnglishVerb::Control {
                        #[cfg(feature = "spanned_tree")]
                        span: _control_span,
                    },
                })),
                ParserNode::PermanentActive { permanent },
            ] => ParserNode::GainControlEffect { effect } => {
                Ok(ParserNode::GainControlEffect {
                    effect: gain_control::GainControlEffect {
                        controller: player.clone(),
                        object: permanent.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&permanent.span()),
                    },
                })
            }
        },
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    token: intermediate::EnglishVerb::Control {
                        #[cfg(feature = "spanned_tree")]
                        span: _control_span,
                    },
                })),
                ParserNode::PermanentActive { permanent },
            ] => ParserNode::GainControlEffect { effect } => {
                Ok(ParserNode::GainControlEffect {
                    effect: gain_control::GainControlEffect {
                        controller: player.clone(),
                        object: permanent.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: player.span().merge(&permanent.span()),
                    },
                })
            }
        },
    ]
}
