//! "<permanent> becomes a <power>/<toughness> <colors> <type line> [with <abilities>]".
//!
//! The animation wording, and the largest single family of the `NumberLiteral` error group:
//! "{g}, {t}: target land becomes a 2/2 green creature." (Quirion Druid), "{2}: this artifact
//! becomes a 4/4 green Bear artifact creature until end of turn." (Chimeric Staff), "enchanted
//! land is a 5/6 green Treefolk creature." (Living Terrain), "all lands become 2/2 creatures
//! until end of turn." (Natural Affinity). The parse used to give up on the power, because the
//! only complements a characteristic-setting verb had were a single colour, a single type or the
//! characteristic an earlier ability chose -- never a whole creature.
//!
//! What the phrase denotes is three continuous effects over the object at once [CR 613]: a set
//! power and toughness in layer 7b, the type line in layer 4, and the colours in layer 5 when it
//! names any. [`ObjectModsEffect`] is already a *list* of modifications over one object, so the
//! animation is one effect with two, three or four of them, and every one of those
//! modifications but the type line already existed.
//!
//! The grammar is in three layers, to keep the arities from multiplying:
//!
//! - [`ParserNode::AnimatedTypeLine`] reads "creature", "Bear creature", "Golem artifact
//!   creature", "Human Soldier creature" -- the same phrase `rules/token/token_type_line.rs`
//!   reads with the word "token" at the end, written right-recursively so that any number of
//!   subtypes and card types costs two rules rather than one rule per shape.
//! - [`ParserNode::ObjectAnimation`] is the complement proper: the power and toughness, the
//!   optional colours, the type line, and the optional "with <abilities>" tail. It carries the
//!   finished list of modifications.
//! - The three rules at the end read the subject-less "<verb> a <animation>" into an
//!   [`ParserNode::ObjectModClauses`], which `object_mod_clauses.rs` already hands its subject
//!   and which makes "becomes a 3/3 red Dragon creature and gains flying" fall out for free.
//!
//! The duration is deliberately not consumed here, for the reason `object_set_colors.rs` gives:
//! "until end of turn" is closed above this node, so it comes free.

use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_lexer::terminal;
use boseiju_tree::ability_tree::ability::Ability;
use boseiju_tree::ability_tree::colors::Colors;
use boseiju_tree::ability_tree::object_mods::MAX_OBJECT_MODIFICATIONS;
use boseiju_tree::ability_tree::object_mods::object_mod;
use boseiju_tree::ability_tree::power_toughness;
use boseiju_tree::ability_tree::type_line::TypeLine;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The list of modifications one animation applies.
type Modifications = boseiju_tree::HeapArrayVec<object_mod::ObjectMod, MAX_OBJECT_MODIFICATIONS>;

/// Builds the modifications behind "<power>/<toughness> [<colors>] <type line>".
///
/// The order is the order the phrase writes them, which is also the order the layers apply in
/// from the one furthest from the type line: the power and toughness, then the colours when the
/// phrase names any, then the type line itself. A phrase that names no colour contributes no
/// colour modification rather than an empty one, because an empty [`Colors`] means colourless
/// and "becomes a 3/3 creature" leaves the object's colours alone.
fn animation(power_toughness: &power_toughness::PowerToughness, colors: Option<&Colors>, type_line: &TypeLine) -> Modifications {
    let mut modifications = Modifications::new();

    modifications.push(object_mod::ObjectMod::CreaturePowerToughness(
        object_mod::creature_power_toughness_modifier::CreaturePowerToughnessModifier {
            modifier: power_toughness::PowerToughnessModifiers::Set(power_toughness::PowerToughnessModifiersSet {
                power: power_toughness.power.clone(),
                toughness: power_toughness.toughness.clone(),
                #[cfg(feature = "spanned_tree")]
                span: power_toughness.span(),
            }),
            #[cfg(feature = "spanned_tree")]
            span: power_toughness.span(),
        },
    ));

    if let Some(colors) = colors {
        modifications.push(object_mod::ObjectMod::SetColors(object_mod::ObjectSetColors {
            colors: colors.clone(),
            #[cfg(feature = "spanned_tree")]
            span: colors.span(),
        }));
    }

    modifications.push(object_mod::ObjectMod::SetTypeLine(object_mod::ObjectSetTypeLine::Replacing(
        type_line.clone(),
    )));

    modifications
}

