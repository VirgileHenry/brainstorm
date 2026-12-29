//! "<permanent> <verb> <complement> and <verb> <complement>": one subject, several
//! modifications.
//!
//! "enchanted creature gets +3/-1 and is black." (Grave Servitude), "equipped creature gets +3/+0
//! and is every creature type." (Amorphous Axe), "this creature loses all abilities and becomes a
//! Swamp.", "enchanted creature has flying, and is a Zombie." English writes the subject once and
//! shares it between the conjuncts, and [`ObjectModsEffect`] is already shaped for that -- its
//! `modifications` is a list, not a single modification.
//!
//! What was missing is a node for the conjunct. Every family in this directory reads
//! `<subject> <verb> <complement>` straight into a whole effect with a one-element list, so
//! there is nowhere for a second conjunct to attach: the only pair that worked was the one
//! `creature_get_p_t_and_has_ab.rs` spells out by hand, and writing the other fifteen pairs out
//! would be fifteen files of the same shape.
//!
//! So the clause gets a node of its own. Each family contributes one rule for its subject-less
//! `<verb> <complement>` -- the same verbs and the same complements as its direct rule, reduced
//! to the same [`object_mod::ObjectMod`] -- two joiners put clauses together, and one rule hands
//! the whole list the subject. Adding a family to this file is one rule, and a wording it covers
//! then conjoins with every other family's.
//!
//! Two deliberate restrictions:
//!
//! - A single clause never becomes an [`ParserNode::ObjectModClauses`], so it never reaches the
//!   subject rule. The one-clause sentences already parse through each family's direct rule, and
//!   leaving them there keeps this file from offering a second derivation of every
//!   "enchanted creature is black." in the corpus.
//! - The subject is [`ParserNode::PermanentActive`], the subject every family but the power and
//!   toughness one already takes; `rules/object/permanent.rs` lifts a `CreatureActive` to it with
//!   the `to_permanent()` the direct power and toughness rules call themselves, so a creature
//!   subject builds the tree it built before.

