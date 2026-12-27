//! "<permanent> has/have/gains <ability list>".
//!
//! These rules are keyed on [`ParserNode::PermanentActive`], not on
//! `CreatureActive`: the sentence is the same whatever the subject is a
//! permanent of, and `ObjectModsEffect::object` has always been an
//! `ActivePermanent`, so restricting the subject to a creature only made
//! "all artifacts have shroud.", "lands you control have indestructible." and
//! "all permanents have flying." unparsable. `rules/object/permanent.rs` lifts
//! every `CreatureActive` to a `PermanentActive` with the same
//! `to_permanent()` these rules used to call, so a creature subject still
//! builds the tree it built before.
//!
//! The file keeps its name so that it stays next to the `creature_get_p_t*`
//! siblings it shares `gained_ability_tree` with; those are about power and
//! toughness, which only a creature has, so they stay creature only.

use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::ability::Ability;
use boseiju_tree::ability_tree::object::ActivePermanent;
use boseiju_tree::ability_tree::object_mods::object_mod;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The three verbs Oracle text uses to give an object abilities.
///
/// A plural subject takes "have", a singular one takes "has", and a generated
/// effect takes "gains". All three take the same objects and the same ability
/// lists, so the multi ability shapes below are written once and generated for
/// each of them.
pub(super) fn ability_gaining_verbs() -> [Token; 3] {
    [
        Token::EnglishVerb(intermediate::TensedEnglishVerb {
            token: intermediate::EnglishVerb::Have {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            tense: boseiju_lexer::Tense::BaseForm,
        }),
        Token::EnglishVerb(intermediate::TensedEnglishVerb {
            token: intermediate::EnglishVerb::Have {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
        }),
        Token::AmbiguousToken(intermediate::AmbiguousToken::Gain {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }),
    ]
}

/// Builds the object modification behind "<object> <verb> <ability list>".
///
/// Every ability of the list lands in the single gain ability modification, the
/// way a card granting several abilities at once grants them as one effect. The
/// span covers the listed abilities, from the first to the last.
fn gain_abilities(permanent: &ActivePermanent, abilities: &[&Ability]) -> ParserNode {
    let ability = super::gained_ability_tree(abilities);
    #[cfg(feature = "spanned_tree")]
    let abilities_span = ability.span();

    ParserNode::ObjectModsEffect {
        effect: boseiju_tree::ability_tree::object_mods::ObjectModsEffect {
            object: permanent.clone(),
            modifications: std::iter::once(object_mod::ObjectMod::GainAbility(object_mod::ObjectGainAbility {
                ability,
                #[cfg(feature = "spanned_tree")]
                span: abilities_span,
            }))
            .collect(),
            #[cfg(feature = "spanned_tree")]
            span: permanent.span().merge(&abilities_span),
        },
    }
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "<object> <verb> <ability> and <ability>" gives an object two abilities at once.
     * The single ability rules below cannot be reused here: an ability list is not an
     * ability, and the arities are written out one by one rather than left recursively
     * so that a list of a given length has exactly one derivation. */
    let two_abilities = ability_gaining_verbs().map(|verb| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
            ParserNode::LexerToken(verb).id(),
            ParserNode::Ability {
                ability: Default::default(),
            }
            .id(),
            ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id(),
            ParserNode::Ability {
                ability: Default::default(),
            }
            .id(),
        ]),
        merged: ParserNode::ObjectModsEffect {
            effect: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[
                ParserNode::PermanentActive { permanent },
                ParserNode::LexerToken(_),
                ParserNode::Ability { ability: first },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And { .. })),
                ParserNode::Ability { ability: second },
            ] => Ok(gain_abilities(permanent, &[first, second])),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    /* "<object> <verb> <ability>, <ability>, and <ability>" gives an object three
     * abilities at once, the comma separated form the corpus uses from three on. */
    let three_abilities = ability_gaining_verbs().map(|verb| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
            ParserNode::LexerToken(verb).id(),
            ParserNode::Ability {
                ability: Default::default(),
            }
            .id(),
            ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id(),
            ParserNode::Ability {
                ability: Default::default(),
            }
            .id(),
            ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id(),
            ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id(),
            ParserNode::Ability {
                ability: Default::default(),
            }
            .id(),
        ]),
        merged: ParserNode::ObjectModsEffect {
            effect: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[
                ParserNode::PermanentActive { permanent },
                ParserNode::LexerToken(_),
                ParserNode::Ability { ability: first },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma { .. })),
                ParserNode::Ability { ability: second },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma { .. })),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And { .. })),
                ParserNode::Ability { ability: third },
            ] => Ok(gain_abilities(permanent, &[first, second, third])),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    let single_ability = [
        /* "<object> have <ability>" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PermanentActive {
                    permanent: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Have {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                }))
                .id(),
                ParserNode::Ability {
                    ability: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::ObjectModsEffect {
                effect: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PermanentActive { permanent },
                    ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                        token:
                            intermediate::EnglishVerb::Have {
                                #[cfg(feature = "spanned_tree")]
                                    span: have_ab_span,
                            },
                        tense: boseiju_lexer::Tense::BaseForm,
                    })),
                    ParserNode::Ability { ability },
                ] => Ok(ParserNode::ObjectModsEffect {
                    effect: boseiju_tree::ability_tree::object_mods::ObjectModsEffect {
                        object: permanent.clone(),
                        modifications: std::iter::once(object_mod::ObjectMod::GainAbility(object_mod::ObjectGainAbility {
                            ability: boseiju_tree::AbilityTree::from_single_ability(ability.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: ability.span().merge(have_ab_span),
                        }))
                        .collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(&ability.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<object> has <ability>" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PermanentActive {
                    permanent: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Have {
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                    tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                }))
                .id(),
                ParserNode::Ability {
                    ability: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::ObjectModsEffect {
                effect: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PermanentActive { permanent },
                    ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                        token:
                            intermediate::EnglishVerb::Have {
                                #[cfg(feature = "spanned_tree")]
                                    span: have_ab_span,
                            },
                        tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
                    })),
                    ParserNode::Ability { ability },
                ] => Ok(ParserNode::ObjectModsEffect {
                    effect: boseiju_tree::ability_tree::object_mods::ObjectModsEffect {
                        object: permanent.clone(),
                        modifications: std::iter::once(object_mod::ObjectMod::GainAbility(object_mod::ObjectGainAbility {
                            ability: boseiju_tree::AbilityTree::from_single_ability(ability.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: ability.span().merge(have_ab_span),
                        }))
                        .collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(&ability.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<object> gains <ability>" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::PermanentActive {
                    permanent: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Gain {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::Ability {
                    ability: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::ObjectModsEffect {
                effect: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::PermanentActive { permanent },
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Gain {
                        #[cfg(feature = "spanned_tree")]
                            span: gain_span,
                    })),
                    ParserNode::Ability { ability },
                ] => Ok(ParserNode::ObjectModsEffect {
                    effect: boseiju_tree::ability_tree::object_mods::ObjectModsEffect {
                        object: permanent.clone(),
                        modifications: std::iter::once(object_mod::ObjectMod::GainAbility(object_mod::ObjectGainAbility {
                            ability: boseiju_tree::AbilityTree::from_single_ability(ability.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: ability.span().merge(gain_span),
                        }))
                        .collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: permanent.span().merge(&ability.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ];

    single_ability.into_iter().chain(two_abilities).chain(three_abilities)
}
