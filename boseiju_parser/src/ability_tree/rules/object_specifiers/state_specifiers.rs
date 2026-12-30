use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object;
use boseiju_tree::ability_tree::state;
use idris::Idris;

/// A status word used as a specifier on the noun that follows it: "tapped creature", "untapped
/// land", "each tapped land your opponents control".
///
/// Tapped and untapped are a permanent's status [CR 110.5], and the words are written before the
/// noun they restrict, so this is `TypeSpecifier`'s and `SupertypeSpecifier`'s shape rather than a
/// characteristic: no characteristic of the object is being read. The grammar had no reading for
/// either word in that position at all -- "destroy target tapped creature." died on "tapped" with
/// the deed still open.
///
/// Two layers, the same wiring as `supertype_specifiers`: the token makes a `StateSpecifier`, and
/// the `StateSpecifier` lifts into each object family's specifier enum. The families' existing
/// "<specifiers> <kind>" rules then place it, which is where English puts the word, so no
/// placement rule is needed.
///
/// Only the condition words that every permanent can be in lift into every family. "attacking" and
/// "blocking" are the same construction but are states only a creature can be in, so they get
/// their own node and lift into the creature family alone -- see `creature_state` below. The card
/// and spell families are left out for `supertype_specifiers`' reason, that "tapped <card type>
/// card" reaches this specifier transitively through `CardKind::Permanent`.
///
/// "enchanted" joins them, and it is the one word here that already had a reading. On an Aura,
/// "enchanted creature" is the creature that Aura is attached to and `AttachedCreature` parses it
/// -- but that reading is the subject of the Aura's own ability and carries no quantifier, so
/// "destroy target enchanted creature." (Aura Shards' cousins), "destroy each enchanted
/// permanent." and "creatures you control that are enchanted get +1/+1." (Three Dreams) had no
/// reading at all: the object never closed and the deed died on the final period. Those ask the
/// condition question this node is for -- does this permanent have an Aura attached [CR 303.4] --
/// of an object the ability names rather than of its own subject, so "enchanted" is a state
/// specifier beside "tapped". The cost is one more derivation for the bare "enchanted creature" of
/// an Aura, which both readings now cover; `AttachedCreature` is the specific one and stays.
///
/// The word also appears *after* the noun -- "enters tapped", "put it onto the battlefield
/// tapped" -- and that is a different construction, a status the object takes on rather than one
/// it is required to already be in. `replacement_effect/etb_replacement.rs` covers the first of
/// those; nothing covers the second yet.
fn permanent_state(card_state: &intermediate::CardState) -> Option<state::PermanentState> {
    match card_state {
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
        intermediate::CardState::Enchanted {
            #[cfg(feature = "spanned_tree")]
            span,
            ..
        } => Some(state::PermanentState::Enchanted(state::PermanentEnchantedState {
            #[cfg(feature = "spanned_tree")]
            span: *span,
        })),
        _ => None,
    }
}

/// The combat states only a creature can be in, paired with the creature state node they build.
/// `CreatureState::Equipped` is deliberately absent: "equipped creature" is the creature an
/// Equipment is attached to, which `AttachedCreature` already parses, so a specifier reading of
/// the word would only give that span a second derivation.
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
        _ => None,
    }
}

pub fn rules() -> impl Iterator<Item = ParserRule> {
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

    /* "<status word>" makes a state specifier.
     *
     * One rule per status word, because the id a rule is keyed on is the id of the *value* in the
     * token, not of the token family. The reduction is shared and reads the status back out of
     * whichever token matched. */
    let states_to_specifiers = states
        .into_iter()
        .map(|card_state| ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::CardState(card_state)).id()]),
            merged: ParserNode::StateSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LexerToken(Token::CardState(card_state))] => Ok(ParserNode::StateSpecifier {
                    specifier: object::specified_object::StateSpecifier {
                        state: Box::new(permanent_state(card_state).ok_or("Provided tokens do not match rule definition")?),
                        #[cfg(feature = "spanned_tree")]
                        span: boseiju_span::Spanned::span(card_state),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    let lifts = vec![
        /* "<state specifier>" is an artifact specifier, as in "tapped artifact". */
        rule! {
            [
                ParserNode::StateSpecifier { specifier },
            ] => ParserNode::ArtifactSpecifier { specifier } => {
                Ok(ParserNode::ArtifactSpecifier {
                    specifier: object::specified_object::ArtifactSpecifier::State(specifier.clone()),
                })
            }
        },
        /* "<state specifier>" is a creature specifier, as in "tapped creature". */
        rule! {
            [
                ParserNode::StateSpecifier { specifier },
            ] => ParserNode::CreatureSpecifier { specifier } => {
                Ok(ParserNode::CreatureSpecifier {
                    specifier: object::specified_object::CreatureSpecifier::State(specifier.clone()),
                })
            }
        },
        /* "<state specifier>" is an enchantment specifier, as in "untapped enchantment". */
        rule! {
            [
                ParserNode::StateSpecifier { specifier },
            ] => ParserNode::EnchantmentSpecifier { specifier } => {
                Ok(ParserNode::EnchantmentSpecifier {
                    specifier: object::specified_object::EnchantmentSpecifier::State(specifier.clone()),
                })
            }
        },
        /* "<state specifier>" is a land specifier, as in "untapped land". */
        rule! {
            [
                ParserNode::StateSpecifier { specifier },
            ] => ParserNode::LandSpecifier { specifier } => {
                Ok(ParserNode::LandSpecifier {
                    specifier: object::specified_object::LandSpecifier::State(specifier.clone()),
                })
            }
        },
        /* "<state specifier>" is a permanent specifier, as in "tapped permanent". */
        rule! {
            [
                ParserNode::StateSpecifier { specifier },
            ] => ParserNode::PermanentSpecifier { specifier } => {
                Ok(ParserNode::PermanentSpecifier {
                    specifier: object::specified_object::PermanentSpecifier::State(specifier.clone()),
                })
            }
        },
    ];

    let combat_states = [
        intermediate::CardState::Attacking {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::CardState::Blocking {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ];

    /* "<combat state word>" makes a creature state specifier, as in "attacking creature". One rule
     * per word, for the reason the status words above need one each. */
    let combat_states_to_specifiers = combat_states
        .into_iter()
        .map(|card_state| ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::CardState(card_state)).id()]),
            merged: ParserNode::CreatureStateSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LexerToken(Token::CardState(card_state))] => Ok(ParserNode::CreatureStateSpecifier {
                    specifier: object::specified_object::CreatureStateSpecifier {
                        state: creature_state(card_state).ok_or("Provided tokens do not match rule definition")?,
                        #[cfg(feature = "spanned_tree")]
                        span: boseiju_span::Spanned::span(card_state),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    /* "<creature state specifier>" is a creature specifier, and only a creature specifier. */
    let combat_state_lift = vec![rule! {
        [
            ParserNode::CreatureStateSpecifier { specifier },
        ] => ParserNode::CreatureSpecifier { specifier } => {
            Ok(ParserNode::CreatureSpecifier {
                specifier: object::specified_object::CreatureSpecifier::CombatState(specifier.clone()),
            })
        }
    }];

    [states_to_specifiers, lifts, combat_states_to_specifiers, combat_state_lift]
        .into_iter()
        .flatten()
}
