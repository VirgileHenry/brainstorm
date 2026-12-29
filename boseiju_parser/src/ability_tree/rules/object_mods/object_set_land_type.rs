//! "<permanent> is/are/becomes/become a <land type>", with or without "in addition to its other
//! (land) types".
//!
//! Changing an object's types is a continuous effect over that object [CR 613.1d, layer 4], so it
//! lands in the same [`object_mod::ObjectMod`] slot as the colors its sibling
//! `object_set_colors.rs` sets, one layer below. That file is the model for all of this and the
//! two read the same sentence with a different complement: "target land becomes black until end of
//! turn." next to "target land becomes a swamp until end of turn." (Slimy Kavu).
//!
//! Keyed on [`ParserNode::PermanentActive`] for the reason the colors are: the sentence is the
//! same whatever the subject is a permanent of, and "enchanted land" (Evil Presence), "each land"
//! (Urborg, Tomb of Yawgmoth) and "target land" all reduce to it already.
//!
//! The four verb forms are one construction and the duration is deliberately not consumed here,
//! both exactly as in `object_set_colors.rs`: "becomes" generates the effect and "is" states it,
//! and "until end of turn" is closed above this node.
//!
//! The land-type phrase is its own node rather than inlined into the verb rules, because the id a
//! rule is keyed on is the id of the *value* in the token: one rule per land type is unavoidable,
//! and building the phrase once keeps that from being multiplied by the four verbs and the three
//! tails. It also gives "in addition to its other types" one place to attach.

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

/// The two articles a land type is written behind: "a swamp", "an island".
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