use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object_mods::object_mod;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The two forms of the verb that changes a creature's power and toughness.
///
/// "gets" for a singular subject and "get" for a plural one, the pair `creature_get_p_t.rs`
/// writes one rule each for. "gains" is not one of them: a creature gains an ability, it does
/// not gain +1/+1.
fn power_toughness_changing_verbs() -> [Token; 2] {
    [
        boseiju_lexer::Tense::BaseForm,
        boseiju_lexer::Tense::ThirdPersonSingularPresent,
    ]
    .map(|tense| {
        Token::ActionKeyword(intermediate::TensedActionKeyword {
            token: intermediate::ActionKeyword::Get {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            tense,
        })
    })
}

/// Wraps one modification into the clause node, so that the clause rules below read as the
/// modification they build and nothing else.
fn clause(modification: object_mod::ObjectMod) -> ParserNode {
    ParserNode::ObjectModClause { modification }
}

/// The subject-less `<verb> <complement>` of every family in this directory.
fn clause_rules() -> Vec<ParserRule> {
    /* "get/gets <power toughness modifiers>", the clause of `creature_get_p_t.rs`. */
    let power_toughness = power_toughness_changing_verbs().map(|verb| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::LexerToken(verb).id(),
            ParserNode::PowerToughnessModifiers {
                modifiers: Default::default(),
            }
            .id(),
        ]),
        merged: ParserNode::ObjectModClause {
            modification: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[
                ParserNode::LexerToken(Token::ActionKeyword(_)),
                ParserNode::PowerToughnessModifiers { modifiers },
            ] => Ok(clause(object_mod::ObjectMod::CreaturePowerToughness(
                object_mod::creature_power_toughness_modifier::CreaturePowerToughnessModifier {
                    modifier: modifiers.clone(),
                    #[cfg(feature = "spanned_tree")]
                    span: modifiers.span(),
                },
            ))),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    /* "has/have/gains <ability>", the clause of `creature_has_ab.rs`. */
    let gains_ability = super::creature_has_ab::ability_gaining_verbs().map(|verb| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::LexerToken(verb).id(),
            ParserNode::Ability {
                ability: Default::default(),
            }
            .id(),
        ]),
        merged: ParserNode::ObjectModClause {
            modification: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[ParserNode::LexerToken(_), ParserNode::Ability { ability }] => {
                let ability = super::gained_ability_tree(&[ability]);
                #[cfg(feature = "spanned_tree")]
                let span = ability.span();
                Ok(clause(object_mod::ObjectMod::GainAbility(object_mod::ObjectGainAbility {
                    ability,
                    #[cfg(feature = "spanned_tree")]
                    span,
                })))
            }
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    /* "has/have/gains <ability> and <ability>", the two ability clause of `creature_has_ab.rs`.
     *
     * An ability list is not an ability, so this cannot be left to the joiner below: "has flying
     * and vigilance, and is black." (Cemetery Reaper and siblings) coordinates two *abilities*
     * inside the first clause and two *clauses* around the comma, and only the second of those
     * is a clause conjunction. */
    let gains_two_abilities = super::creature_has_ab::ability_gaining_verbs().map(|verb| ParserRule {
        expanded: RuleLhs::new(&[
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
        merged: ParserNode::ObjectModClause {
            modification: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[
                ParserNode::LexerToken(_),
                ParserNode::Ability { ability: first },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And { .. })),
                ParserNode::Ability { ability: second },
            ] => {
                let ability = super::gained_ability_tree(&[first, second]);
                #[cfg(feature = "spanned_tree")]
                let span = ability.span();
                Ok(clause(object_mod::ObjectMod::GainAbility(object_mod::ObjectGainAbility {
                    ability,
                    #[cfg(feature = "spanned_tree")]
                    span,
                })))
            }
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    /* "has/have base power and toughness <power>/<toughness>", the clause of
     * `creature_has_base_p_t.rs`. The conjunct this one most often sits next to is
     * "loses all abilities": "until end of turn, target creature loses all abilities and has base
     * power and toughness 0/1." (Humble, Ovinize), "enchanted creature loses all abilities and has
     * base power and toughness 1/1." (Kasmina's Transmutation). */
    let set_base_power_toughness = super::creature_has_base_p_t::base_power_toughness_setting_verbs().map(|verb| {
        rule! {
            [
                /* The id depends on which tense this rule was generated for, and the pattern
                 * below only binds it -- hence the explicit id expression. */
                ParserNode::LexerToken(Token::EnglishVerb(_)) = ParserNode::LexerToken(verb.clone()),
                ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::BasePowerAndToughness {
                    #[cfg(feature = "spanned_tree")]
                    span: _property_span,
                })),
                ParserNode::PowerToughness { power_toughness },
            ] => ParserNode::ObjectModClause { modification } => {
                Ok(clause(super::creature_has_base_p_t::set_base_power_toughness(power_toughness)))
            }
        }
    });

    /* "is/are/becomes/become/'s <power>/<toughness>", the copular clause of
     * `creature_has_base_p_t.rs`, which says what the clause above says with the property left
     * unsaid: "except it's 1/1 and has toxic 1." (Kinzu of the Bleak Coven). */
    let set_base_power_toughness_copular = super::characteristic_setting_verbs().map(|verb| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::LexerToken(verb).id(),
            ParserNode::PowerToughness {
                power_toughness: Default::default(),
            }
            .id(),
        ]),
        merged: ParserNode::ObjectModClause {
            modification: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[ParserNode::LexerToken(_), ParserNode::PowerToughness { power_toughness }] => {
                Ok(clause(super::creature_has_base_p_t::set_base_power_toughness(power_toughness)))
            }
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    /* "is/are/becomes/become <colors>", the clause of `object_set_colors.rs`. */
    let set_colors = super::characteristic_setting_verbs().map(|verb| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::LexerToken(verb).id(),
            ParserNode::Colors {
                colors: Default::default(),
            }
            .id(),
        ]),
        merged: ParserNode::ObjectModClause {
            modification: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[ParserNode::LexerToken(_), ParserNode::Colors { colors }] => {
                Ok(clause(object_mod::ObjectMod::SetColors(object_mod::ObjectSetColors {
                    colors: colors.clone(),
                    #[cfg(feature = "spanned_tree")]
                    span: colors.span(),
                })))
            }
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    /* "is/are/becomes/become a <land type>", the clause of `object_set_land_type.rs`. */
    let set_land_type = super::characteristic_setting_verbs().map(|verb| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::LexerToken(verb).id(),
            ParserNode::ObjectSetLandType {
                modification: Default::default(),
            }
            .id(),
        ]),
        merged: ParserNode::ObjectModClause {
            modification: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[
                ParserNode::LexerToken(_),
                ParserNode::ObjectSetLandType { modification },
            ] => Ok(clause(object_mod::ObjectMod::SetLandType(modification.clone()))),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    /* "is/are/becomes/become a <creature type>", the clause of `object_set_creature_type.rs`.
     * This is the conjunct the serial-comma wordings end on more often than any other:
     * "equipped creature gets +2/+1, has ward {1}, and is a Knight in addition to its other
     * types." */
    let set_creature_type = super::characteristic_setting_verbs().map(|verb| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::LexerToken(verb).id(),
            ParserNode::ObjectSetCreatureType {
                modification: Default::default(),
            }
            .id(),
        ]),
        merged: ParserNode::ObjectModClause {
            modification: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[
                ParserNode::LexerToken(_),
                ParserNode::ObjectSetCreatureType { modification },
            ] => Ok(clause(object_mod::ObjectMod::SetCreatureType(modification.clone()))),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    /* "is/are/becomes/become a <card type> in addition to its other types", the clause of
     * `object_set_card_type.rs`. */
    let set_card_type = super::characteristic_setting_verbs().map(|verb| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::LexerToken(verb).id(),
            ParserNode::ObjectSetCardType {
                modification: Default::default(),
            }
            .id(),
        ]),
        merged: ParserNode::ObjectModClause {
            modification: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[
                ParserNode::LexerToken(_),
                ParserNode::ObjectSetCardType { modification },
            ] => Ok(clause(object_mod::ObjectMod::SetCardType(modification.clone()))),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    /* "is/are/becomes/become (not) <supertype>" and "isn't/aren't <supertype>", the two clauses
     * of `object_set_supertype.rs`. The second is the conjunct the copy exceptions write:
     * "except it isn't legendary and is a Mutant in addition to its other types."
     * (The Cloning of Shredder). */
    let set_supertype = super::characteristic_setting_verbs().map(|verb| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::LexerToken(verb).id(),
            ParserNode::ObjectSetSupertype {
                modification: Default::default(),
            }
            .id(),
        ]),
        merged: ParserNode::ObjectModClause {
            modification: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[
                ParserNode::LexerToken(_),
                ParserNode::ObjectSetSupertype { modification },
            ] => Ok(clause(object_mod::ObjectMod::SetSupertype(modification.clone()))),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    let unset_supertype = super::object_set_supertype::negated_characteristic_setting_verbs().map(|verb| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::LexerToken(verb).id(),
            ParserNode::ObjectSetSupertype {
                modification: Default::default(),
            }
            .id(),
        ]),
        merged: ParserNode::ObjectModClause {
            modification: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[
                ParserNode::LexerToken(_),
                ParserNode::ObjectSetSupertype { modification },
            ] => Ok(clause(object_mod::ObjectMod::SetSupertype(modification.negated()))),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    /* "is/are/becomes/become the chosen <characteristic>", the clause of
     * `object_set_chosen_characteristic.rs`. */
    let set_chosen_characteristic = super::characteristic_setting_verbs().map(|verb| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::LexerToken(verb).id(),
            ParserNode::ObjectSetChosenCharacteristic {
                modification: Default::default(),
            }
            .id(),
        ]),
        merged: ParserNode::ObjectModClause {
            modification: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[
                ParserNode::LexerToken(_),
                ParserNode::ObjectSetChosenCharacteristic { modification },
            ] => Ok(clause(object_mod::ObjectMod::SetChosenCharacteristic(modification.clone()))),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    /* "lose/loses <ability>" and "lose/loses all abilities", the two clauses of
     * `object_loses_ab.rs`. One rule each and not one per number, because "lose" and "loses" are
     * the same token with no tense of its own. */
    let loses_ability = [
        rule! {
            [
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Lose {
                    #[cfg(feature = "spanned_tree")]
                    span: lose_span,
                })),
                ParserNode::Ability { ability },
            ] => ParserNode::ObjectModClause { modification } => {
                Ok(clause(object_mod::ObjectMod::LoseAbility(object_mod::ObjectLoseAbility {
                    ability: boseiju_tree::AbilityTree::from_single_ability(ability.clone()),
                    #[cfg(feature = "spanned_tree")]
                    span: ability.span().merge(lose_span),
                })))
            }
        },
        rule! {
            [
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Lose {
                    #[cfg(feature = "spanned_tree")]
                    span: lose_span,
                })),
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                    #[cfg(feature = "spanned_tree")]
                    span: _all_span,
                })),
                ParserNode::LexerToken(Token::AbilityKind(intermediate::AbilityKind::Ability {
                    #[cfg(feature = "spanned_tree")]
                    span: end_span,
                })),
            ] => ParserNode::ObjectModClause { modification } => {
                Ok(clause(object_mod::ObjectMod::LoseAllAbilities(object_mod::ObjectLoseAllAbilities {
                    #[cfg(feature = "spanned_tree")]
                    span: lose_span.merge(end_span),
                })))
            }
        },
    ];

    [
        power_toughness.to_vec(),
        set_base_power_toughness.to_vec(),
        set_base_power_toughness_copular.to_vec(),
        gains_ability.to_vec(),
        gains_two_abilities.to_vec(),
        set_colors.to_vec(),
        set_card_type.to_vec(),
        set_creature_type.to_vec(),
        set_land_type.to_vec(),
        set_supertype.to_vec(),
        unset_supertype.to_vec(),
        set_chosen_characteristic.to_vec(),
        loses_ability.to_vec(),
    ]
    .concat()
}

