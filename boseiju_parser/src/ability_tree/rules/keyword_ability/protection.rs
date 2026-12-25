use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::ability;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// "protection from <color>".
///
/// The word "protection" alone already reduces, as a
/// [`boseiju_lexer::terminal::StandaloneKeywordAbility`], and that reading is
/// what every "protection from ..." printing died on: the parse closed the
/// keyword and then had no rule for the preposition. This rule consumes the
/// argument the ability always has (CR 702.16).
///
/// Only the colour quality is built here. `ParserNode::ColorSpecifier` already
/// covers all five colours plus colorless, which is about half of the group,
/// and every other quality CR 702.16b allows — a card type, a subtype, a card
/// name, "everything" — reduces to a different node and so needs its own rule
/// and its own [`ability::keyword_ability::ProtectionQuality`] variant.
pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "protection from <color>" */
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
                ParserNode::ColorSpecifier { specifier },
            ] => ParserNode::KeywordAbility { keyword_ability } => {
                Ok(ParserNode::KeywordAbility {
                    keyword_ability: ability::KeywordAbility {
                        keyword: ability::keyword_ability::ExpandedKeywordAbility::Protection(
                            ability::keyword_ability::ProtectionKeywordAbility {
                                quality: ability::keyword_ability::ProtectionQuality::Color(specifier.clone()),
                                #[cfg(feature = "spanned_tree")]
                                span: protection_span.merge(&specifier.span()),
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
                        span: protection_span.merge(&specifier.span()),
                    },
                })
            }
        },
    ]
    .into_iter()
}