/// The same animation, read as adding its type line to the object's other types.
///
/// "target land becomes a 3/3 creature that's still a land.", "all lands are 2/2 creatures that
/// are still lands.", "it becomes a 3/3 Spirit creature in addition to its other types." The
/// clause qualifies the type line alone -- a land animated this way keeps its land type, and
/// nothing is said about its power, its toughness or its colours -- so only the type line
/// modification changes.
fn in_addition_to_other_types(modifications: &Modifications) -> ParserNode {
    ParserNode::ObjectAnimation {
        modifications: modifications
            .iter()
            .map(|modification| match modification {
                object_mod::ObjectMod::SetTypeLine(type_line) => {
                    object_mod::ObjectMod::SetTypeLine(type_line.in_addition_to_other_types())
                }
                other => other.clone(),
            })
            .collect(),
    }
}

/// Adds the "with <abilities>" tail of an animation to the modifications it already carries.
///
/// The abilities the animated object is given are a layer-6 effect of their own, so they are
/// their own modification rather than something the type line holds -- the same
/// [`object_mod::ObjectGainAbility`] "enchanted creature has flying" builds.
fn with_abilities(modifications: &Modifications, abilities: &[&Ability]) -> Result<ParserNode, &'static str> {
    let ability = super::gained_ability_tree(abilities);
    #[cfg(feature = "spanned_tree")]
    let abilities_span = ability.span();

    let mut modifications = modifications.clone();
    modifications
        .try_push(object_mod::ObjectMod::GainAbility(object_mod::ObjectGainAbility {
            ability,
            #[cfg(feature = "spanned_tree")]
            span: abilities_span,
        }))
        .map_err(|_| "Too many modifications in one animation")?;

    Ok(ParserNode::ObjectAnimation { modifications })
}

/// The type line of an animated object, with one more card type written in front of it.
fn with_card_type(type_line: &TypeLine, card_type: &terminal::CardType) -> TypeLine {
    use idris::Idris;

    let mut type_line = type_line.clone();
    type_line.card_types[card_type.card_type.id()] = true;
    #[cfg(feature = "spanned_tree")]
    {
        type_line.span = card_type.span().merge(&type_line.span);
    }
    type_line
}

/// The type line of an animated object, with one more creature subtype written in front of it.
fn with_creature_subtype(type_line: &TypeLine, subtype: &terminal::CreatureSubtype) -> TypeLine {
    use idris::Idris;

    let mut type_line = type_line.clone();
    type_line.creature[subtype.creature_subtype.id()] = true;
    #[cfg(feature = "spanned_tree")]
    {
        type_line.span = subtype.span().merge(&type_line.span);
    }
    type_line
}

