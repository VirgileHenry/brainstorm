use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::continuous_effect;
use boseiju_tree::ability_tree::number;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Wraps a player and a count into the continuous effect that raises their
/// land-play allowance.
///
/// Every wording of this family produces the same shape, only the count
/// differs, so the span of the effect is the span of the whole clause the rule
/// read.
fn additional_land_plays(
    player: boseiju_tree::ability_tree::player::ActivePlayerReference,
    count: number::Number,
    #[cfg(feature = "spanned_tree")] span: boseiju_span::Span,
) -> ParserNode {
    ParserNode::ContinuousEffectKind {
        kind: continuous_effect::ContinuousEffectKind::ModifyRule(
            continuous_effect::modify_rules::ModifyRuleEffect::AdditionalLandPlays(
                continuous_effect::modify_rules::AdditionalLandPlaysEffect {
                    player,
                    count,
                    #[cfg(feature = "spanned_tree")]
                    span,
                },
            ),
        ),
    }
}

/// "<active player> may play <n> additional land(s)" raises a land-play
/// allowance.
///
/// It is not the permission `deed_may_happen.rs` builds beside it: playing a
/// land is already legal, and what this wording changes is how many times it
/// may be done in a turn. The clause is read whole for the same reason the
/// permissions are -- the modal auxiliary sits between the subject and the
/// verb, so there is no play deed underneath it to decorate (D-117) -- and the
/// land is not read as an object at all, because "additional land" names a
/// number of extra plays rather than any land on the board.
///
/// No duration and no turn scope is read here. "you may play an additional
/// land this turn." writes a duration, which the generated continuous effect
/// above this one carries, and "you may play an additional land on each of
/// your turns." writes a trailing turn clause that `continuous_effect.rs`
/// reads into the wrapping effect's condition.
pub fn rules() -> impl Iterator<Item = ParserRule> {
    [
        /* "<active player> may play an additional land" is the singular wording, as in
         * "you may play an additional land on each of your turns." (Exploration).
         *
         * The article is the count: one extra play. The number node it stands for is built
         * over the article's own span, which is the only text that says "one". */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::May {
                    #[cfg(feature = "spanned_tree")]
                    span: _may_span,
                })),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Play,
                        #[cfg(feature = "spanned_tree")]
                        span: _play_span,
                    },
                })),
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::An {
                    #[cfg(feature = "spanned_tree")]
                    span: an_span,
                })),
                ParserNode::LexerToken(Token::AdverbialAdditive(intermediate::AdverbialAdditive::Additional {
                    #[cfg(feature = "spanned_tree")]
                    span: _additional_span,
                })),
                ParserNode::LexerToken(Token::CardType(boseiju_lexer::terminal::CardType {
                    card_type: mtg_data::CardType::Land,
                    #[cfg(feature = "spanned_tree")]
                    span: land_span,
                })),
            ] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(additional_land_plays(
                    player.clone(),
                    number::Number::Flat(number::FlatNumber {
                        number: 1,
                        #[cfg(feature = "spanned_tree")]
                        span: *an_span,
                    }),
                    #[cfg(feature = "spanned_tree")]
                    player.span().merge(land_span),
                ))
            }
        },
        /* "<active player> may play <number> additional lands" is the counted wording, as in
         * "you may play two additional lands on each of your turns." (Azusa, Lost but
         * Seeking), "you may play up to three additional lands this turn." (Summer Bloom) and
         * "you may play x additional lands this turn." (Nahiri's Lithoforming).
         *
         * One rule covers all three because `Number` already reads a literal, an "up to"
         * bound and an X alike. */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::May {
                    #[cfg(feature = "spanned_tree")]
                    span: _may_span,
                })),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    tense: boseiju_lexer::Tense::BaseForm,
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Play,
                        #[cfg(feature = "spanned_tree")]
                        span: _play_span,
                    },
                })),
                ParserNode::Number { number },
                ParserNode::LexerToken(Token::AdverbialAdditive(intermediate::AdverbialAdditive::Additional {
                    #[cfg(feature = "spanned_tree")]
                    span: _additional_span,
                })),
                ParserNode::LexerToken(Token::CardType(boseiju_lexer::terminal::CardType {
                    card_type: mtg_data::CardType::Land,
                    #[cfg(feature = "spanned_tree")]
                    span: land_span,
                })),
            ] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(additional_land_plays(
                    player.clone(),
                    number.clone(),
                    #[cfg(feature = "spanned_tree")]
                    player.span().merge(land_span),
                ))
            }
        },
    ]
    .into_iter()
}
