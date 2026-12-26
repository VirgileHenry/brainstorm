//! "prevent <amount> <kind> damage that would be dealt [to <receiver>] [by <source>]".
//!
//! Damage prevention is a continuous effect [CR 615], so it lands in the
//! [`continuous_effect::ContinuousEffectKind`] slot rather than among the deeds, and that is
//! what makes the two shapes the corpus writes one construction instead of two: a bare
//! continuous effect becomes a static ability ("prevent all damage that would be dealt to ~."
//! on Dawn Elemental), and one followed by a duration becomes a generated effect ("prevent all
//! damage that would be dealt to target creature this turn." on a spell). Neither the duration
//! nor the "as long as <condition>" tail is consumed here -- `rules/continuous_effect.rs` and
//! `rules/player_action/generate_continuous_effect.rs` already close an effect both ways, and
//! `rules/time.rs` reads "this turn" forwards as "until end of turn".
//!
//! The two participants are suffix rules over the finished effect rather than alternatives
//! inside the construction, for the reason `deed/move_card.rs` gives for its "under <player>'s
//! control" clause: the clause follows the whole effect however the effect was spelled, so one
//! rule per clause beats one rule per combination. It is also what makes "prevent all combat
//! damage that would be dealt this turn." -- which names neither participant -- the base case
//! rather than a special case.

use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::continuous_effect::prevent_damage;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    let amount_rules = vec![
        /* "all", as in "prevent all damage that would be dealt to you." */
        rule! {
            [
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
            ] => ParserNode::PreventedDamageAmount { amount } => {
                Ok(ParserNode::PreventedDamageAmount {
                    amount: prevent_damage::PreventedDamageAmount::All {
                        #[cfg(feature = "spanned_tree")]
                        span: *span,
                    },
                })
            }
        },
        /* "the next <number>", as in "prevent the next 2 damage that would be dealt to any
         * target this turn." -- a shield of a size rather than a blanket [CR 615.3]. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: _the_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Next {
                    #[cfg(feature = "spanned_tree")]
                    span: _next_span,
                })),
                ParserNode::Number { number },
            ] => ParserNode::PreventedDamageAmount { amount } => {
                Ok(ParserNode::PreventedDamageAmount {
                    amount: prevent_damage::PreventedDamageAmount::Next(number.clone()),
                })
            }
        },
    ];

    /* "prevent <amount> <damage kind> that would be dealt" is a prevention effect naming no
     * participant: "prevent all combat damage that would be dealt this turn."
     *
     * Generated over every damage kind because the kind decides the token's id while the
     * pattern only binds it, and which kinds a card may prevent is a matter of which kinds of
     * damage exist, not of grammar. */
    let construction = boseiju_lexer::terminal::DamageKind::all().map(|damage_kind| {
        rule! {
            [
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::PlayerAction::Prevent {
                        #[cfg(feature = "spanned_tree")]
                        span: prevent_span,
                    },
                })),
                ParserNode::PreventedDamageAmount { amount },
                /* The id depends on which damage kind this rule was generated for, and the
                 * pattern below only binds it -- hence the explicit id expression. */
                ParserNode::LexerToken(Token::DamageKind(damage_kind))
                    = ParserNode::LexerToken(Token::DamageKind(damage_kind)),
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                    #[cfg(feature = "spanned_tree")]
                    span: _that_span,
                })),
                ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::Would {
                    #[cfg(feature = "spanned_tree")]
                    span: _would_span,
                })),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::EnglishVerb::Be {
                        #[cfg(feature = "spanned_tree")]
                        span: _be_span,
                    },
                })),
                ParserNode::LexerToken(Token::ActionKeyword(intermediate::TensedActionKeyword {
                    tense: boseiju_lexer::Tense::SimplePast,
                    token: intermediate::ActionKeyword::Deal {
                        #[cfg(feature = "spanned_tree")]
                        span: dealt_span,
                    },
                })),
            ] => ParserNode::PreventDamageEffect { effect } => {
                Ok(ParserNode::PreventDamageEffect {
                    effect: prevent_damage::PreventDamageEffect {
                        amount: amount.clone(),
                        kind: damage_kind.clone(),
                        to: None,
                        by: None,
                        #[cfg(feature = "spanned_tree")]
                        span: prevent_span.merge(dealt_span),
                    },
                })
            }
        }
    });

    let participants = vec![
        /* "<prevention effect> to <damage receiver>" says who the damage would have been dealt
         * to: "... that would be dealt to you.", "... that would be dealt to any target." */
        rule! {
            [
                ParserNode::PreventDamageEffect { effect },
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To {
                    #[cfg(feature = "spanned_tree")]
                    span: _to_span,
                })),
                ParserNode::DamageReceiver { receiver },
            ] => ParserNode::PreventDamageEffect { effect } => {
                Ok(ParserNode::PreventDamageEffect {
                    effect: prevent_damage::PreventDamageEffect {
                        to: Some(receiver.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: effect.span().merge(&receiver.span()),
                        ..effect.clone()
                    },
                })
            }
        },
        /* "<prevention effect> by <active card>" says what would have dealt the damage:
         * "... that would be dealt by enchanted creature." */
        rule! {
            [
                ParserNode::PreventDamageEffect { effect },
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::By {
                    #[cfg(feature = "spanned_tree")]
                    span: _by_span,
                })),
                ParserNode::CardActive { card },
            ] => ParserNode::PreventDamageEffect { effect } => {
                Ok(ParserNode::PreventDamageEffect {
                    effect: prevent_damage::PreventDamageEffect {
                        by: Some(card.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: effect.span().merge(&card.span()),
                        ..effect.clone()
                    },
                })
            }
        },
    ];

    amount_rules.into_iter().chain(construction).chain(participants)
}