/// "creature", "Bear creature", "Golem artifact creature": the type line itself.
fn type_line_rules() -> Vec<crate::ability_tree::rules::ParserRule> {
    /* "<card type> <type line>" puts one more card type in front of the line, as the "artifact"
     * of "Golem artifact creature" does [CR 205.2b]. Generated over every card type other than
     * Creature, exactly as the token type line rules are: which types the corpus combines is a
     * fact about the corpus, and excluding Creature is what keeps the recursion from reading
     * "creature" two ways. */
    let extra_card_types = mtg_data::CardType::all()
        .filter(|card_type| *card_type != mtg_data::CardType::Creature)
        .map(|card_type| terminal::CardType {
            card_type,
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        })
        .map(|extra_type| {
            rule! {
                [
                    /* The id depends on which card type this rule was generated for, and the
                     * pattern below only binds it -- hence the explicit id expression. */
                    ParserNode::LexerToken(Token::CardType(extra_type))
                        = ParserNode::LexerToken(Token::CardType(extra_type)),
                    ParserNode::AnimatedTypeLine { type_line },
                ] => ParserNode::AnimatedTypeLine { type_line } => {
                    Ok(ParserNode::AnimatedTypeLine {
                        type_line: with_card_type(type_line, extra_type),
                    })
                }
            }
        });

    let rest = [
        /* "creature" on its own is the whole line of "target land becomes a 3/3 creature until
         * end of turn." -- the one card type every animation names, and the anchor the two
         * prefix rules recurse down to. */
        rule! {
            [
                ParserNode::LexerToken(Token::CardType(terminal::CardType {
                    card_type: mtg_data::CardType::Creature,
                    #[cfg(feature = "spanned_tree")]
                    span: creature_span,
                })),
            ] => ParserNode::AnimatedTypeLine { type_line } => {
                use idris::Idris;

                let mut type_line = TypeLine::empty();
                type_line.card_types[mtg_data::CardType::Creature.id()] = true;
                #[cfg(feature = "spanned_tree")]
                {
                    type_line.span = *creature_span;
                }
                Ok(ParserNode::AnimatedTypeLine { type_line })
            }
        },
        /* "<creature subtype> <type line>" puts one more subtype in front of the line: the
         * "Bear" of "Bear artifact creature" and both halves of "Human Soldier creature". */
        rule! {
            [
                ParserNode::CreatureSubtype { subtype },
                ParserNode::AnimatedTypeLine { type_line },
            ] => ParserNode::AnimatedTypeLine { type_line } => {
                Ok(ParserNode::AnimatedTypeLine {
                    type_line: with_creature_subtype(type_line, subtype),
                })
            }
        },
        /* A creature subtype on its own is a whole line, naming no card type at all: "this
         * creature becomes a Human Warrior with base power and toughness 3/3.", "enchanted
         * creature is a Turtle with base power and toughness 0/1." The subject of those is
         * already a creature, so the sentence names only subtypes -- and a type-changing effect
         * replaces the rows of the line it names and says nothing about the rows it does not
         * [CR 205.1a]. See `D-198`: the resulting line means "its creature types become exactly
         * these", not "its card types become none". The recursive rule above then stacks the
         * runs, which is what "Kithkin Spirit Warrior Avatar" needs. */
        rule! {
            [
                ParserNode::CreatureSubtype { subtype },
            ] => ParserNode::AnimatedTypeLine { type_line } => {
                use idris::Idris;

                let mut type_line = TypeLine::empty();
                type_line.creature[subtype.creature_subtype.id()] = true;
                #[cfg(feature = "spanned_tree")]
                {
                    type_line.span = subtype.span();
                }
                Ok(ParserNode::AnimatedTypeLine { type_line })
            }
        },
    ];

    extra_card_types.chain(rest).collect()
}

/// "3/3 green Elemental creature with flying": the complement of the animation.
fn animation_rules() -> Vec<crate::ability_tree::rules::ParserRule> {
    vec![
        /* "<power>/<toughness> <type line>", the colourless-complement form: "target land
         * becomes a 3/3 creature until end of turn." (Animate Land), "{4}: this artifact
         * becomes a 4/4 artifact creature until end of turn." (Chimeric Idol). */
        rule! {
            [
                ParserNode::PowerToughness { power_toughness },
                ParserNode::AnimatedTypeLine { type_line },
            ] => ParserNode::ObjectAnimation { modifications } => {
                Ok(ParserNode::ObjectAnimation {
                    modifications: animation(power_toughness, None, type_line),
                })
            }
        },
        /* "<power>/<toughness> <colors> <type line>": "becomes a 2/2 green creature",
         * "becomes a 2/2 white and blue Bird artifact creature". The colours sit between the
         * two, which is the order a printed type line is read in. */
        rule! {
            [
                ParserNode::PowerToughness { power_toughness },
                ParserNode::Colors { colors },
                ParserNode::AnimatedTypeLine { type_line },
            ] => ParserNode::ObjectAnimation { modifications } => {
                Ok(ParserNode::ObjectAnimation {
                    modifications: animation(power_toughness, Some(colors), type_line),
                })
            }
        },
        /* "<type line> with base power and toughness <power>/<toughness>": the same animation with
         * its power and toughness written *after* the type line instead of in front of it.
         * "until end of turn, target creature becomes an artifact creature with base power and
         * toughness 4/5." (Mind Transfer Protocol), "enchanted artifact is a creature with base
         * power and toughness 4/4 in addition to its other types." (Mightstone's Animation). The
         * corpus writes the phrase this way round 108 times, which is as often as it writes
         * "has base power and toughness" (`creature_has_base_p_t.rs`, D-197).
         *
         * The modifications are built by the same `animation` the prefixed form uses, so the list
         * reads the same whichever way round the sentence writes the pair: the order is the order
         * the layers apply in, not the order of the words. Everything that hangs off an
         * `ObjectAnimation` therefore comes free -- "in addition to its other types", the "still a
         * land" clauses, and the clause joiners that read "and gains flying". */
        rule! {
            [
                ParserNode::AnimatedTypeLine { type_line },
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::With {
                    #[cfg(feature = "spanned_tree")]
                    span: _with_span,
                })),
                ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::BasePowerAndToughness {
                    #[cfg(feature = "spanned_tree")]
                    span: _property_span,
                })),
                ParserNode::PowerToughness { power_toughness },
            ] => ParserNode::ObjectAnimation { modifications } => {
                Ok(ParserNode::ObjectAnimation {
                    modifications: animation(power_toughness, None, type_line),
                })
            }
        },
        /* "<colors> <type line> with base power and toughness <power>/<toughness>": the coloured
         * postposed form, "target creature becomes a blue Serpent with base power and toughness
         * 5/5." The colours sit in front of the type line here as they do in the prefixed form,
         * because that is where a printed type line reads them. */
        rule! {
            [
                ParserNode::Colors { colors },
                ParserNode::AnimatedTypeLine { type_line },
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::With {
                    #[cfg(feature = "spanned_tree")]
                    span: _with_span,
                })),
                ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::BasePowerAndToughness {
                    #[cfg(feature = "spanned_tree")]
                    span: _property_span,
                })),
                ParserNode::PowerToughness { power_toughness },
            ] => ParserNode::ObjectAnimation { modifications } => {
                Ok(ParserNode::ObjectAnimation {
                    modifications: animation(power_toughness, Some(colors), type_line),
                })
            }
        },
        /* "<animation> with <ability>": "becomes a 3/3 Elemental creature with haste." */
        rule! {
            [
                ParserNode::ObjectAnimation { modifications },
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::With {
                    #[cfg(feature = "spanned_tree")]
                    span: _with_span,
                })),
                ParserNode::Ability { ability },
            ] => ParserNode::ObjectAnimation { modifications } => {
                with_abilities(modifications, &[ability])
            }
        },
        /* "<animation> with <ability> and <ability>": "becomes a 2/2 white and blue Elemental
         * creature with flying and vigilance." Written out rather than left recursively over
         * the single ability rule above, so that a list of a given length has exactly one
         * derivation. */
        rule! {
            [
                ParserNode::ObjectAnimation { modifications },
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::With {
                    #[cfg(feature = "spanned_tree")]
                    span: _with_span,
                })),
                ParserNode::Ability { ability: first },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::Ability { ability: second },
            ] => ParserNode::ObjectAnimation { modifications } => {
                with_abilities(modifications, &[first, second])
            }
        },
    ]
}

