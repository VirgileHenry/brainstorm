use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::continuous_effect;
use boseiju_tree::ability_tree::state;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<passive spell> can't be countered" is a rule modification effect.
         *
         * Keyed on the spell, not on one way of naming it, so "this spell", "that spell",
         * "spells you cast" and "creature spells you control" are all the same rule. The state is
         * the same `StackObjectState` the condition "if that spell was countered" tests for. */
        rule! {
            [
                ParserNode::SpellPassive { spell },
                ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::Cant {
                    #[cfg(feature = "spanned_tree")]
                    span: _cant_span,
                })),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Be {
                        #[cfg(feature = "spanned_tree")]
                        span: _be_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::CardState(intermediate::CardState::Countered {
                    #[cfg(feature = "spanned_tree")]
                    span: countered_span,
                })),
            ] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(ParserNode::ContinuousEffectKind {
                    kind: continuous_effect::ContinuousEffectKind::ModifyRule(
                        continuous_effect::modify_rules::ModifyRuleEffect::StackObjectCantBeState(
                            continuous_effect::modify_rules::StackObjectCantBeStateEffect {
                                stack_obj: spell.clone(),
                                state: state::StackObjectState::Countered(state::CounteredState {
                                    #[cfg(feature = "spanned_tree")]
                                    span: *countered_span,
                                }),
                                #[cfg(feature = "spanned_tree")]
                                span: spell.span().merge(countered_span),
                            },
                        ),
                    ),
                })
            }
        },
    ]
    .into_iter()
}
