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

    modifications.push(object_mod::ObjectMod::SetTypeLine(object_mod::ObjectSetTypeLine {
        type_line: type_line.clone(),
        #[cfg(feature = "spanned_tree")]
        span: type_line.span(),
    }));

    modifications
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

    [type_line_rules(), animation_rules(), singular, plural].into_iter().flatten()
}
