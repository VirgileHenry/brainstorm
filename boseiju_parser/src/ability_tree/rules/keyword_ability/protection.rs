use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::ability;
use boseiju_tree::ability_tree::object;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Splices "<quality> and from <quality>" into a flat coordination.
///
/// The rule below is binary, so "from a and from b and from c" nests to the
/// left; when the left hand side already is a coordination its qualities are
/// spliced in instead of nested, so that every quality of one enumeration ends
/// up a sibling of the others. This is what `rules/object/all_of.rs` does for
/// object references (D-105).
fn all_of_qualities(
    left: &ability::keyword_ability::ProtectionQuality,
    right: &ability::keyword_ability::ProtectionQuality,
) -> Result<ability::keyword_ability::ProtectionQuality, &'static str> {
    use ability::keyword_ability::ProtectionQuality;

    const TOO_MANY: &str = "Too many qualities for a single protection ability";

    let mut references = boseiju_tree::HeapArrayVec::new();
    match left {
        ProtectionQuality::AllOf(already) => {
            for quality in already.references.iter() {
                references.try_push(quality.clone()).map_err(|_| TOO_MANY)?;
            }
        }
        left => references.try_push(left.clone()).map_err(|_| TOO_MANY)?,
    }
    references.try_push(right.clone()).map_err(|_| TOO_MANY)?;

    Ok(ProtectionQuality::AllOf(object::AllOf {
        references,
        #[cfg(feature = "spanned_tree")]
        span: left.span().merge(&right.span()),
    }))
}

/// "protection from <quality>".
///
/// The word "protection" alone already reduces, as a
/// [`boseiju_lexer::terminal::StandaloneKeywordAbility`], and that reading is
/// what every "protection from ..." printing died on: the parse closed the
/// keyword and then had no rule for the preposition. These rules consume the
/// argument the ability always has (CR 702.16).
///
/// The quality is a node of its own rather than the colour specifier it used to
/// be read as, because the argument is written in more than one shape and only
/// the shapes compose: "protection from black and from red" is 31 printings
/// (Auriok Champion, Mirran Crusader, Phyrexian Crusader, Sabertooth Nishoba),
/// and reading that off the finished keyword ability would mean a rule keyed on
/// every [`ParserNode::KeywordAbility`] that then has to `Err` on the ones that
/// are not protection, which fails the whole card. With the quality lifted out,
/// the coordination is one rule between two qualities and every quality CR
/// 702.16b allows — a card type, a subtype, a card name, "everything" — joins by
/// adding one lifting rule and one
/// [`ability::keyword_ability::ProtectionQuality`] variant, coordination
/// included.
pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "<card type>" is a protection quality: "protection from artifacts",
     * "protection from creatures", "protection from enchantments",
     * "protection from instants".
     *
     * One rule per card type, because the id a rule is keyed on is the id of the *value* in
     * the token, not of the token family. The reduction is shared and reads the type back out
     * of whichever token matched, the way `object_specifiers/type_specifiers` does. */
    let card_type_qualities = boseiju_lexer::terminal::CardType::all().map(|card_type| crate::ability_tree::rules::ParserRule {
        expanded: crate::ability_tree::rules::RuleLhs::new(&[ParserNode::LexerToken(Token::CardType(card_type)).id()]),
        merged: ParserNode::ProtectionQuality {
            quality: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[ParserNode::LexerToken(Token::CardType(card_type))] => Ok(ParserNode::ProtectionQuality {
                quality: ability::keyword_ability::ProtectionQuality::CardType(*card_type),
            }),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: crate::ability_tree::rules::ParserRuleDeclarationLocation::here(),
    });

    [
        /* "<color>" is a protection quality */
        rule! {
            [ParserNode::ColorSpecifier { specifier }] => ParserNode::ProtectionQuality { quality } => {
                Ok(ParserNode::ProtectionQuality {
                    quality: ability::keyword_ability::ProtectionQuality::Color(specifier.clone()),
                })
            }
        },
        /* "the chosen <characteristic>" is a protection quality: "protection from the chosen
         * color" (Ward Sliver), "protection from the chosen card name" (Runed Halo). The
         * "from" belongs to the keyword rule below, so the quality is the three words that
         * name the choice -- the same three
         * `object_specifiers/chosen_characteristic_specifiers.rs` reads after "of" and
         * "with", down to the past participle of "choose". */
        rule! {
            [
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
            ] => ParserNode::ProtectionQuality { quality } => {
                Ok(ParserNode::ProtectionQuality {
                    quality: ability::keyword_ability::ProtectionQuality::ChosenCharacteristic(
                        characteristic.clone(),
                    ),
                })
            }
        },
        /* "<quality> and from <quality>" is protection from both of them */
        rule! {
            [
                ParserNode::ProtectionQuality { quality: left },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _and_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::From {
                    #[cfg(feature = "spanned_tree")]
                    span: _from_span,
                })),
                ParserNode::ProtectionQuality { quality: right },
            ] => ParserNode::ProtectionQuality { quality } => {
                Ok(ParserNode::ProtectionQuality {
                    quality: all_of_qualities(left, right)?,
                })
            }
        },
        /* "protection from <quality>" */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAbility(intermediate::KeywordAbility {
                    keyword_ability: mtg_data::KeywordAbility::Protection,
                    #[cfg(feature = "spanned_tree")]
                    span: protection_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::From {
                    #[cfg(feature = "spanned_tree")]
                    span: _from_span,
                })),
                ParserNode::ProtectionQuality { quality },
            ] => ParserNode::KeywordAbility { keyword_ability } => {
                Ok(ParserNode::KeywordAbility {
                    keyword_ability: ability::KeywordAbility {
                        keyword: ability::keyword_ability::ExpandedKeywordAbility::Protection(
                            ability::keyword_ability::ProtectionKeywordAbility {
                                quality: quality.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: protection_span.merge(&quality.span()),
                            },
                        ),
                        /* Fixme: as for every other keyword ability, what the keyword expands
                         * to is not built yet. See `super::enchant`. */
                        ability: ability::WrittenAbility::Spell(ability::spell::SpellAbility {
                            effects: boseiju_tree::HeapArrayVec::new(),
                            #[cfg(feature = "spanned_tree")]
                            span: Default::default(),
                        }),
                        #[cfg(feature = "spanned_tree")]
                        span: protection_span.merge(&quality.span()),
                    },
                })
            }
        },
    ]
    .into_iter()
    .chain(card_type_qualities)
}