/// Appends one clause to a list that already holds at least one.
///
/// The cap is [`boseiju_tree::ability_tree::object_mods::MAX_OBJECT_MODIFICATIONS`], which is how
/// many modifications the effect node can hold; no sentence conjoins that many clauses, and
/// refusing the rule is what an unbounded `collect` would turn into a panic.
fn pushed(
    modifications: &boseiju_tree::HeapArrayVec<
        object_mod::ObjectMod,
        { boseiju_tree::ability_tree::object_mods::MAX_OBJECT_MODIFICATIONS },
    >,
    modification: &object_mod::ObjectMod,
) -> Result<ParserNode, &'static str> {
    let mut modifications = modifications.clone();
    modifications
        .try_push(modification.clone())
        .map_err(|_| "Too many object modification clauses in one sentence")?;
    Ok(ParserNode::ObjectModClauses { modifications })
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    let joiners_and_subject = vec![
        /* "<clause> and <clause>" opens the list: two modifications of one effect, as in
         * "enchanted creature gets +3/-1 and is black." (Grave Servitude). */
        rule! {
            [
                ParserNode::ObjectModClause { modification: first },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::ObjectModClause { modification: second },
            ] => ParserNode::ObjectModClauses { modifications } => {
                Ok(ParserNode::ObjectModClauses {
                    modifications: [first.clone(), second.clone()].into_iter().collect(),
                })
            }
        },
        /* "<clauses> and <clause>" extends it, for the three clause sentences. */
        rule! {
            [
                ParserNode::ObjectModClauses { modifications },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::ObjectModClause { modification },
            ] => ParserNode::ObjectModClauses { modifications } => {
                pushed(modifications, modification)
            }
        },
        /* "<clause>, <clause>" and "<clauses>, <clause>": the non-final items of a serial list,
         * as in "enchanted creature gets +1/+1, is black, and has flying." A list of a given
         * length has exactly one derivation, because only the last comma may be followed by
         * "and": the comma rules take a clause on their right and the "and" rules take one too,
         * so there is no way to read the same list two ways. */
        rule! {
            [
                ParserNode::ObjectModClause { modification: first },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::ObjectModClause { modification: second },
            ] => ParserNode::ObjectModClauses { modifications } => {
                Ok(ParserNode::ObjectModClauses {
                    modifications: [first.clone(), second.clone()].into_iter().collect(),
                })
            }
        },
        rule! {
            [
                ParserNode::ObjectModClauses { modifications },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::ObjectModClause { modification },
            ] => ParserNode::ObjectModClauses { modifications } => {
                pushed(modifications, modification)
            }
        },
        /* "<clause>, and <clause>" and "<clauses>, and <clause>": the serial comma the longer
         * sentences write, as in "enchanted creature has flying, and is a Zombie in addition to
         * its other types." The comma is written when the clauses are long or when one of them
         * already coordinates something of its own, so it is the common form of exactly the
         * wordings this file is for. */
        rule! {
            [
                ParserNode::ObjectModClause { modification: first },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::ObjectModClause { modification: second },
            ] => ParserNode::ObjectModClauses { modifications } => {
                Ok(ParserNode::ObjectModClauses {
                    modifications: [first.clone(), second.clone()].into_iter().collect(),
                })
            }
        },
        rule! {
            [
                ParserNode::ObjectModClauses { modifications },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::ObjectModClause { modification },
            ] => ParserNode::ObjectModClauses { modifications } => {
                pushed(modifications, modification)
            }
        },
        /* "<object> <clauses>" finally gives the clauses the subject they all modify. */
        rule! {
            [
                ParserNode::PermanentActive { permanent },
                ParserNode::ObjectModClauses { modifications },
            ] => ParserNode::ObjectModsEffect { effect } => {
                Ok(ParserNode::ObjectModsEffect {
                    effect: boseiju_tree::ability_tree::object_mods::ObjectModsEffect {
                        object: permanent.clone(),
                        modifications: modifications.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: modifications
                            .iter()
                            .fold(permanent.span(), |span, modification| span.merge(&modification.span())),
                    },
                })
            }
        },
    ];

    clause_rules().into_iter().chain(joiners_and_subject)
}
