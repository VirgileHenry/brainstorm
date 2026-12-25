//! "<player> ha(s|ve) no maximum hand size" and "your maximum hand size is <number>".
//!
//! Maximum hand size is a rule (CR 402.2), so both wordings reduce straight to a
//! [`ParserNode::ContinuousEffectKind`] holding a `ModifyRuleEffect`, the way
//! the "<creature> can't <action>" rules next door do -- a rule modification is
//! already expected there, so no intermediate parser node is needed. See D-068.

use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::continuous_effect;
use boseiju_tree::ability_tree::continuous_effect::modify_rules::maximum_hand_size;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Wraps a player and their new maximum hand size into the continuous effect.
///
/// The span runs from the player to the size, which is the whole clause in both
/// wordings: "you" to "size" in one, "your" to the number in the other.
fn maximum_hand_size_of(
    player: &boseiju_tree::ability_tree::player::ActivePlayerReference,
    size: maximum_hand_size::MaximumHandSize,
    #[cfg(feature = "spanned_tree")] span: boseiju_span::Span,
) -> ParserNode {
    ParserNode::ContinuousEffectKind {
        kind: continuous_effect::ContinuousEffectKind::ModifyRule(
            continuous_effect::modify_rules::ModifyRuleEffect::MaximumHandSize(maximum_hand_size::MaximumHandSizeEffect {
                player: player.clone(),
                size,
                #[cfg(feature = "spanned_tree")]
                span,
            }),
        ),
    }
}

/// The two tenses "have" is written in: "**you have** no maximum hand size"
/// against "**each opponent has** no maximum hand size". The tense is part of
/// the id a rule is keyed on, so the rule is generated once per tense.
fn have_verbs() -> impl Iterator<Item = intermediate::TensedEnglishVerb> {
    [
        boseiju_lexer::Tense::BaseForm,
        boseiju_lexer::Tense::ThirdPersonSingularPresent,
    ]
    .into_iter()
    .map(|tense| intermediate::TensedEnglishVerb {
        token: intermediate::EnglishVerb::Have {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        tense,
    })
}

pub fn rules() -> impl Iterator<Item = ParserRule> {
    have_verbs()
        .map(|have| {
            /* "<player> ha(s|ve) no maximum hand size" is a rule modification effect */
            rule! {
                [
                    ParserNode::PlayerActive { player },
                    /* The verb's tense decides the id and the pattern only binds it, hence
                     * the explicit id expression. */
                    ParserNode::LexerToken(Token::EnglishVerb(_))
                        = ParserNode::LexerToken(Token::EnglishVerb(have)),
                    ParserNode::LexerToken(Token::EnglishNegation(intermediate::EnglishNegation::No {
                        #[cfg(feature = "spanned_tree")]
                        span: no_span,
                    })),
                    ParserNode::LexerToken(Token::PlayerProperties(intermediate::PlayerProperties::MaximumHandSize {
                        #[cfg(feature = "spanned_tree")]
                        span: size_span,
                    })),
                ] => ParserNode::ContinuousEffectKind { kind } => {
                    Ok(maximum_hand_size_of(
                        player,
                        maximum_hand_size::MaximumHandSize::Unlimited(maximum_hand_size::NoMaximumHandSize {
                            #[cfg(feature = "spanned_tree")]
                            span: no_span.merge(size_span),
                        }),
                        #[cfg(feature = "spanned_tree")]
                        player.span().merge(size_span),
                    ))
                }
            }
        })
        .chain([
            /* "your maximum hand size is <number>" is a rule modification effect.
             * The possessive names the player the same way "your library" does in
             * `rules/zone.rs`: the owner of the property is you. */
            rule! {
                [
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                        #[cfg(feature = "spanned_tree")]
                        span: owner_span,
                    })),
                    ParserNode::LexerToken(Token::PlayerProperties(intermediate::PlayerProperties::MaximumHandSize {
                        /* The clause's span runs from "your" to the number, so the words
                         * between them add nothing to it. */
                        #[cfg(feature = "spanned_tree")]
                        span: _size_span,
                    })),
                    ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                        token: intermediate::EnglishVerb::Be {
                            #[cfg(feature = "spanned_tree")]
                            span: _be_span,
                        },
                        tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    })),
                    ParserNode::Number { number },
                ] => ParserNode::ContinuousEffectKind { kind } => {
                    Ok(maximum_hand_size_of(
                        &boseiju_tree::ability_tree::player::PlayerReference::You(
                            boseiju_tree::ability_tree::player::You {
                                #[cfg(feature = "spanned_tree")]
                                span: *owner_span,
                            },
                        ),
                        maximum_hand_size::MaximumHandSize::Exactly(number.clone()),
                        #[cfg(feature = "spanned_tree")]
                        owner_span.merge(&number.span()),
                    ))
                }
            },
        ])
}
