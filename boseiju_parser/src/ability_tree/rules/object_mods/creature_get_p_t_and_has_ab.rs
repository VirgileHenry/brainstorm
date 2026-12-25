use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::ability::Ability;
use boseiju_tree::ability_tree::object::ActiveCreature;
use boseiju_tree::ability_tree::object_mods::object_mod;
use boseiju_tree::ability_tree::power_toughness::PowerToughnessModifiers;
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

/// The node ids of "<object> <get> +n/+n and <gain>", the head every rule here shares.
fn clause_head(get: Token, gain: Token) -> [usize; 5] {
    [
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
    ]
}

/// Builds the effect behind "<object> gets +n/+n and has <ability list>": the power
/// and toughness change and the gained abilities, as two modifications of one effect.
fn get_p_t_and_gain_abilities(
    creature: &ActiveCreature,
    modifiers: &PowerToughnessModifiers,
    abilities: &[&Ability],
) -> ParserNode {
    let ability = super::gained_ability_tree(abilities);
    #[cfg(feature = "spanned_tree")]
    let abilities_span = ability.span();

    ParserNode::ObjectModsEffect {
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
                    ability,
                    #[cfg(feature = "spanned_tree")]
                    span: abilities_span,
                }),
            ]
            .into_iter()
            .collect(),
            #[cfg(feature = "spanned_tree")]
            span: creature.span().merge(&abilities_span),
        },
    }
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "<object> gets +n/+n and has <ability>", one rule per agreeing verb pair so that
     * every wording has exactly one derivation. */
    let one_ability = agreeing_verb_pairs().map(|(get, gain)| ParserRule {
        expanded: RuleLhs::new(
            &clause_head(get, gain)
                .into_iter()
                .chain(std::iter::once(
                    ParserNode::Ability {
                        ability: Default::default(),
                    }
                    .id(),
                ))
                .collect::<Vec<_>>(),
        ),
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
            ] => Ok(get_p_t_and_gain_abilities(creature, modifiers, &[ability])),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    /* "<object> gets +n/+n and has <ability> and <ability>" gives an object two
     * abilities alongside the power and toughness change. */
    let two_abilities = agreeing_verb_pairs().map(|(get, gain)| ParserRule {
        expanded: RuleLhs::new(
            &clause_head(get, gain)
                .into_iter()
                .chain([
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
                ])
                .collect::<Vec<_>>(),
        ),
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
                ParserNode::Ability { ability: first },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And { .. })),
                ParserNode::Ability { ability: second },
            ] => Ok(get_p_t_and_gain_abilities(creature, modifiers, &[first, second])),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    one_ability.into_iter().chain(two_abilities)
}
