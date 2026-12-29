use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "Prototype {2}{G}{G} — 3/3" is the alternative cost and the alternative size, written as
     * one keyword ability with an em dash between the halves [CR 702.160a]. Every one of the
     * printings writes both, which is why there is no cost-only form here. */
    std::iter::once(rule! {
        [
            ParserNode::LexerToken(Token::KeywordAbility(intermediate::KeywordAbility {
                keyword_ability: mtg_data::KeywordAbility::Prototype,
                #[cfg(feature = "spanned_tree")]
                span: prototype_span,
            })),
            ParserNode::Cost { cost },
            ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::LongDash {
                #[cfg(feature = "spanned_tree")]
                span: _long_dash_span,
            })),
            ParserNode::PowerToughness { power_toughness },
        ] => ParserNode::KeywordAbility { keyword_ability } => {
            Ok(ParserNode::KeywordAbility {
                keyword_ability: boseiju_tree::ability_tree::ability::KeywordAbility {
                    keyword: boseiju_tree::ability_tree::ability::keyword_ability::ExpandedKeywordAbility::Prototype(
                        boseiju_tree::ability_tree::ability::keyword_ability::PrototypeKeywordAbility {
                            cost: cost.clone(),
                            power_toughness: power_toughness.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: prototype_span.merge(&power_toughness.span()),
                        },
                    ),
                    /* Fixme */
                    ability: boseiju_tree::ability_tree::ability::WrittenAbility::Spell(
                        boseiju_tree::ability_tree::ability::spell::SpellAbility {
                            effects: boseiju_tree::HeapArrayVec::new(),
                            #[cfg(feature = "spanned_tree")]
                            span: Default::default(),
                        },
                    ),
                    #[cfg(feature = "spanned_tree")]
                    span: prototype_span.merge(&power_toughness.span()),
                },
            })
        }
    })
}
