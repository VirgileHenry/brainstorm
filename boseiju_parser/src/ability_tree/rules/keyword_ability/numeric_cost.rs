use super::ParserNode;
use super::ParserRule;
use super::ParserRuleDeclarationLocation;
use super::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;
use boseiju_tree::ability_tree::ability::KeywordAbility;
use boseiju_tree::ability_tree::ability::keyword_ability::ExpandedKeywordAbility;
use boseiju_tree::ability_tree::ability::keyword_ability::NumericCostKeywordAbility;
use idris::Idris;

/// The keyword abilities parameterised by a number and a cost, written with a
/// long dash between them: "awaken 3—{4}{U}{U}", "impending 4—{1}{U}{U}".
///
/// Same reasoning as `numeric.rs` and `cost.rs`: `mtg_data::KeywordAbility`
/// carries no "takes a number and a cost" metadata, so the set is written down
/// here as vocabulary. No card is named, and each rule applies to every card
/// carrying its keyword.
///
/// Reinforce and suspend are the other two keywords of this shape in the corpus
/// and are deliberately absent: each owns a rule module already, and a second
/// rule over `<that keyword> <number> — <cost>` would give those cards two
/// complete parses.
const NUMERIC_COST_KEYWORD_ABILITIES: &[mtg_data::KeywordAbility] =
    &[mtg_data::KeywordAbility::Awaken, mtg_data::KeywordAbility::Impending];

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "<keyword> <number> — <cost>".
     *
     * One rule per keyword rather than one rule for all of them, for the reason
     * `numeric.rs` spells out: an `intermediate::KeywordAbility`'s id is its
     * `mtg_data::KeywordAbility`'s id, so "awaken" and "impending" are two
     * different terminals. They share the one reduction below, which reads the
     * keyword back out of the token it consumed. */
    NUMERIC_COST_KEYWORD_ABILITIES.iter().map(|keyword_ability| ParserRule {
        expanded: RuleLhs::new(&[
            ParserNode::LexerToken(Token::KeywordAbility(intermediate::KeywordAbility {
                keyword_ability: *keyword_ability,
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            }))
            .id(),
            ParserNode::Number {
                number: Default::default(),
            }
            .id(),
            ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::LongDash {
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
                ParserNode::LexerToken(Token::KeywordAbility(keyword)),
                ParserNode::Number { number },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::LongDash { .. })),
                ParserNode::Cost { cost },
            ] => {
                /* Go through the standalone mapping rather than duplicating the
                 * `mtg_data` -> `terminal` keyword translation here. */
                let base = super::standalone::keyword_to_abilities(*keyword)?;
                let ExpandedKeywordAbility::Standalone(standalone) = base.keyword else {
                    return Err("keyword is not a standalone keyword ability");
                };
                Ok(ParserNode::KeywordAbility {
                    keyword_ability: KeywordAbility {
                        keyword: ExpandedKeywordAbility::NumericCost(NumericCostKeywordAbility {
                            keyword_ability: standalone.keyword_ability,
                            amount: number.clone(),
                            cost: cost.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: standalone.span.merge(&cost.span()),
                        }),
                        ability: base.ability,
                        #[cfg(feature = "spanned_tree")]
                        span: base.span.merge(&cost.span()),
                    },
                })
            }
            _ => Err("Provided tokens do not match rule definition"),
        },
        creation_loc: ParserRuleDeclarationLocation::here(),
    })
}
