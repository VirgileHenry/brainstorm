use crate::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate::ControlFlow;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "—<cost>" is that cost.
         *
         * Oracle text writes an em-dash between a keyword ability and its cost whenever that
         * cost is not purely mana: "equip {2}" but "equip—pay 3 life.", "cumulative upkeep {1}"
         * but "cumulative upkeep—sacrifice a creature.", and the same for buyback, echo,
         * entwine, escalate, evoke, flashback, kicker, madness, morph, replicate and the rest
         * [CR 702.6b and the keyword's own rule]. The dash is punctuation: it separates the
         * keyword from the cost and says nothing neither of them already says.
         *
         * Reading it as the head of the cost phrase it introduces is what makes every
         * "<keyword> <cost>" rule under `rules/keyword_ability/` -- twenty-four modules plus
         * the thirty keywords `keyword_ability/cost.rs` generates over -- accept the dashed
         * spelling, and keeps the keyword node each of them builds the one it built before.
         * The alternative is a second, dashed rule per keyword, which is what `ward.rs`,
         * `reinforce.rs` and `suspend.rs` each already write out by hand and is why those
         * three were the only keywords whose dashed spelling parsed. Those three rules are
         * left where they are: they now have a second derivation of the same node, which the
         * Earley table is free to pick either way because both build the same tree. */
        rule! {
            [
                ParserNode::LexerToken(Token::ControlFlow(ControlFlow::LongDash {
                    #[cfg(feature = "spanned_tree")]
                    span: dash_span,
                })),
                ParserNode::Cost { cost },
            ] => ParserNode::Cost { cost } => {
                Ok(ParserNode::Cost {
                    cost: boseiju_tree::ability_tree::cost::Cost {
                        costs: cost.costs.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: dash_span.merge(&cost.span()),
                    },
                })
            }
        },
    ]
    .into_iter()
}