/// Builds the one modification behind "<object> <verb> <land type>".
fn set_land_type(permanent: &ActivePermanent, modification: &object_mod::ObjectSetLandType) -> ParserNode {
    ParserNode::ObjectModsEffect {
        effect: boseiju_tree::ability_tree::object_mods::ObjectModsEffect {
            object: permanent.clone(),
            modifications: std::iter::once(object_mod::ObjectMod::SetLandType(modification.clone())).collect(),
            #[cfg(feature = "spanned_tree")]
            span: permanent.span().merge(&modification.span()),
        },
    }
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "a <land type>" is the type an object is said to become.
     *
     * One rule per land type and per article, because the id a rule is keyed on is the id of the
     * value in the token. The reduction is shared and reads the type back out of whichever token
     * matched. */
    let types_to_modifications = articles()
        .into_iter()
        .flat_map(|article| {
            boseiju_lexer::terminal::LandSubtype::all().map(move |subtype| ParserRule {
                expanded: RuleLhs::new(&[
                    ParserNode::LexerToken(article.clone()).id(),
                    ParserNode::LexerToken(Token::LandSubtype(subtype)).id(),
                ]),
                merged: ParserNode::ObjectSetLandType {
                    modification: Default::default(),
                }
                .id(),
                reduction: |nodes: &[ParserNode]| match &nodes {
                    &[
                        ParserNode::LexerToken(Token::EnglishArticle(_)),
                        ParserNode::LexerToken(Token::LandSubtype(subtype)),
                    ] => Ok(ParserNode::ObjectSetLandType {
                        modification: object_mod::ObjectSetLandType::Replacing(*subtype),
                    }),
                    _ => Err("Provided tokens do not match rule definition"),
                },
                creation_loc: ParserRuleDeclarationLocation::here(),
            })
        })
        .collect::<Vec<_>>();

    /* "<land type>" with no article at all is the same type, written behind a plural subject:
     * "all mountains are plains." (Glaciers), "nonbasic lands are islands." (Harbinger of the
     * Seas), "all lands are swamps."
     *
     * A plural subject takes a plural complement and English writes that one bare, so the article
     * the rules above are generated behind is not optional punctuation -- it is absent. The lexer
     * already folds the plural into the singular token ("islands" and "island" are one
     * `LandSubtype`), so the modification is the same one and only the article has to go.
     *
     * One rule per land type, for the reason the articled ones are one rule per type and per
     * article. */
    let articleless_types_to_modifications = boseiju_lexer::terminal::LandSubtype::all()
        .map(|subtype| ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::LandSubtype(subtype)).id()]),
            merged: ParserNode::ObjectSetLandType {
                modification: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LexerToken(Token::LandSubtype(subtype))] => Ok(ParserNode::ObjectSetLandType {
                    modification: object_mod::ObjectSetLandType::Replacing(*subtype),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    /* The tails below are generated over both possessives, because a plural subject writes the
     * phrase with the plural one: "each land is a forest in addition to **its** other types."
     * (Yavimaya, Cradle of Growth) next to "all lands are islands in addition to **their** other
     * types." (Stormtide Leviathan, Swampbenders, Dune Chanter). The two say the same thing about
     * the same modification -- the possessive agrees with the subject and carries nothing of its
     * own -- so the rules are one shape read with two tokens. */
    let possessives = [
        intermediate::EnglishPossessive::Its {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::EnglishPossessive::Their {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ];
    let tails = possessives
        .into_iter()
        .flat_map(|possessive| {
            [
                /* "<land type> in addition to its other types", as in "each land is a forest in
                 * addition to its other types." (Yavimaya, Cradle of Growth).
                 *
                 * Without the phrase the new type replaces the ones the object had [CR 305.7], so
                 * this is a different modification and not a decoration to drop. */
                rule! {
                    [
                        ParserNode::ObjectSetLandType { modification },
                        ParserNode::LexerToken(Token::AdverbialAdditive(intermediate::AdverbialAdditive::InAdditionTo {
                            #[cfg(feature = "spanned_tree")]
                            span: _in_addition_span,
                        })),
                        /* The id depends on which possessive this rule was generated for, and the
                         * pattern below only binds it -- hence the explicit id expression. */
                        ParserNode::LexerToken(Token::EnglishPossessive(_possessive))
                            = ParserNode::LexerToken(Token::EnglishPossessive(possessive)),
                        ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Other {
                            #[cfg(feature = "spanned_tree")]
                            span: _other_span,
                        })),
                        ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::Type {
                            #[cfg(feature = "spanned_tree")]
                            span: _types_span,
                        })),
                    ] => ParserNode::ObjectSetLandType { modification } => {
                        Ok(ParserNode::ObjectSetLandType {
                            modification: modification.in_addition_to_other_types(),
                        })
                    }
                },
                /* "<land type> in addition to its other land types", the wording that names the
                 * type line row, as in "each land is a swamp in addition to its other land types."
                 * (Urborg, Tomb of Yawgmoth). It says exactly what the shorter one says. */
                rule! {
                    [
                        ParserNode::ObjectSetLandType { modification },
                        ParserNode::LexerToken(Token::AdverbialAdditive(intermediate::AdverbialAdditive::InAdditionTo {
                            #[cfg(feature = "spanned_tree")]
                            span: _in_addition_span,
                        })),
                        ParserNode::LexerToken(Token::EnglishPossessive(_possessive))
                            = ParserNode::LexerToken(Token::EnglishPossessive(possessive)),
                        ParserNode::LexerToken(Token::EnglishDeterminer(intermediate::EnglishDeterminer::Other {
                            #[cfg(feature = "spanned_tree")]
                            span: _other_span,
                        })),
                        ParserNode::LexerToken(Token::CardType(boseiju_lexer::terminal::CardType {
                            card_type: mtg_data::CardType::Land,
                            #[cfg(feature = "spanned_tree")]
                            span: _land_span,
                        })),
                        ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::Type {
                            #[cfg(feature = "spanned_tree")]
                            span: _types_span,
                        })),
                    ] => ParserNode::ObjectSetLandType { modification } => {
                        Ok(ParserNode::ObjectSetLandType {
                            modification: modification.in_addition_to_other_types(),
                        })
                    }
                },
            ]
        })
        .collect::<Vec<_>>();

    /* "<object> <verb> <land type>": "enchanted land is a swamp." (Evil Presence), "target land
     * becomes a swamp until end of turn." (Slimy Kavu), "each land is a swamp in addition to its
     * other land types." (Urborg, Tomb of Yawgmoth). */
    let objects_set_land_types = super::characteristic_setting_verbs().map(|verb| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
            ParserNode::LexerToken(verb).id(),
            ParserNode::ObjectSetLandType {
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
                ParserNode::ObjectSetLandType { modification },
            ] => Ok(set_land_type(permanent, modification)),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    [
        types_to_modifications,
        articleless_types_to_modifications,
        tails,
        objects_set_land_types.into_iter().collect::<Vec<_>>(),
    ]
    .into_iter()
    .flatten()
}
