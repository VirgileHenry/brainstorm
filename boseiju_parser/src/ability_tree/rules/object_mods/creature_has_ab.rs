use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::ability::Ability;
use boseiju_tree::ability_tree::object::ActiveCreature;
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
fn ability_gaining_verbs() -> [Token; 3] {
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
fn gain_abilities(creature: &ActiveCreature, abilities: &[&Ability]) -> ParserNode {
    #[cfg(feature = "spanned_tree")]
    let abilities_span = abilities
        .iter()
        .map(|ability| ability.span())
        .reduce(|span, next| span.merge(&next))
        .unwrap_or_default();

    ParserNode::ObjectModsEffect {
        effect: boseiju_tree::ability_tree::object_mods::ObjectModsEffect {
            object: creature.to_permanent(),
            modifications: std::iter::once(object_mod::ObjectMod::GainAbility(object_mod::ObjectGainAbility {
                ability: boseiju_tree::AbilityTree {
                    abilities: abilities.iter().map(|ability| (*ability).clone()).collect(),
                    #[cfg(feature = "spanned_tree")]
                    span: abilities_span,
                },
                #[cfg(feature = "spanned_tree")]
                span: abilities_span,
            }))
            .collect(),
            #[cfg(feature = "spanned_tree")]
            span: creature.span().merge(&abilities_span),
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
            ParserNode::CreatureActive {
                creature: Default::default(),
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
                ParserNode::CreatureActive { creature },
                ParserNode::LexerToken(_),
                ParserNode::Ability { ability: first },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And { .. })),
                ParserNode::Ability { ability: second },
            ] => Ok(gain_abilities(creature, &[first, second])),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    /* "<object> <verb> <ability>, <ability>, and <ability>" gives an object three
     * abilities at once, the comma separated form the corpus uses from three on. */
    let three_abilities = ability_gaining_verbs().map(|verb| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::CreatureActive {
                creature: Default::default(),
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
                ParserNode::CreatureActive { creature },
                ParserNode::LexerToken(_),
                ParserNode::Ability { ability: first },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma { .. })),
                ParserNode::Ability { ability: second },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma { .. })),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And { .. })),
                ParserNode::Ability { ability: third },
            ] => Ok(gain_abilities(creature, &[first, second, third])),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    let single_ability = [
        /* "<object> have <ability>" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CreatureActive {
                    creature: Default::default(),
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
                    ParserNode::CreatureActive { creature },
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
                        object: creature.to_permanent(),
                        modifications: std::iter::once(object_mod::ObjectMod::GainAbility(object_mod::ObjectGainAbility {
                            ability: boseiju_tree::AbilityTree::from_single_ability(ability.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: ability.span().merge(have_ab_span),
                        }))
                        .collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(&ability.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<object> has <ability>" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CreatureActive {
                    creature: Default::default(),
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
                    ParserNode::CreatureActive { creature },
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
                        object: creature.to_permanent(),
                        modifications: std::iter::once(object_mod::ObjectMod::GainAbility(object_mod::ObjectGainAbility {
                            ability: boseiju_tree::AbilityTree::from_single_ability(ability.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: ability.span().merge(have_ab_span),
                        }))
                        .collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(&ability.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<object> gains <ability>" */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CreatureActive {
                    creature: Default::default(),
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
                    ParserNode::CreatureActive { creature },
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Gain {
                        #[cfg(feature = "spanned_tree")]
                            span: gain_span,
                    })),
                    ParserNode::Ability { ability },
                ] => Ok(ParserNode::ObjectModsEffect {
                    effect: boseiju_tree::ability_tree::object_mods::ObjectModsEffect {
                        object: creature.to_permanent(),
                        modifications: std::iter::once(object_mod::ObjectMod::GainAbility(object_mod::ObjectGainAbility {
                            ability: boseiju_tree::AbilityTree::from_single_ability(ability.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: ability.span().merge(gain_span),
                        }))
                        .collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(&ability.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ];

    single_ability.into_iter().chain(two_abilities).chain(three_abilities)
}
