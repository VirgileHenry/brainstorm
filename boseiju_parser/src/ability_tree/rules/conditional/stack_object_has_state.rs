use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::conditional;
use boseiju_tree::ability_tree::state;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The card states that describe a spell on the stack, paired with the stack object state
/// node they build.
fn stack_object_state(card_state: &intermediate::CardState) -> Option<state::StackObjectState> {
    match card_state {
        intermediate::CardState::Countered {
            #[cfg(feature = "spanned_tree")]
            span,
            ..
        } => Some(state::StackObjectState::Countered(state::CounteredState {
            #[cfg(feature = "spanned_tree")]
            span: *span,
        })),
        intermediate::CardState::Kicked {
            #[cfg(feature = "spanned_tree")]
            span,
            ..
        } => Some(state::StackObjectState::Kicked(state::KickedState {
            #[cfg(feature = "spanned_tree")]
            span: *span,
        })),
        intermediate::CardState::Bargained {
            #[cfg(feature = "spanned_tree")]
            span,
            ..
        } => Some(state::StackObjectState::Bargained(state::BargainedState {
            #[cfg(feature = "spanned_tree")]
            span: *span,
        })),
        intermediate::CardState::Foretold {
            #[cfg(feature = "spanned_tree")]
            span,
            ..
        } => Some(state::StackObjectState::Foretold(state::ForetoldState {
            #[cfg(feature = "spanned_tree")]
            span: *span,
        })),
        _ => None,
    }
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    let states = [
        intermediate::CardState::Countered {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::CardState::Kicked {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::CardState::Bargained {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::CardState::Foretold {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ];

    /* "<spell passive> is/was <stack object state>" is a stack object has state condition.
     * Every one of these states names an action already taken on the spell, so the present
     * and the past copula say the same thing about it: "this spell is countered" and
     * "if this spell was kicked" both assert the spell carries that state. */
    super::copula_ids()
        .into_iter()
        .chain(std::iter::once(super::past_copula_id()))
        .flat_map(move |copula_id| {
            states.into_iter().map(move |card_state| ParserRule {
                expanded: RuleLhs::new(&[
                    ParserNode::SpellPassive {
                        spell: Default::default(),
                    }
                    .id(),
                    copula_id,
                    ParserNode::LexerToken(Token::CardState(card_state)).id(),
                ]),
                merged: ParserNode::Condition {
                    condition: Default::default(),
                }
                .id(),
                reduction: |nodes: &[ParserNode]| match &nodes {
                    &[
                        ParserNode::SpellPassive { spell },
                        ParserNode::LexerToken(
                            Token::EnglishVerb(intermediate::TensedEnglishVerb {
                                token: intermediate::EnglishVerb::Be { .. },
                                ..
                            })
                            | Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS { .. }),
                        ),
                        ParserNode::LexerToken(Token::CardState(card_state)),
                    ] => Ok(ParserNode::Condition {
                        condition: conditional::Condition::StackObjectHasState(conditional::ConditionStackObjectHasState {
                            stack_obj: spell.clone(),
                            state: stack_object_state(card_state).ok_or("Provided tokens do not match rule definition")?,
                            has_state: true,
                            #[cfg(feature = "spanned_tree")]
                            span: spell.span().merge(&card_state.span()),
                        }),
                    }),
                    _ => Err("Provided tokens do not match rule definition"),
                },
                creation_loc: ParserRuleDeclarationLocation::here(),
            })
        })
}
