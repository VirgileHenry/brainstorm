use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_tree::ability_tree::object;
use idris::Idris;

/// A supertype used as a specifier on a card type: "basic land card", "legendary creature",
/// "snow permanent".
///
/// A supertype is written before the card types on a type line [CR 205.4a], and Oracle text keeps
/// that order when it refers to an object, so a supertype word always restricts the noun that
/// follows it. The grammar had no reading for the word at all: "destroy target legendary
/// creature." died on "legendary" with the deed still open, and so did every "search your library
/// for a basic land card".
///
/// Two layers, the same wiring as `type_specifiers` and every other common specifier (see
/// `non_specifiers`): the token makes a `SupertypeSpecifier`, and the `SupertypeSpecifier` lifts
/// into each object family's specifier enum. The families then place it with the "<specifiers>
/// <kind>" rules they already have, which is the position English puts the supertype word in, so
/// no placement rule is needed.
///
/// The card and spell families are left out for the reason `type_specifiers` spells out:
/// "<supertype> <card type> card" already reaches this specifier transitively, through
/// `CardKind::Permanent` over the specified permanent these rules build, and a lift there would
/// give the same span a second, differently-shaped derivation for no new wording. The planeswalker
/// family is left out too, for the same reason it has no type specifier.
pub fn rules() -> impl Iterator<Item = ParserRule> {
    /* "<supertype>" makes a supertype specifier.
     *
     * One rule per supertype, because the id a rule is keyed on is the id of the *value* in the
     * token, not of the token family. The reduction is shared and reads the supertype back out of
     * whichever token matched. */
    let supertypes_to_specifiers = boseiju_lexer::terminal::Supertype::all()
        .map(|supertype| ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::Supertype(supertype)).id()]),
            merged: ParserNode::SupertypeSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LexerToken(Token::Supertype(supertype))] => Ok(ParserNode::SupertypeSpecifier {
                    specifier: object::specified_object::SupertypeSpecifier {
                        supertype: *supertype,
                        #[cfg(feature = "spanned_tree")]
                        span: boseiju_span::Spanned::span(supertype),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    let lifts = vec![
        /* "<supertype specifier>" is an artifact specifier, as in "legendary artifact". */
        rule! {
            [
                ParserNode::SupertypeSpecifier { specifier },
            ] => ParserNode::ArtifactSpecifier { specifier } => {
                Ok(ParserNode::ArtifactSpecifier {
                    specifier: object::specified_object::ArtifactSpecifier::Supertype(specifier.clone()),
                })
            }
        },
        /* "<supertype specifier>" is a creature specifier, as in "legendary creature". */
        rule! {
            [
                ParserNode::SupertypeSpecifier { specifier },
            ] => ParserNode::CreatureSpecifier { specifier } => {
                Ok(ParserNode::CreatureSpecifier {
                    specifier: object::specified_object::CreatureSpecifier::Supertype(specifier.clone()),
                })
            }
        },
        /* "<supertype specifier>" is an enchantment specifier, as in "world enchantment". */
        rule! {
            [
                ParserNode::SupertypeSpecifier { specifier },
            ] => ParserNode::EnchantmentSpecifier { specifier } => {
                Ok(ParserNode::EnchantmentSpecifier {
                    specifier: object::specified_object::EnchantmentSpecifier::Supertype(specifier.clone()),
                })
            }
        },
        /* "<supertype specifier>" is a land specifier, as in "basic land". */
        rule! {
            [
                ParserNode::SupertypeSpecifier { specifier },
            ] => ParserNode::LandSpecifier { specifier } => {
                Ok(ParserNode::LandSpecifier {
                    specifier: object::specified_object::LandSpecifier::Supertype(specifier.clone()),
                })
            }
        },
        /* "<supertype specifier>" is a permanent specifier, as in "legendary permanent". */
        rule! {
            [
                ParserNode::SupertypeSpecifier { specifier },
            ] => ParserNode::PermanentSpecifier { specifier } => {
                Ok(ParserNode::PermanentSpecifier {
                    specifier: object::specified_object::PermanentSpecifier::Supertype(specifier.clone()),
                })
            }
        },
    ];

    [supertypes_to_specifiers, lifts].into_iter().flatten()
}
