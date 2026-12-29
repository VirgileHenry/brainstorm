//! Rules for [`boseiju_tree::ability_tree::object::specified_object::ChosenCharacteristicSpecifier`],
//! the reader half of the chosen-characteristic wording: "creatures of the chosen type",
//! "spells you cast of the chosen color", "creatures you control with the chosen name".
//!
//! The construction rule and the lifts into the seven object families live together here
//! rather than one lift per `<family>_specifiers.rs`, because all seven are the same single
//! rule over the same node and reading them side by side is what shows they agree.

use crate::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* Both prepositions the corpus writes. Which one a card uses follows from the
     * characteristic rather than the other way round -- an object is *of* a type and *with*
     * a name -- so the specifier records only the characteristic and both are accepted. */
    let prepositions = [
        intermediate::EnglishPreposition::Of {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        intermediate::EnglishPreposition::With {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
    ];

    let construction = prepositions.into_iter().map(|preposition| {
        /* "<preposition> the chosen <characteristic>" is a chosen-characteristic specifier */
        rule! {
            [
                /* The id depends on which preposition this rule was generated for, and the
                 * pattern below only binds it -- hence the explicit id expression. */
                ParserNode::LexerToken(Token::EnglishPreposition(_preposition))
                    = ParserNode::LexerToken(Token::EnglishPreposition(preposition)),
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: _the_span,
                })),
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    tense: boseiju_lexer::Tense::PastParticiple,
                    token: intermediate::PlayerAction::Choose {
                        #[cfg(feature = "spanned_tree")]
                        span: _chosen_span,
                    },
                })),
                ParserNode::Characteristic { characteristic },
            ] => ParserNode::ChosenCharacteristicSpecifier { specifier } => {
                Ok(ParserNode::ChosenCharacteristicSpecifier {
                    specifier: object::specified_object::ChosenCharacteristicSpecifier {
                        characteristic: characteristic.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: _preposition.span().merge(&characteristic.span()),
                    },
                })
            }
        }
    });

    let lifts = vec![
        /* "<chosen characteristic specifier>" is an artifact specifier */
        rule! {
            [
                ParserNode::ChosenCharacteristicSpecifier { specifier },
            ] => ParserNode::ArtifactSpecifier { specifier } => {
                Ok(ParserNode::ArtifactSpecifier {
                    specifier: object::specified_object::ArtifactSpecifier::ChosenCharacteristic(specifier.clone()),
                })
            }
        },
        /* "<chosen characteristic specifier>" is a card specifier */
        rule! {
            [
                ParserNode::ChosenCharacteristicSpecifier { specifier },
            ] => ParserNode::CardSpecifier { specifier } => {
                Ok(ParserNode::CardSpecifier {
                    specifier: object::specified_object::CardSpecifier::ChosenCharacteristic(specifier.clone()),
                })
            }
        },
        /* "<chosen characteristic specifier>" is a creature specifier */
        rule! {
            [
                ParserNode::ChosenCharacteristicSpecifier { specifier },
            ] => ParserNode::CreatureSpecifier { specifier } => {
                Ok(ParserNode::CreatureSpecifier {
                    specifier: object::specified_object::CreatureSpecifier::ChosenCharacteristic(specifier.clone()),
                })
            }
        },
        /* "<chosen characteristic specifier>" is an enchantment specifier */
        rule! {
            [
                ParserNode::ChosenCharacteristicSpecifier { specifier },
            ] => ParserNode::EnchantmentSpecifier { specifier } => {
                Ok(ParserNode::EnchantmentSpecifier {
                    specifier: object::specified_object::EnchantmentSpecifier::ChosenCharacteristic(specifier.clone()),
                })
            }
        },
        /* "<chosen characteristic specifier>" is a land specifier */
        rule! {
            [
                ParserNode::ChosenCharacteristicSpecifier { specifier },
            ] => ParserNode::LandSpecifier { specifier } => {
                Ok(ParserNode::LandSpecifier {
                    specifier: object::specified_object::LandSpecifier::ChosenCharacteristic(specifier.clone()),
                })
            }
        },
        /* "<chosen characteristic specifier>" is a permanent specifier */
        rule! {
            [
                ParserNode::ChosenCharacteristicSpecifier { specifier },
            ] => ParserNode::PermanentSpecifier { specifier } => {
                Ok(ParserNode::PermanentSpecifier {
                    specifier: object::specified_object::PermanentSpecifier::ChosenCharacteristic(specifier.clone()),
                })
            }
        },
        /* "<chosen characteristic specifier>" is a spell specifier */
        rule! {
            [
                ParserNode::ChosenCharacteristicSpecifier { specifier },
            ] => ParserNode::SpellSpecifier { specifier } => {
                Ok(ParserNode::SpellSpecifier {
                    specifier: object::specified_object::SpellSpecifier::ChosenCharacteristic(specifier.clone()),
                })
            }
        },
    ];

    construction.chain(lifts)
}
