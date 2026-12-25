use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_tree::ability_tree::object;
use idris::Idris;

/// A card type used as a specifier on another card type: "artifact creature", "artifact land",
/// "enchantment creature".
///
/// A permanent may have several card types at once [CR 205.2b] and Oracle text spells that by
/// stacking the type words, the last one being the noun the reference is built on. Every one of
/// those words lexes as the same `terminal::CardType` token, and the grammar only ever read that
/// token as a *kind*, so the second type word always found a complete object reference already
/// built and nothing to attach itself to: "destroy target artifact creature." died on the dot
/// with "creature" consumed and no deed closed.
///
/// Two layers, the same wiring as every other common specifier (see `non_specifiers`): the token
/// makes a `TypeSpecifier`, and the `TypeSpecifier` lifts into each object family's specifier
/// enum. The families then place it with the "<specifiers> <kind>" rules they already have, which
/// is exactly the position English puts the restricting type word in, so no placement rule is
/// needed.
///
/// The card and spell families are deliberately left out. "<card type> card" and "<card type>
/// spell" already parse, through `CardKind::Permanent` / the spell kinds, which take a whole
/// `SpecifiedPermanent` as the noun's content — so a specifier lift there would give the same span
/// a second, differently-shaped derivation for no new wording. They pick the type specifier up
/// transitively instead: "artifact creature card" is `CardKind::Permanent` over the
/// `SpecifiedCreature` these rules build.
pub fn rules() -> impl Iterator<Item = ParserRule> {
    /* "<card type>" makes a type specifier.
     *
     * One rule per card type, because the id a rule is keyed on is the id of the *value* in the
     * token, not of the token family. The reduction is shared and reads the type back out of
     * whichever token matched. */
    let types_to_specifiers = boseiju_lexer::terminal::CardType::all()
        .map(|card_type| ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::CardType(card_type)).id()]),
            merged: ParserNode::TypeSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LexerToken(Token::CardType(card_type))] => Ok(ParserNode::TypeSpecifier {
                    specifier: object::specified_object::TypeSpecifier {
                        card_type: *card_type,
                        #[cfg(feature = "spanned_tree")]
                        span: boseiju_span::Spanned::span(card_type),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    let lifts = vec![
        /* "<type specifier>" is an artifact specifier, as in "creature artifact". */
        rule! {
            [
                ParserNode::TypeSpecifier { specifier },
            ] => ParserNode::ArtifactSpecifier { specifier } => {
                Ok(ParserNode::ArtifactSpecifier {
                    specifier: object::specified_object::ArtifactSpecifier::Type(specifier.clone()),
                })
            }
        },
        /* "<type specifier>" is a creature specifier, as in "artifact creature". */
        rule! {
            [
                ParserNode::TypeSpecifier { specifier },
            ] => ParserNode::CreatureSpecifier { specifier } => {
                Ok(ParserNode::CreatureSpecifier {
                    specifier: object::specified_object::CreatureSpecifier::Type(specifier.clone()),
                })
            }
        },
        /* "<type specifier>" is an enchantment specifier, as in "artifact enchantment". */
        rule! {
            [
                ParserNode::TypeSpecifier { specifier },
            ] => ParserNode::EnchantmentSpecifier { specifier } => {
                Ok(ParserNode::EnchantmentSpecifier {
                    specifier: object::specified_object::EnchantmentSpecifier::Type(specifier.clone()),
                })
            }
        },
        /* "<type specifier>" is a land specifier, as in "artifact land". */
        rule! {
            [
                ParserNode::TypeSpecifier { specifier },
            ] => ParserNode::LandSpecifier { specifier } => {
                Ok(ParserNode::LandSpecifier {
                    specifier: object::specified_object::LandSpecifier::Type(specifier.clone()),
                })
            }
        },
        /* "<type specifier>" is a permanent specifier, as in "artifact permanent". */
        rule! {
            [
                ParserNode::TypeSpecifier { specifier },
            ] => ParserNode::PermanentSpecifier { specifier } => {
                Ok(ParserNode::PermanentSpecifier {
                    specifier: object::specified_object::PermanentSpecifier::Type(specifier.clone()),
                })
            }
        },
    ];

    [types_to_specifiers, lifts].into_iter().flatten()
}
