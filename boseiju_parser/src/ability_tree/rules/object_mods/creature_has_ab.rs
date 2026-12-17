use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object_mods::object_mod;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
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
    ]
    .into_iter()
}
