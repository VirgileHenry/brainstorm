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

/// The card states that only a creature can be in, paired with the creature state node
/// they build.
fn creature_state(card_state: &intermediate::CardState) -> Option<state::CreatureState> {
    match card_state {
        intermediate::CardState::Attacking {
            #[cfg(feature = "spanned_tree")]
            span,
            ..
        } => Some(state::CreatureState::Attacking {
            #[cfg(feature = "spanned_tree")]
            span: *span,
        }),
        intermediate::CardState::Blocking {
            #[cfg(feature = "spanned_tree")]
            span,
            ..
        } => Some(state::CreatureState::Blocking {
            #[cfg(feature = "spanned_tree")]
            span: *span,
        }),
        intermediate::CardState::Equipped {
            #[cfg(feature = "spanned_tree")]
            span,
            ..
        } => Some(state::CreatureState::Equipped {
            #[cfg(feature = "spanned_tree")]
            span: *span,
        }),
        _ => None,
    }
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    let states = [
        intermediate::CardState::Attacking {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::CardState::Blocking {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::CardState::Equipped {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ];

    /* "<creature passive> is <creature state>" is a creature has state condition */
    super::copula_ids().into_iter().flat_map(move |copula_id| {
        states.into_iter().map(move |card_state| ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CreaturePassive {
                    creature: Default::default(),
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
                    ParserNode::CreaturePassive { creature },
                    ParserNode::LexerToken(
                        Token::EnglishVerb(intermediate::TensedEnglishVerb {
                            token: intermediate::EnglishVerb::Be { .. },
                            tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                        })
                        | Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS { .. }),
                    ),
                    ParserNode::LexerToken(Token::CardState(card_state)),
                ] => Ok(ParserNode::Condition {
                    condition: conditional::Condition::CreatureHasState(conditional::ConditionCreatureHasState {
                        creature: creature.clone(),
                        state: creature_state(card_state).ok_or("Provided tokens do not match rule definition")?,
                        has_state: true,
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(&card_state.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
    })
}
