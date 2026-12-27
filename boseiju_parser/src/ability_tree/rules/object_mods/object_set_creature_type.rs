//! "<permanent> is/are/becomes/become a <creature subtype>", with or without "in addition to its
//! other (creature) types".
//!
//! `object_set_land_type.rs` with a creature subtype in place of the land one, and deliberately
//! its mirror image down to the shape of the rules: the sentence, the four verbs and the tail are
//! the same, and only the complement's vocabulary differs. "enchanted creature is a Zombie in
//! addition to its other types." (Unholy Indenture), "equipped creature is a Knight in addition to
//! its other types." (Knight's Pledge and a long tail of Equipment), "enchanted creature is a Wall
//! in addition to its other creature types." (Pattern of Rebirth's cousins).
//!
//! Why a separate file and a separate modification rather than one subtype node for both: a land
//! type brings mana abilities with it and a creature type brings nothing [CR 305.7], so what the
//! bare "is a Swamp" does to the object is not what the bare "is a Zombie" does to it. The node
//! comment on [`object_mod::ObjectSetCreatureType`] carries the argument.
//!
//! Everything else follows that file's reasoning verbatim: the complement is its own node so the
//! one-rule-per-subtype cost is paid once instead of being multiplied by the four verbs and the
//! three tails; the four verb forms are one construction, because "becomes" generates the effect
//! and "is" states it and the difference is carried above this node; and the duration is
//! deliberately not consumed here, so "until end of turn" is closed by
//! `rules/player_action/generate_continuous_effect.rs` as it is for the colors and the land types.

use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object::ActivePermanent;
use boseiju_tree::ability_tree::object_mods::object_mod;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The two articles a creature type is written behind: "a Zombie", "an Angel".
fn articles() -> [Token; 2] {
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
    .map(Token::EnglishArticle)
}

/// Builds the one modification behind "<object> <verb> <creature type>".
fn set_creature_type(permanent: &ActivePermanent, modification: &object_mod::ObjectSetCreatureType) -> ParserNode {
    ParserNode::ObjectModsEffect {
        effect: boseiju_tree::ability_tree::object_mods::ObjectModsEffect {
            object: permanent.clone(),
            modifications: std::iter::once(object_mod::ObjectMod::SetCreatureType(modification.clone())).collect(),
            #[cfg(feature = "spanned_tree")]
            span: permanent.span().merge(&modification.span()),
        },
    }
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "a <creature subtype>" is the type an object is said to become. One rule per subtype and per
     * article, because the id a rule is keyed on is the id of the value in the token. */
    let types_to_modifications = articles()
        .into_iter()
        .flat_map(|article| {
            boseiju_lexer::terminal::CreatureSubtype::all().map(move |subtype| ParserRule {
                expanded: RuleLhs::new(&[
                    ParserNode::LexerToken(article.clone()).id(),
                    ParserNode::LexerToken(Token::CreatureSubtype(subtype.clone())).id(),
                ]),
                merged: ParserNode::ObjectSetCreatureType {
                    modification: Default::default(),
                }
                .id(),
                reduction: |nodes: &[ParserNode]| match &nodes {
                    &[
                        ParserNode::LexerToken(Token::EnglishArticle(_)),
                        ParserNode::LexerToken(Token::CreatureSubtype(subtype)),
                    ] => Ok(ParserNode::ObjectSetCreatureType {
                        modification: object_mod::ObjectSetCreatureType::Replacing(subtype.clone()),
                    }),
                    _ => Err("Provided tokens do not match rule definition"),
                },
                creation_loc: ParserRuleDeclarationLocation::here(),
            })
        })
        .collect::<Vec<_>>();

    let tails = vec![
        /* "<creature type> in addition to its other types", as in "enchanted creature is a Zombie
         * in addition to its other types." Without the phrase the new type replaces the subtypes
         * the object had, so this is a different modification and not a decoration to drop. */
        rule! {
            [
                ParserNode::ObjectSetCreatureType { modification },
                ParserNode::LexerToken(Token::AdverbialAdditive(intermediate::AdverbialAdditive::InAdditionTo {
                    #[cfg(feature = "spanned_tree")]
                    span: in_addition_span,
                })),
                ParserNode::LexerToken(Token::EnglishPossessive(intermediate::EnglishPossessive::Its {
                    #[cfg(feature = "spanned_tree")]
                    span: its_span,
                })),
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Other {
                    #[cfg(feature = "spanned_tree")]
                    span: other_span,
                })),
                ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::Type {
                    #[cfg(feature = "spanned_tree")]
                    span: types_span,
                })),
            ] => ParserNode::ObjectSetCreatureType { modification } => {
                #[cfg(feature = "spanned_tree")]
                let _ = (in_addition_span, its_span, other_span, types_span);
                Ok(ParserNode::ObjectSetCreatureType {
                    modification: modification.in_addition_to_other_types(),
                })
            }
        },
        /* "<creature type> in addition to its other creature types", the wording that names the
         * type line row, as in "enchanted creature is a Wall in addition to its other creature
         * types." It says exactly what the shorter one says. */
        rule! {
            [
                ParserNode::ObjectSetCreatureType { modification },
                ParserNode::LexerToken(Token::AdverbialAdditive(intermediate::AdverbialAdditive::InAdditionTo {
                    #[cfg(feature = "spanned_tree")]
                    span: in_addition_span,
                })),
                ParserNode::LexerToken(Token::EnglishPossessive(intermediate::EnglishPossessive::Its {
                    #[cfg(feature = "spanned_tree")]
                    span: its_span,
                })),
                ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Other {
                    #[cfg(feature = "spanned_tree")]
                    span: other_span,
                })),
                ParserNode::LexerToken(Token::CardType(boseiju_lexer::terminal::CardType {
                    card_type: mtg_data::CardType::Creature,
                    #[cfg(feature = "spanned_tree")]
                    span: creature_span,
                })),
                ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::Type {
                    #[cfg(feature = "spanned_tree")]
                    span: types_span,
                })),
            ] => ParserNode::ObjectSetCreatureType { modification } => {
                #[cfg(feature = "spanned_tree")]
                let _ = (in_addition_span, its_span, other_span, creature_span, types_span);
                Ok(ParserNode::ObjectSetCreatureType {
                    modification: modification.in_addition_to_other_types(),
                })
            }
        },
    ];

    /* "<object> <verb> <creature type>": "enchanted creature is a Zombie in addition to its other
     * types.", "target creature becomes a Vampire in addition to its other types until end of
     * turn." */
    let objects_set_creature_types = super::characteristic_setting_verbs().map(|verb| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
            ParserNode::LexerToken(verb).id(),
            ParserNode::ObjectSetCreatureType {
                modification: Default::default(),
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
                ParserNode::LexerToken(Token::EnglishVerb(_)),
                ParserNode::ObjectSetCreatureType { modification },
            ] => Ok(set_creature_type(permanent, modification)),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    [
        types_to_modifications,
        tails,
        objects_set_creature_types.into_iter().collect::<Vec<_>>(),
    ]
    .into_iter()
    .flatten()
}
