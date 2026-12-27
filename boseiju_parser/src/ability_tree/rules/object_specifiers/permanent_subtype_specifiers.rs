use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_tree::ability_tree::object;
use idris::Idris;

/// A subtype written in front of "permanent": "a Mercenary permanent card", "an Aura permanent".
///
/// `PermanentSpecifier` already has `Supertype`, `Color` and `Type`, so "legendary permanent",
/// "red permanent" and "artifact permanent" all parse. A *subtype* had no permanent specifier at
/// all, which left the whole tutor family with no parse: "search your library for a Mercenary
/// permanent card with mana value 2 or less, put it onto the battlefield, then shuffle." is the
/// same sentence as the "artifact permanent card" one that parses, one word apart.
///
/// The word cannot be read as a kind here the way it is in "destroy target Mercenary": the noun
/// the reference is built on is "permanent", and a reference has one kind. So the subtype is a
/// specifier, and `PermanentSubtypeSpecifier` keeps which family it came from, because a subtype
/// names its card type as well as itself.
///
/// One rule per subtype per family, because the id a rule is keyed on is the id of the *value* in
/// the token, not of the token family -- the same shape `type_specifiers` uses for card types and
/// `specified_creature::creature_specifiers` uses for creature subtypes. The reduction is shared
/// and reads the subtype back out of whichever token matched.
pub fn rules() -> impl Iterator<Item = ParserRule> {
    let artifact_subtypes = boseiju_lexer::terminal::ArtifactSubtype::all()
        .map(|subtype| ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::ArtifactSubtype(subtype)).id()]),
            merged: ParserNode::PermanentSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LexerToken(Token::ArtifactSubtype(subtype))] => Ok(ParserNode::PermanentSpecifier {
                    specifier: object::specified_object::PermanentSpecifier::Subtype(
                        object::specified_object::PermanentSubtypeSpecifier::Artifact(
                            object::specified_object::ArtifactSubtypeSpecifier {
                                subtype: subtype.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: boseiju_span::Spanned::span(subtype),
                            },
                        ),
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    let creature_subtypes = boseiju_lexer::terminal::CreatureSubtype::all()
        .map(|subtype| ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::CreatureSubtype(subtype)).id()]),
            merged: ParserNode::PermanentSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LexerToken(Token::CreatureSubtype(subtype))] => Ok(ParserNode::PermanentSpecifier {
                    specifier: object::specified_object::PermanentSpecifier::Subtype(
                        object::specified_object::PermanentSubtypeSpecifier::Creature(
                            object::specified_object::CreatureSubtypeSpecifier {
                                subtype: subtype.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: boseiju_span::Spanned::span(subtype),
                            },
                        ),
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    let enchantment_subtypes = boseiju_lexer::terminal::EnchantmentSubtype::all()
        .map(|subtype| ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::EnchantmentSubtype(subtype)).id()]),
            merged: ParserNode::PermanentSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LexerToken(Token::EnchantmentSubtype(subtype))] => Ok(ParserNode::PermanentSpecifier {
                    specifier: object::specified_object::PermanentSpecifier::Subtype(
                        object::specified_object::PermanentSubtypeSpecifier::Enchantment(
                            object::specified_object::EnchantmentSubtypeSpecifier {
                                subtype: subtype.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: boseiju_span::Spanned::span(subtype),
                            },
                        ),
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    let land_subtypes = boseiju_lexer::terminal::LandSubtype::all()
        .map(|subtype| ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::LandSubtype(subtype)).id()]),
            merged: ParserNode::PermanentSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LexerToken(Token::LandSubtype(subtype))] => Ok(ParserNode::PermanentSpecifier {
                    specifier: object::specified_object::PermanentSpecifier::Subtype(
                        object::specified_object::PermanentSubtypeSpecifier::Land(
                            object::specified_object::LandSubtypeSpecifier {
                                subtype: subtype.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: boseiju_span::Spanned::span(subtype),
                            },
                        ),
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    let planeswalker_subtypes = boseiju_lexer::terminal::PlaneswalkerSubtype::all()
        .map(|subtype| ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::PlaneswalkerSubtype(subtype)).id()]),
            merged: ParserNode::PermanentSpecifier {
                specifier: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LexerToken(Token::PlaneswalkerSubtype(subtype))] => Ok(ParserNode::PermanentSpecifier {
                    specifier: object::specified_object::PermanentSpecifier::Subtype(
                        object::specified_object::PermanentSubtypeSpecifier::Planeswalker(
                            object::specified_object::PlaneswalkerSubtypeSpecifier {
                                subtype: subtype.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: boseiju_span::Spanned::span(subtype),
                            },
                        ),
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        })
        .collect::<Vec<_>>();

    [
        artifact_subtypes,
        creature_subtypes,
        enchantment_subtypes,
        land_subtypes,
        planeswalker_subtypes,
    ]
    .into_iter()
    .flatten()
}
