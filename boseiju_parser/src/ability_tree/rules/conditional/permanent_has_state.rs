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

/// The card states that describe a permanent, paired with the permanent state node they build.
///
/// "enchanted" joins the two status words here although it is not a status: having an Aura
/// attached [CR 303.4] is written in the same place and answers the same question, and the corpus
/// asks it of a permanent twenty-one times ("as long as this creature is enchanted, it gets
/// +2/+2", "whenever ~ attacks, if it's enchanted, exile target permanent"). It is deliberately
/// *not* given a specifier reading in `object_specifiers/state_specifiers.rs`, for the reason
/// `CreatureState::Equipped` is left out of that module: before a noun the word is the Aura naming
/// what it is attached to, which `AttachedCreature` already reads.
fn permanent_state(card_state: &intermediate::CardState) -> Option<state::PermanentState> {
    match card_state {
        intermediate::CardState::Enchanted {
            #[cfg(feature = "spanned_tree")]
            span,
            ..
        } => Some(state::PermanentState::Enchanted(state::PermanentEnchantedState {
            #[cfg(feature = "spanned_tree")]
            span: *span,
        })),
        intermediate::CardState::Tapped {
            #[cfg(feature = "spanned_tree")]
            span,
            ..
        } => Some(state::PermanentState::Tapped(state::PermanentTappedState {
            #[cfg(feature = "spanned_tree")]
            span: *span,
        })),
        intermediate::CardState::Untapped {
            #[cfg(feature = "spanned_tree")]
            span,
            ..
        } => Some(state::PermanentState::Untapped(state::PermanentUntappedState {
            #[cfg(feature = "spanned_tree")]
            span: *span,
        })),
        _ => None,
    }
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    let states = [
        intermediate::CardState::Tapped {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::CardState::Untapped {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::CardState::Enchanted {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ];

    /* "<permanent passive> is <permanent state>" is a permanent has state condition */
    super::copula_ids().into_iter().flat_map(move |copula_id| {
        states.into_iter().map(move |card_state| ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PermanentPassive {
                    permanent: Default::default(),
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
                    ParserNode::PermanentPassive { permanent },
                    ParserNode::LexerToken(
                        Token::EnglishVerb(intermediate::TensedEnglishVerb {
                            token: intermediate::EnglishVerb::Be { .. },
                            tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                        })
                        | Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS { .. }),
                    ),
                    ParserNode::LexerToken(Token::CardState(card_state)),
                ] => Ok(ParserNode::Condition {
                    condition: conditional::Condition::PermanentHasState(conditional::ConditionPermanentHasState {
                        permanent: permanent.clone(),
                        state: permanent_state(card_state).ok_or("Provided tokens do not match rule definition")?,
                        has_state: true,
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(&card_state.span()),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
    })
}
