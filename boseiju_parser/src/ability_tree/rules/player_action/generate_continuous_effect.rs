use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<forward duration>, <continuous effect>" makes a generated continuous effect.
         *
         * Keyed on the duration *node*, not on one spelling of the duration token, so every
         * duration the grammar can build closes an effect. */
        rule! {
            [
                ParserNode::ForwardDuration { duration },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::ContinuousEffect { effect },
            ] => ParserNode::PlayerAction { action } => {
                Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::GenerateContinuousEffect(
                        boseiju_tree::ability_tree::player_action::generate_continuous_effect::GenerateContinuousEffect {
                            effect: effect.clone(),
                            duration: duration.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: duration.span().merge(&effect.span()),
                        },
                    ),
                })
            }
        },
        /* "<continuous effect> <forward duration>" makes a generated continuous effect. */
        rule! {
            [
                ParserNode::ContinuousEffect { effect },
                ParserNode::ForwardDuration { duration },
            ] => ParserNode::PlayerAction { action } => {
                Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::GenerateContinuousEffect(
                        boseiju_tree::ability_tree::player_action::generate_continuous_effect::GenerateContinuousEffect {
                            effect: effect.clone(),
                            duration: duration.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: effect.span().merge(&duration.span()),
                        },
                    ),
                })
            }
        },
    ]
    .into_iter()
}
