//! "<permanent> is/are/becomes/become/'s (not) <supertype>" and "<permanent> isn't/aren't
//! <supertype>".
//!
//! The fifth complement of the layer-4 type change `object_set_land_type.rs`,
//! `object_set_creature_type.rs` and `object_set_card_type.rs` read, written with the one row of
//! the type line [CR 205.4] none of them names: "enchanted permanent is legendary."
//! (In Bolas's Clutches), "enchanted land is snow." (Glittering Frost), "create a token that's a
//! copy of target creature, except it isn't legendary." (Helm of the Host, Miirym, Tempestra and
//! the rest of the copy effects), "~ isn't legendary if it's a token." (Aeve, Progenitor Ooze).
//!
//! Keyed on [`ParserNode::PermanentActive`], the subject every family in this directory takes, and
//! generated over `super::characteristic_setting_verbs()`, so the five copulas -- "is", "are",
//! "becomes", "become" and the contraction `D-229` added -- are one construction here as they are
//! there. The duration is deliberately not consumed, so "until end of turn" is still closed above
//! this node.
//!
//! **The negation is the one thing this family has that its four siblings do not.** No card says
//! "enchanted creature isn't black", but a great many say "except it isn't legendary", because a
//! copy would otherwise have the supertype of the thing it copies [CR 707.9]. English writes that
//! negation in two places and the parser sees two different shapes:
//!
//! - on the complement -- "it's **not** legendary", which lexes as the contraction followed by
//!   [`intermediate::EnglishNegation::No`]'s `Not` sibling. The complement rules below read it, so
//!   the sentence rule that takes a plain copula gets this for free.
//! - on the verb -- "it **isn't** legendary", which lexes as one
//!   [`intermediate::EnglishVerb::BeNot`] token and leaves the complement positive. The sentence
//!   rule for those two forms negates the complement itself, with
//!   [`object_mod::ObjectSetSupertype::negated`].
//!
//! Both end in the same [`object_mod::ObjectSetSupertype::NotHaving`], because they are the same
//! sentence.

use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object::ActivePermanent;
use boseiju_tree::ability_tree::object_mods::object_mod;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The two negated copulas: "isn't" for a singular subject, "aren't" for a plural one.
///
/// They are the negative of the first two of `super::characteristic_setting_verbs()` and they are
/// one token rather than a verb and a negation, which is why they need a rule of their own.
/// "wasn't" and "weren't" are the same token in [`boseiju_lexer::Tense::SimplePast`] and are
/// deliberately left out: a characteristic is set in the present, and the past forms are read by
/// the conditions that ask what happened to an object ("if it wasn't kicked").
pub(super) fn negated_characteristic_setting_verbs() -> [Token; 2] {
    [
        boseiju_lexer::Tense::ThirdPersonSingularPresent,
        boseiju_lexer::Tense::BaseForm,
    ]
    .map(|tense| {
        Token::EnglishVerb(intermediate::TensedEnglishVerb {
            token: intermediate::EnglishVerb::BeNot {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            tense,
        })
    })
}

/// The "not" a copula's complement may be written behind: "it's not legendary".
fn negation() -> Token {
    Token::EnglishNegation(intermediate::EnglishNegation::Not {
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    })
}

/// Builds the one modification behind "<object> <verb> <supertype>".
fn set_supertype(permanent: &ActivePermanent, modification: &object_mod::ObjectSetSupertype) -> ParserNode {
    ParserNode::ObjectModsEffect {
        effect: boseiju_tree::ability_tree::object_mods::ObjectModsEffect {
            object: permanent.clone(),
            modifications: std::iter::once(object_mod::ObjectMod::SetSupertype(modification.clone())).collect(),
            #[cfg(feature = "spanned_tree")]
            span: permanent.span().merge(&modification.span()),
        },
    }
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "<supertype>" is the complement an object is said to be, written bare: the word carries no
     * article, whether the subject is singular ("enchanted permanent is legendary.") or plural
     * ("enchanted lands are snow."). One rule per supertype, because the id a rule is keyed on is
     * the id of the value in the token. */
    let supertypes_to_modifications = boseiju_lexer::terminal::Supertype::all()
        .map(|supertype| ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::Supertype(supertype)).id()]),
            merged: ParserNode::ObjectSetSupertype {
                modification: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LexerToken(Token::Supertype(supertype))] => Ok(ParserNode::ObjectSetSupertype {
                    modification: object_mod::ObjectSetSupertype::Having(*supertype),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    /* "not <supertype>" is the same complement with the negation written on it rather than on the
     * verb: "except it's not legendary and it's a 4/4 hero in addition to its other types."
     * (Ember Island Production, Shaun Father of Synths, Delina Wild Mage). */
    let negated_supertypes_to_modifications = boseiju_lexer::terminal::Supertype::all()
        .map(|supertype| ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(negation()).id(),
                ParserNode::LexerToken(Token::Supertype(supertype)).id(),
            ]),
            merged: ParserNode::ObjectSetSupertype {
                modification: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::EnglishNegation(_)),
                    ParserNode::LexerToken(Token::Supertype(supertype)),
                ] => Ok(ParserNode::ObjectSetSupertype {
                    modification: object_mod::ObjectSetSupertype::NotHaving(*supertype),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    /* "<object> <verb> <supertype>": "enchanted permanent is legendary.", "enchanted land is
     * snow.", "except it's not legendary". */
    let objects_set_supertypes = super::characteristic_setting_verbs().map(|verb| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
            ParserNode::LexerToken(verb).id(),
            ParserNode::ObjectSetSupertype {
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
                ParserNode::LexerToken(_),
                ParserNode::ObjectSetSupertype { modification },
            ] => Ok(set_supertype(permanent, modification)),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    /* "<object> isn't/aren't <supertype>": "except it isn't legendary." The complement the rule
     * reads is the positive one, because the negation is inside the verb token, so the
     * modification is negated here. */
    let objects_do_not_set_supertypes = negated_characteristic_setting_verbs().map(|verb| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
            ParserNode::LexerToken(verb).id(),
            ParserNode::ObjectSetSupertype {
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
                ParserNode::LexerToken(_),
                ParserNode::ObjectSetSupertype { modification },
            ] => Ok(set_supertype(permanent, &modification.negated())),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    supertypes_to_modifications
        .into_iter()
        .chain(negated_supertypes_to_modifications)
        .chain(objects_set_supertypes)
        .chain(objects_do_not_set_supertypes)
}
