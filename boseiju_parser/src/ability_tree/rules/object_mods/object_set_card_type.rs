//! "<permanent> is/are/becomes/become (a) <card type> in addition to its/their other types".
//!
//! The third complement of the same layer-4 type change `object_set_land_type.rs` and
//! `object_set_creature_type.rs` read, written with a row of the type line instead of a subtype of
//! it: "target land becomes an artifact in addition to its other types." (Liquimetal Coating),
//! "all permanents are artifacts in addition to their other types." (Mycosynth Lattice),
//! "enchanted permanent is a creature in addition to its other types."
//!
//! Two things are deliberately different from its two siblings.
//!
//! - **The whole phrase is one rule, tail included.** The siblings build the bare complement
//!   first -- "a Swamp", "a Zombie" -- and let a second rule add "in addition to its other
//!   types" on top of it. Doing that here would put a rule behind "a creature" and "an artifact",
//!   which the corpus writes tens of thousands of times in every other construction there is, for
//!   a reading it never writes in this one: all thirty-odd card-type changes carry the phrase.
//!   So the phrase is required, and nothing new is derivable over a bare card type.
//! - **The article is optional and "their" is read as well as "its".** A plural subject drops the
//!   article and takes the plural possessive -- "all permanents are artifacts in addition to
//!   their other types.", "those creatures are Vehicles in addition to their other types." --
//!   and the card-type token is the same whether the text writes it singular or plural, because
//!   `terminal::CardType` lexes both.
//!
//! The duration is not consumed here, as in both siblings, so "until end of turn" is still closed
//! above this node by `rules/player_action/generate_continuous_effect.rs`.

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

/// The two articles a singular card type is written behind: "a creature", "an artifact".
fn articles() -> [intermediate::EnglishArticle; 2] {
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
}

/// The two possessives the tail is written with: "its other types" for a singular subject,
/// "their other types" for a plural one.
pub(super) fn possessives() -> [intermediate::EnglishPossessive; 2] {
    [
        intermediate::EnglishPossessive::Its {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::EnglishPossessive::Their {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ]
}

/// Builds the one modification behind "<object> <verb> <card type> in addition to its other
/// types".
fn set_card_type(permanent: &ActivePermanent, modification: &object_mod::ObjectSetCardType) -> ParserNode {
    ParserNode::ObjectModsEffect {
        effect: boseiju_tree::ability_tree::object_mods::ObjectModsEffect {
            object: permanent.clone(),
            modifications: std::iter::once(object_mod::ObjectMod::SetCardType(modification.clone())).collect(),
            #[cfg(feature = "spanned_tree")]
            span: permanent.span().merge(&modification.span()),
        },
    }
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "(a) <card type> in addition to its/their other types" is the complement an object is said
     * to become. One rule per card type, per article and per possessive, because the id a rule is
     * keyed on is the id of the value in the token. */
    let complements = boseiju_lexer::terminal::CardType::all()
        .flat_map(|card_type| {
            possessives().into_iter().flat_map(move |possessive| {
                let with_article = articles().map(|article| {
                    let (card_type, possessive) = (card_type, possessive.clone());
                    rule! {
                        [
                            /* Each of the three ids below depends on the value this rule was
                             * generated for, and the patterns only bind them. */
                            ParserNode::LexerToken(Token::EnglishArticle(_article))
                                = ParserNode::LexerToken(Token::EnglishArticle(article.clone())),
                            ParserNode::LexerToken(Token::CardType(card_type))
                                = ParserNode::LexerToken(Token::CardType(card_type)),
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
                        ] => ParserNode::ObjectSetCardType { modification } => {
                            Ok(ParserNode::ObjectSetCardType {
                                modification: object_mod::ObjectSetCardType::InAdditionToOtherTypes(*card_type),
                            })
                        }
                    }
                });

                /* The same complement with no article, which is how a plural subject writes it:
                 * "all permanents are artifacts in addition to their other types." */
                let without_article = {
                    let (card_type, possessive) = (card_type, possessive.clone());
                    rule! {
                        [
                            ParserNode::LexerToken(Token::CardType(card_type))
                                = ParserNode::LexerToken(Token::CardType(card_type)),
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
                        ] => ParserNode::ObjectSetCardType { modification } => {
                            Ok(ParserNode::ObjectSetCardType {
                                modification: object_mod::ObjectSetCardType::InAdditionToOtherTypes(*card_type),
                            })
                        }
                    }
                };

                with_article.into_iter().chain(std::iter::once(without_article))
            })
        })
        .collect::<Vec<_>>();

    /* "<object> <verb> <card type> in addition to its other types": "target land becomes an
     * artifact in addition to its other types.", "all permanents are artifacts in addition to
     * their other types." */
    let objects_set_card_types = super::characteristic_setting_verbs().map(|verb| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
            ParserNode::LexerToken(verb).id(),
            ParserNode::ObjectSetCardType {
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
                ParserNode::ObjectSetCardType { modification },
            ] => Ok(set_card_type(permanent, modification)),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    complements
        .into_iter()
        .chain(objects_set_card_types.into_iter().collect::<Vec<_>>())
}
