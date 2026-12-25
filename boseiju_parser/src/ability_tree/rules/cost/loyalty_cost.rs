use crate::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate::NumberOperation;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "+<number>" is the loyalty symbol of an ability that adds loyalty */
        rule! {
            [
                ParserNode::LexerToken(Token::NumberOperation(NumberOperation::PlusSymbol {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
                ParserNode::Number { number },
            ] => ParserNode::LoyaltyCost { cost } => {
                Ok(ParserNode::LoyaltyCost {
                    cost: boseiju_tree::ability_tree::cost::LoyaltyCost::Add(
                        boseiju_tree::ability_tree::cost::AddLoyalty {
                            amount: number.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: span.merge(&number.span()),
                        },
                    ),
                })
            }
        },
        /* "−<number>" is the loyalty symbol of an ability that removes loyalty */
        rule! {
            [
                ParserNode::LexerToken(Token::NumberOperation(NumberOperation::MinusSymbol {
                    #[cfg(feature = "spanned_tree")]
                    span,
                })),
                ParserNode::Number { number },
            ] => ParserNode::LoyaltyCost { cost } => {
                Ok(ParserNode::LoyaltyCost {
                    cost: boseiju_tree::ability_tree::cost::LoyaltyCost::Remove(
                        boseiju_tree::ability_tree::cost::RemoveLoyalty {
                            amount: number.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: span.merge(&number.span()),
                        },
                    ),
                })
            }
        },
        /* A bare number is a loyalty symbol too: "0:" puts zero loyalty
         * counters on the permanent, so the text writes no sign [CR 606.2]. */
        rule! {
            [
                ParserNode::Number { number },
            ] => ParserNode::LoyaltyCost { cost } => {
                Ok(ParserNode::LoyaltyCost {
                    cost: boseiju_tree::ability_tree::cost::LoyaltyCost::Add(
                        boseiju_tree::ability_tree::cost::AddLoyalty {
                            amount: number.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: number.span(),
                        },
                    ),
                })
            }
        },
    ]
    .into_iter()
}
