use super::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* Cost reduction */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::ManaCost {
                    mana_cost: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishComparison(intermediate::EnglishComparison::Less {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                }))
                .id(),
            ]),
            merged: ParserNode::CostModification {
                cost_modification: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::ManaCost { mana_cost },
                    ParserNode::LexerToken(Token::EnglishComparison(intermediate::EnglishComparison::Less { .. })),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To { .. })),
                    ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                        token:
                            intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Cast,
                                #[cfg(feature = "spanned_tree")]
                                    span: end_span,
                            },
                        tense: boseiju_lexer::Tense::BaseForm,
                    })),
                ] => Ok(ParserNode::CostModification {
                    cost_modification:
                        boseiju_tree::ability_tree::ability::statik::cost_modification_effect::CostModification::Less(
                            boseiju_tree::ability_tree::ability::statik::cost_modification_effect::CostModificationCostLess {
                                less: mana_cost.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: mana_cost.span.merge(end_span),
                            },
                        ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* Cost increment */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::ManaCost {
                    mana_cost: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishComparison(intermediate::EnglishComparison::More {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                }))
                .id(),
            ]),
            merged: ParserNode::CostModification {
                cost_modification: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::ManaCost { mana_cost },
                    ParserNode::LexerToken(Token::EnglishComparison(intermediate::EnglishComparison::More { .. })),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To { .. })),
                    ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                        token:
                            intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Cast,
                                #[cfg(feature = "spanned_tree")]
                                    span: end_span,
                            },
                        tense: boseiju_lexer::Tense::BaseForm,
                    })),
                ] => Ok(ParserNode::CostModification {
                    cost_modification:
                        boseiju_tree::ability_tree::ability::statik::cost_modification_effect::CostModification::More(
                            boseiju_tree::ability_tree::ability::statik::cost_modification_effect::CostModificationCostMore {
                                more: mana_cost.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: mana_cost.span.merge(end_span),
                            },
                        ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* Cost set to fixed value */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::ManaCost {
                    mana_cost: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: Default::default(),
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                }))
                .id(),
            ]),
            merged: ParserNode::CostModification {
                cost_modification: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::ManaCost { mana_cost },
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To { .. })),
                    ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                        token:
                            intermediate::KeywordAction {
                                keyword_action: mtg_data::KeywordAction::Cast,
                                #[cfg(feature = "spanned_tree")]
                                    span: end_span,
                            },
                        tense: boseiju_lexer::Tense::BaseForm,
                    })),
                ] => Ok(ParserNode::CostModification {
                    cost_modification:
                        boseiju_tree::ability_tree::ability::statik::cost_modification_effect::CostModification::Set(
                            boseiju_tree::ability_tree::ability::statik::cost_modification_effect::CostModificationCostSet {
                                set: mana_cost.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: mana_cost.span.merge(end_span),
                            },
                        ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "<card reference> cost <cost modification>" */
        super::ParserRule {
            expanded: super::RuleLhs::new(&[
                ParserNode::SpellPassive {
                    spell: Default::default(),
                }
                .id(),
                ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::Cost {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::CostModification {
                    cost_modification: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::CostModificationEffect {
                cost_modification: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::SpellPassive { spell },
                    ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::Cost { .. })),
                    ParserNode::CostModification { cost_modification },
                ] => Ok(ParserNode::CostModificationEffect {
                    cost_modification:
                        boseiju_tree::ability_tree::ability::statik::cost_modification_effect::CostModificationEffect {
                            applies_to: spell.clone(),
                            modification: cost_modification.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: spell.span().merge(&cost_modification.span()),
                        },
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: super::ParserRuleDeclarationLocation::here(),
        },
        /* "as an additional cost to cast <spell>, <cost>" is an additional, non-mana cost
         * modification of that spell [CR 601.2b]. The cost is the same cost node an activated
         * ability carries, so "discard a card", "sacrifice a creature" and "pay 3 life" all fit. */
        rule! {
            [
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::As {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::An {
                    #[cfg(feature = "spanned_tree")]
                    span: an_span,
                })),
                ParserNode::LexerToken(Token::AdverbialAdditive(intermediate::AdverbialAdditive::Additional {
                    #[cfg(feature = "spanned_tree")]
                    span: additional_span,
                })),
                ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::Cost {
                    #[cfg(feature = "spanned_tree")]
                    span: cost_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To {
                    #[cfg(feature = "spanned_tree")]
                    span: to_span,
                })),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: cast_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::SpellPassive { spell },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: comma_span,
                })),
                ParserNode::Cost { cost },
            ] => ParserNode::CostModificationEffect { cost_modification } => {
                Ok(ParserNode::CostModificationEffect {
                    cost_modification:
                        boseiju_tree::ability_tree::ability::statik::cost_modification_effect::CostModificationEffect {
                            applies_to: spell.clone(),
                            modification:
                                boseiju_tree::ability_tree::ability::statik::cost_modification_effect::CostModification::AdditionalCost(
                                    boseiju_tree::ability_tree::ability::statik::cost_modification_effect::CostModificationAdditionalCost {
                                        additional: cost.clone(),
                                        #[cfg(feature = "spanned_tree")]
                                        span: an_span
                                            .merge(additional_span)
                                            .merge(cost_span)
                                            .merge(to_span)
                                            .merge(cast_span)
                                            .merge(comma_span)
                                            .merge(&cost.span()),
                                    },
                                ),
                            #[cfg(feature = "spanned_tree")]
                            span: start_span.merge(&cost.span()),
                        },
                })
            }
        },
        /* "as an additional cost to cast <spell>, you may <cost>" is the same additional cost,
         * offered rather than demanded: "as an additional cost to cast this spell, you may
         * sacrifice any number of creatures." The corpus writes this 91 times against 267 for the
         * mandatory form above, and the only difference in the text is the two words -- so this
         * is that rule with "you may" inserted and a different variant built. */
        rule! {
            [
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::As {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::An {
                    #[cfg(feature = "spanned_tree")]
                    span: an_span,
                })),
                ParserNode::LexerToken(Token::AdverbialAdditive(intermediate::AdverbialAdditive::Additional {
                    #[cfg(feature = "spanned_tree")]
                    span: additional_span,
                })),
                ParserNode::LexerToken(Token::CardProperty(intermediate::CardProperty::Cost {
                    #[cfg(feature = "spanned_tree")]
                    span: cost_span,
                })),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::To {
                    #[cfg(feature = "spanned_tree")]
                    span: to_span,
                })),
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: cast_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::SpellPassive { spell },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: comma_span,
                })),
                ParserNode::LexerToken(Token::PlayerSpecifier(intermediate::PlayerSpecifier::You {
                    #[cfg(feature = "spanned_tree")]
                    span: _you_span,
                })),
                ParserNode::LexerToken(Token::EnglishModalAuxiliary(intermediate::EnglishModalAuxiliary::May {
                    #[cfg(feature = "spanned_tree")]
                    span: may_span,
                })),
                ParserNode::Cost { cost },
            ] => ParserNode::CostModificationEffect { cost_modification } => {
                Ok(ParserNode::CostModificationEffect {
                    cost_modification:
                        boseiju_tree::ability_tree::ability::statik::cost_modification_effect::CostModificationEffect {
                            applies_to: spell.clone(),
                            modification:
                                boseiju_tree::ability_tree::ability::statik::cost_modification_effect::CostModification::OptionalAdditionalCost(
                                    boseiju_tree::ability_tree::ability::statik::cost_modification_effect::CostModificationOptionalAdditionalCost {
                                        additional: cost.clone(),
                                        #[cfg(feature = "spanned_tree")]
                                        span: an_span
                                            .merge(additional_span)
                                            .merge(cost_span)
                                            .merge(to_span)
                                            .merge(cast_span)
                                            .merge(comma_span)
                                            .merge(may_span)
                                            .merge(&cost.span()),
                                    },
                                ),
                            #[cfg(feature = "spanned_tree")]
                            span: start_span.merge(&cost.span()),
                        },
                })
            }
        },
    ]
    .into_iter()
}
