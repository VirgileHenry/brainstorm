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

/// The verb pairs of "<object> gets +n/+n and has <ability>".
///
/// English agreement puts the subject's number on both verbs at once: a plural
/// subject takes "get ... and have" ("creatures you control get +1/+1 and have
/// vigilance"), a singular one takes "gets ... and has" ("equipped creature gets
/// +1/+1 and has reach"). "gain" carries no tense of its own, so it pairs with
/// either number. The mixed pairs are left out on purpose: no card says "gets
/// +1/+1 and have vigilance".
fn agreeing_verb_pairs() -> [(Token, Token); 4] {
    let get = |tense| {
        Token::ActionKeyword(intermediate::TensedActionKeyword {
            token: intermediate::ActionKeyword::Get {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            tense,
        })
    };
    let have = |tense| {
        Token::EnglishVerb(intermediate::TensedEnglishVerb {
            token: intermediate::EnglishVerb::Have {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            tense,
        })
    };
    let gain = || {
        Token::AmbiguousToken(intermediate::AmbiguousToken::Gain {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        })
    };

    [
        (get(boseiju_lexer::Tense::BaseForm), have(boseiju_lexer::Tense::BaseForm)),
        (get(boseiju_lexer::Tense::BaseForm), gain()),
        (
            get(boseiju_lexer::Tense::ThirdPersonSingularPresent),
            have(boseiju_lexer::Tense::ThirdPersonSingularPresent),
        ),
        (get(boseiju_lexer::Tense::ThirdPersonSingularPresent), gain()),
    ]
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "<object> gets +n/+n and has <ability>" modifies an object's power and
     * toughness and gives it an ability, as two modifications of one effect. One rule
     * per agreeing verb pair, so the rule set has exactly one derivation per wording. */
    agreeing_verb_pairs()
        .map(|(get, gain)| ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::CreatureActive {
                    creature: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(get).id(),
                ParserNode::PowerToughnessModifiers {
                    modifiers: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(gain).id(),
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
                    ParserNode::PowerToughnessModifiers { modifiers },
                    ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And { .. })),
                    ParserNode::LexerToken(_),
                    ParserNode::Ability { ability },
                ] => Ok(ParserNode::ObjectModsEffect {
                    effect: boseiju_tree::ability_tree::object_mods::ObjectModsEffect {
                        object: creature.to_permanent(),
                        modifications: [
                            object_mod::ObjectMod::CreaturePowerToughness(
                                object_mod::creature_power_toughness_modifier::CreaturePowerToughnessModifier {
                                    modifier: modifiers.clone(),
                                    #[cfg(feature = "spanned_tree")]
                                    span: modifiers.span(),
                                },
                            ),
                            object_mod::ObjectMod::GainAbility(object_mod::ObjectGainAbility {
                                ability: boseiju_tree::AbilityTree::from_single_ability(ability.clone()),
                                #[cfg(feature = "spanned_tree")]
                                span: ability.span(),
                            }),
                        ]
                        .into_iter()
                        .collect(),
                        #[cfg(feature = "spanned_tree")]
                        span: creature.span().merge(&ability.span()),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .into_iter()
}
