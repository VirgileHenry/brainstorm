use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object;
use idris::Idris;

/// The negated qualities: "nonland permanent", "noncreature spell", "nontoken creature".
///
/// Magic writes a negated quality as one word, and so does the lexer: `intermediate::NonKind`
/// has one arm per word and "nonland" lexes as a single token. Nothing in the grammar mentioned
/// that token, so every one of those wordings died on it — `NonLand` alone was 335 abilities,
/// and "nonland permanent" is 615 printings, "noncreature spell" 401, "nontoken creature" 238.
///
/// Two layers, which is how every other common specifier is wired: the token makes a
/// `NonSpecifier`, and the `NonSpecifier` lifts into each object family's specifier enum. The
/// families that own a noun then place it with the rules they already have — every one of them
/// carries a "<specifiers> <kind>" shape, which is the position English puts a negated quality
/// in, so no new placement rule is needed.
pub fn rules() -> impl Iterator<Item = ParserRule> {
    /* "<negated quality>" makes a non specifier.
     *
     * One rule per quality, because the id a rule is keyed on is the id of the *value* in the
     * token, not of the token family: `NonLand` and `NonToken` are two different ids. The
     * reduction is shared and reads the quality back out of whichever token matched. */
    let quality_to_specifier = intermediate::NonKind::all()
        .map(|quality| ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::NonKind(quality)).id()]),
            merged: ParserNode::NonSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LexerToken(Token::NonKind(quality))] => Ok(ParserNode::NonSpecifier {
                    specifier: object::specified_object::NonSpecifier {
                        quality: *quality,
                        #[cfg(feature = "spanned_tree")]
                        span: boseiju_span::Spanned::span(quality),
                    },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    let lifts = vec![
        /* "<non specifier>" is an artifact specifier, as in "noncreature artifact". */
        rule! {
            [
                ParserNode::NonSpecifier { specifier },
            ] => ParserNode::ArtifactSpecifier { specifier } => {
                Ok(ParserNode::ArtifactSpecifier {
                    specifier: object::specified_object::ArtifactSpecifier::Non(specifier.clone()),
                })
            }
        },
        /* "<non specifier>" is a card specifier, as in "nonland card". */
        rule! {
            [
                ParserNode::NonSpecifier { specifier },
            ] => ParserNode::CardSpecifier { specifier } => {
                Ok(ParserNode::CardSpecifier {
                    specifier: object::specified_object::CardSpecifier::Non(specifier.clone()),
                })
            }
        },
        /* "<non specifier>" is a creature specifier, as in "nontoken creature". */
        rule! {
            [
                ParserNode::NonSpecifier { specifier },
            ] => ParserNode::CreatureSpecifier { specifier } => {
                Ok(ParserNode::CreatureSpecifier {
                    specifier: object::specified_object::CreatureSpecifier::Non(specifier.clone()),
                })
            }
        },
        /* "<non specifier>" is an enchantment specifier, as in "noncreature enchantment". */
        rule! {
            [
                ParserNode::NonSpecifier { specifier },
            ] => ParserNode::EnchantmentSpecifier { specifier } => {
                Ok(ParserNode::EnchantmentSpecifier {
                    specifier: object::specified_object::EnchantmentSpecifier::Non(specifier.clone()),
                })
            }
        },
        /* "<non specifier>" is a land specifier, as in "nonbasic land". */
        rule! {
            [
                ParserNode::NonSpecifier { specifier },
            ] => ParserNode::LandSpecifier { specifier } => {
                Ok(ParserNode::LandSpecifier {
                    specifier: object::specified_object::LandSpecifier::Non(specifier.clone()),
                })
            }
        },
        /* "<non specifier>" is a permanent specifier, as in "nonland permanent". */
        rule! {
            [
                ParserNode::NonSpecifier { specifier },
            ] => ParserNode::PermanentSpecifier { specifier } => {
                Ok(ParserNode::PermanentSpecifier {
                    specifier: object::specified_object::PermanentSpecifier::Non(specifier.clone()),
                })
            }
        },
        /* "<non specifier>" is a spell specifier, as in "noncreature spell". */
        rule! {
            [
                ParserNode::NonSpecifier { specifier },
            ] => ParserNode::SpellSpecifier { specifier } => {
                Ok(ParserNode::SpellSpecifier {
                    specifier: object::specified_object::SpellSpecifier::Non(specifier.clone()),
                })
            }
        },
    ];

    [quality_to_specifier, lifts].into_iter().flatten()
}