/// "that's still a land", "that are still lands", "in addition to its other types": the clause
/// that says the type line is added to the object's types instead of replacing them.
///
/// The first two name the type the object keeps and the third leaves it implicit, but all three
/// say the same thing, so all three reduce to the same
/// [`object_mod::ObjectSetTypeLine::InAdditionToOtherTypes`]. The named type is not recorded: it
/// is the type the subject of the sentence already has, which the object reference the effect
/// hangs on has already said.
fn still_clause_rules() -> Vec<crate::ability_tree::rules::ParserRule> {
    /* "<animation> that's still a <card type>": the singular relative clause, as in "until end
     * of turn, target land becomes a 3/3 creature that's still a land." (Animate Land) and
     * "enchanted land is a 5/6 green Treefolk creature that's still a land." (Living Terrain).
     *
     * Generated over every card type and both articles, because the id a rule is keyed on is
     * the id of the value in the token; the corpus writes "a land" here and nothing else, and a
     * type it never writes costs a rule nothing matches. */
    let relative_clause = boseiju_lexer::terminal::CardType::all().flat_map(|card_type| {
        [
            intermediate::EnglishArticle::A {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            intermediate::EnglishArticle::An {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
        ]
        .map(move |article| {
            rule! {
                [
                    ParserNode::ObjectAnimation { modifications },
                    ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                        #[cfg(feature = "spanned_tree")]
                        span: _that_span,
                    })),
                    ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS {
                        #[cfg(feature = "spanned_tree")]
                        span: _apostrophe_span,
                    })),
                    ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Still {
                        #[cfg(feature = "spanned_tree")]
                        span: _still_span,
                    })),
                    /* The two ids below depend on the values this rule was generated for, and
                     * the patterns only bind them. */
                    ParserNode::LexerToken(Token::EnglishArticle(_article))
                        = ParserNode::LexerToken(Token::EnglishArticle(article)),
                    ParserNode::LexerToken(Token::CardType(_kept_type))
                        = ParserNode::LexerToken(Token::CardType(card_type)),
                ] => ParserNode::ObjectAnimation { modifications } => {
                    Ok(in_addition_to_other_types(modifications))
                }
            }
        })
    });

    /* "<animation> that are still <card types>": the plural subject's relative clause, which
     * takes "are" and drops the article -- "all lands are 2/2 creatures that are still lands."
     * (Nature's Revolt), "forests you control are 1/1 green Elf creatures that are still
     * lands." (Ambush Commander). */
    let plural_relative_clause = boseiju_lexer::terminal::CardType::all().map(|card_type| {
        rule! {
            [
                ParserNode::ObjectAnimation { modifications },
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::That {
                    #[cfg(feature = "spanned_tree")]
                    span: _that_span,
                })),
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Be {
                        #[cfg(feature = "spanned_tree")]
                        span: _be_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Still {
                    #[cfg(feature = "spanned_tree")]
                    span: _still_span,
                })),
                ParserNode::LexerToken(Token::CardType(_kept_type))
                    = ParserNode::LexerToken(Token::CardType(card_type)),
            ] => ParserNode::ObjectAnimation { modifications } => {
                Ok(in_addition_to_other_types(modifications))
            }
        }
    });

    /* "<animation> in addition to its/their other types", the explicit phrase: "it becomes a 3/3
     * Spirit creature in addition to its other types.", "they become 4/4 robot villain artifact
     * creatures in addition to their other types." The same complement
     * `object_set_card_type.rs` reads after a single card type. */
    let in_addition = super::object_set_card_type::possessives().into_iter().map(|possessive| {
        rule! {
            [
                ParserNode::ObjectAnimation { modifications },
                ParserNode::LexerToken(Token::AdverbialAdditive(intermediate::AdverbialAdditive::InAdditionTo {
                    #[cfg(feature = "spanned_tree")]
                    span: _in_addition_span,
                })),
                ParserNode::LexerToken(Token::EnglishPossessive(_possessive))
                    = ParserNode::LexerToken(Token::EnglishPossessive(possessive.clone())),
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Other {
                    #[cfg(feature = "spanned_tree")]
                    span: _other_span,
                })),
                ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::Type {
                    #[cfg(feature = "spanned_tree")]
                    span: _types_span,
                })),
            ] => ParserNode::ObjectAnimation { modifications } => {
                Ok(in_addition_to_other_types(modifications))
            }
        }
    });

    relative_clause.chain(plural_relative_clause).chain(in_addition).collect()
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "<verb> a <animation>" and "<verb> an <animation>": the singular subject's sentence,
     * "target land becomes a 2/2 green creature." The article is part of the complement rather
     * than of the type line because the plural form drops it and keeps everything else:
     * "all lands become 2/2 creatures until end of turn." */
    let singular = super::characteristic_setting_verbs()
        .into_iter()
        .flat_map(|verb| {
            [
                intermediate::EnglishArticle::A {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                },
                intermediate::EnglishArticle::An {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                },
            ]
            .map(|article| (verb.clone(), article))
        })
        .map(|(verb, article)| {
            rule! {
                [
                    ParserNode::LexerToken(Token::EnglishVerb(_)) = ParserNode::LexerToken(verb.clone()),
                    ParserNode::LexerToken(Token::EnglishArticle(_)) = ParserNode::LexerToken(Token::EnglishArticle(article)),
                    ParserNode::ObjectAnimation { modifications },
                ] => ParserNode::ObjectModClauses { modifications } => {
                    Ok(ParserNode::ObjectModClauses {
                        modifications: modifications.clone(),
                    })
                }
            }
        })
        .collect::<Vec<_>>();

    /* "<verb> <animation>": the plural subject's sentence, which writes no article at all --
     * "all lands become 2/2 creatures until end of turn." (Natural Affinity), "all creatures
     * become 1/1 until end of turn." */
    let plural = super::characteristic_setting_verbs()
        .into_iter()
        .map(|verb| {
            rule! {
                [
                    ParserNode::LexerToken(Token::EnglishVerb(_)) = ParserNode::LexerToken(verb.clone()),
                    ParserNode::ObjectAnimation { modifications },
                ] => ParserNode::ObjectModClauses { modifications } => {
                    Ok(ParserNode::ObjectModClauses {
                        modifications: modifications.clone(),
                    })
                }
            }
        })
        .collect::<Vec<_>>();

    [type_line_rules(), animation_rules(), still_clause_rules(), singular, plural]
        .into_iter()
        .flatten()
}
