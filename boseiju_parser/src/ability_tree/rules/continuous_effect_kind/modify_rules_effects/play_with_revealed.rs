//! "<player> play(s) with <revealed object> revealed".
//!
//! Which objects a player may see is a rule, not a characteristic of the
//! permanent saying so, hence a
//! [`boseiju_tree::ability_tree::continuous_effect::modify_rules::PlayWithRevealedEffect`]
//! reduced straight to a [`ParserNode::ContinuousEffectKind`], the way
//! `maximum_hand_size.rs` next door does. See D-193.
//!
//! The subject is elided in the one-player wording ("play with the top card of
//! your library revealed." means *you* play with it revealed) and explicit in
//! the others ("players play with their hands revealed.", "your opponents play
//! with their hands revealed."), which is the implicit-"you"/explicit-player
//! pair `deed/draw.rs` writes as two rules over one node.
//!
//! What stays revealed is the [`ParserNode::RevealedObject`] the reveal deed
//! already builds, so the card wording ("the top card of your library") and the
//! zone wording ("their hands") cost nothing here.

use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::continuous_effect;
use boseiju_tree::ability_tree::continuous_effect::modify_rules::play_with_revealed;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Wraps a player and what they keep revealed into the continuous effect.
///
/// The span runs from the subject -- the elided "you" has none of its own, so
/// from the verb -- to the word "revealed", which closes the clause in every
/// wording.
fn play_with_revealed(
    player: boseiju_tree::ability_tree::player::ActivePlayerReference,
    revealed: &boseiju_tree::ability_tree::deed::reveal::RevealedObject,
    #[cfg(feature = "spanned_tree")] span: boseiju_span::Span,
) -> ParserNode {
    ParserNode::ContinuousEffectKind {
        kind: continuous_effect::ContinuousEffectKind::ModifyRule(
            continuous_effect::modify_rules::ModifyRuleEffect::PlayWithRevealed(play_with_revealed::PlayWithRevealedEffect {
                player,
                revealed: revealed.clone(),
                #[cfg(feature = "spanned_tree")]
                span,
            }),
        ),
    }
}

/// The two agreements "play" is written in: "**players play** with their hands
/// revealed" against "**each player plays** with their hand revealed". The
/// tense is part of the id a rule is keyed on, so the explicit-subject rule is
/// generated once per tense.
fn play_verbs() -> impl Iterator<Item = intermediate::TensedKeywordAction> {
    [
        boseiju_lexer::Tense::BaseForm,
        boseiju_lexer::Tense::ThirdPersonSingularPresent,
    ]
    .into_iter()
    .map(|tense| intermediate::TensedKeywordAction {
        tense,
        token: intermediate::KeywordAction {
            keyword_action: mtg_data::KeywordAction::Play,
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    })
}

pub fn rules() -> impl Iterator<Item = ParserRule> {
    play_verbs()
        .map(|play| {
            /* "<player> play(s) with <revealed object> revealed" is a rule modification
             * effect */
            rule! {
                [
                    ParserNode::PlayerActive { player },
                    /* The verb's tense decides the id and the pattern only binds it, hence
                     * the explicit id expression. */
                    ParserNode::LexerToken(Token::KeywordAction(_))
                        = ParserNode::LexerToken(Token::KeywordAction(play)),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::With {
                        #[cfg(feature = "spanned_tree")]
                        span: _with_span,
                    })),
                    ParserNode::RevealedObject { revealed },
                    ParserNode::LexerToken(Token::CardState(intermediate::CardState::Revealed {
                        #[cfg(feature = "spanned_tree")]
                        span: revealed_span,
                    })),
                ] => ParserNode::ContinuousEffectKind { kind } => {
                    Ok(play_with_revealed(
                        player.clone(),
                        revealed,
                        #[cfg(feature = "spanned_tree")]
                        player.span().merge(revealed_span),
                    ))
                }
            }
        })
        .chain([
            /* "play with <revealed object> revealed" is the same effect with an implicit
             * "you": the player whose turn-by-turn play the sentence describes is the
             * controller of the ability. */
            rule! {
                [
                    ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                        tense: boseiju_lexer::Tense::BaseForm,
                        token: intermediate::KeywordAction {
                            keyword_action: mtg_data::KeywordAction::Play,
                            #[cfg(feature = "spanned_tree")]
                            span: play_span,
                        },
                    })),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::With {
                        #[cfg(feature = "spanned_tree")]
                        span: _with_span,
                    })),
                    ParserNode::RevealedObject { revealed },
                    ParserNode::LexerToken(Token::CardState(intermediate::CardState::Revealed {
                        #[cfg(feature = "spanned_tree")]
                        span: revealed_span,
                    })),
                ] => ParserNode::ContinuousEffectKind { kind } => {
                    Ok(play_with_revealed(
                        boseiju_tree::ability_tree::player::PlayerReference::You(boseiju_tree::ability_tree::player::You {
                            #[cfg(feature = "spanned_tree")]
                            span: play_span.empty_at_start(),
                        }),
                        revealed,
                        #[cfg(feature = "spanned_tree")]
                        play_span.merge(revealed_span),
                    ))
                }
            },
        ])
}
