use super::ParserNode;
use super::ParserRule;
use super::ParserRuleDeclarationLocation;
use super::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::ability;
use idris::Idris;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [equip_cost_rule(), equip_quality_cost_rule()].into_iter()
}

/// "equip <quality> <mana cost>" is the equip keyword ability restricted to the
/// creatures that have <quality>: "equip elf {2}", "equip legendary creature
/// {3}", "equip creature token {1}".
///
/// CR 702.6e writes the quality as a bare noun with no quantifier of its own,
/// which is the same shape `rules/keyword_ability/enchant.rs` reads for the
/// subject of an aura, so it is the same `SpecifiedPermanent`: it covers a
/// subtype ("elf"), a supertype and type together ("legendary creature") and a
/// token ("creature token") without a rule per wording.
fn equip_quality_cost_rule() -> ParserRule {
    rule! {
        [
            ParserNode::LexerToken(Token::KeywordAbility(intermediate::KeywordAbility {
                keyword_ability: mtg_data::KeywordAbility::Equip,
                #[cfg(feature = "spanned_tree")]
                span: equip_span,
            })),
            ParserNode::SpecifiedPermanent { permanent },
            ParserNode::Cost { cost },
        ] => ParserNode::KeywordAbility { keyword_ability } => {
            Ok(ParserNode::KeywordAbility {
                keyword_ability: ability::KeywordAbility {
                    keyword: ability::keyword_ability::ExpandedKeywordAbility::Equip(
                        ability::keyword_ability::EquipKeywordAbility {
                            cost: cost.clone(),
                            quality: Some(permanent.clone()),
                            #[cfg(feature = "spanned_tree")]
                            span: equip_span.merge(&cost.span),
                        },
                    ),
                    /* Fixme: the same placeholder the cost-only rule below leaves. */
                    ability: ability::WrittenAbility::Spell(ability::spell::SpellAbility {
                        effects: boseiju_tree::HeapArrayVec::new(),
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    }),
                    #[cfg(feature = "spanned_tree")]
                    span: equip_span.merge(&cost.span),
                },
            })
        }
    }
}

fn equip_cost_rule() -> ParserRule {
    /* Equip <mana cost> */
    ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::LexerToken(Token::KeywordAbility(intermediate::KeywordAbility {
                keyword_ability: mtg_data::KeywordAbility::Equip,
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id(),
            ParserNode::Cost {
                cost: Default::default(),
            }
            .id(),
        ]),
        merged: ParserNode::KeywordAbility {
            keyword_ability: Default::default(),
        }
        .id(),
        reduction: |nodes: &[ParserNode]| match &nodes {
            &[
                ParserNode::LexerToken(Token::KeywordAbility(intermediate::KeywordAbility {
                    keyword_ability: mtg_data::KeywordAbility::Equip,
                    #[cfg(feature = "spanned_tree")]
                        span: equip_span,
                })),
                ParserNode::Cost { cost },
            ] => Ok(ParserNode::KeywordAbility {
                keyword_ability: boseiju_tree::ability_tree::ability::KeywordAbility {
                    keyword: boseiju_tree::ability_tree::ability::keyword_ability::ExpandedKeywordAbility::Equip(
                        boseiju_tree::ability_tree::ability::keyword_ability::EquipKeywordAbility {
                            cost: cost.clone(),
                            quality: None,
                            #[cfg(feature = "spanned_tree")]
                            span: equip_span.merge(&cost.span),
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
                    span: equip_span.merge(&cost.span),
                },
            }),
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    }
}
