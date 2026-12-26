//! "<permanent> is/are/becomes/become the chosen <characteristic>" and
//! "<permanent> is/are/becomes/become the <characteristic> of your choice".
//!
//! This is the same sentence `object_set_colors.rs` and `object_set_land_type.rs` read, with the
//! complement named instead of spelled out: "target land becomes the basic land type of your
//! choice until end of turn." (Reef Shaman) beside "target land becomes a Swamp until end of
//! turn." (Slimy Kavu), and "this creature is the chosen color." (Alloy Golem) beside "enchanted
//! creature is black." So it reduces to one more
//! [`object_mod::ObjectMod`] variant and borrows those files' shape wholesale: keyed on
//! [`ParserNode::PermanentActive`] because the sentence is the same whatever the subject is a
//! permanent of, the four verbs because "is" states the effect and "becomes" generates it, and
//! the duration deliberately not consumed because
//! `rules/player_action/generate_continuous_effect.rs` closes it above this node.
//!
//! The complement is its own node for the reason the land type is: built once, it is shared by
//! the four verbs instead of multiplied by them.
//!
//! Only the characteristic reaches the tree, because only the characteristic is in the text --
//! which color or which type is chosen is not written anywhere on the card. Which of the two
//! determiners was written *is* recorded, because they say different things: "the chosen color"
//! points back at a choice an earlier ability already made, "the color of your choice" makes the
//! choice as the effect applies.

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

/// Builds the one modification behind "<object> <verb> <chosen characteristic>".
fn set_chosen_characteristic(
    permanent: &ActivePermanent,
    modification: &object_mod::ObjectSetChosenCharacteristic,
) -> ParserNode {
    ParserNode::ObjectModsEffect {
        effect: boseiju_tree::ability_tree::object_mods::ObjectModsEffect {
            object: permanent.clone(),
            modifications: std::iter::once(object_mod::ObjectMod::SetChosenCharacteristic(modification.clone()))
                .collect(),
            #[cfg(feature = "spanned_tree")]
            span: permanent.span().merge(&modification.span()),
        },
    }
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    let complements = vec![
        /* "the chosen <characteristic>", as in "this land is the chosen type."
         * (Multiversal Passage) and "this creature is the chosen color." (Alloy Golem).
         *
         * The same three words the specifier reading takes in "creatures of the chosen type";
         * that one is introduced by a preposition and this one is not, which is what keeps the
         * complement reading and the specifier reading apart. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: the_span,
                })),
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::PastParticiple,
                    token: intermediate::PlayerAction::Choose {
                        #[cfg(feature = "spanned_tree")]
                        span: _chosen_span,
                    },
                })),
                ParserNode::Characteristic { characteristic },
            ] => ParserNode::ObjectSetChosenCharacteristic { modification } => {
                #[cfg(feature = "spanned_tree")]
                let _ = the_span;
                Ok(ParserNode::ObjectSetChosenCharacteristic {
                    modification: object_mod::ObjectSetChosenCharacteristic::PreviouslyChosen(characteristic.clone()),
                })
            }
        },
        /* "the <characteristic> of your choice", as in "target creature becomes the color of your
         * choice until end of turn." (Tidal Visionary) and "{t}: target land becomes the basic
         * land type of your choice until end of turn." (Reef Shaman). */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: the_span,
                })),
                ParserNode::Characteristic { characteristic },
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: _of_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                    #[cfg(feature = "spanned_tree")]
                    span: _your_span,
                })),
                ParserNode::LexerToken(Token::Mode(intermediate::Mode::Choice {
                    #[cfg(feature = "spanned_tree")]
                    span: _choice_span,
                })),
            ] => ParserNode::ObjectSetChosenCharacteristic { modification } => {
                #[cfg(feature = "spanned_tree")]
                let _ = the_span;
                Ok(ParserNode::ObjectSetChosenCharacteristic {
                    modification: object_mod::ObjectSetChosenCharacteristic::OfYourChoice(characteristic.clone()),
                })
            }
        },
    ];

    /* "<object> <verb> <chosen characteristic>" */
    let objects_set_chosen_characteristics = super::characteristic_setting_verbs().map(|verb| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::PermanentActive {
                permanent: Default::default(),
            }
            .id(),
            ParserNode::LexerToken(verb).id(),
            ParserNode::ObjectSetChosenCharacteristic {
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
                ParserNode::ObjectSetChosenCharacteristic { modification },
            ] => Ok(set_chosen_characteristic(permanent, modification)),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    });

    complements
        .into_iter()
        .chain(objects_set_chosen_characteristics)
}
