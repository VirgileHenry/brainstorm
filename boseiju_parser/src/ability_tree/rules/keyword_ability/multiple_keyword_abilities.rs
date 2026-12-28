use crate::ability_tree::ParserNode;
use crate::ability_tree::node::MultipleKeywordAbilities;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate::ControlFlow;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* Multiple keyword abilities can be found separated by commas.
     *
     * Two rules, a base case and a left-recursive step, rather than one rule per
     * length. The unrolled form this replaces stopped at four, so "reach,
     * vigilance, menace, trample, haste" (Ragnarok, Divine Deliverance),
     * "flying, first strike, trample, lifelink, haste" (Cosmic Spider-Man) and
     * every other five-or-more list died on the fourth comma. Recursion has no
     * ceiling to raise the next time a card prints six. */
    [
        /* "<keyword ability>" is a one-element list: the base case the step below grows. */
        rule! {
            [ParserNode::KeywordAbility { keyword_ability }] => ParserNode::MultipleKeywordAbilities { abilities } => {
                Ok(ParserNode::MultipleKeywordAbilities {
                    abilities: MultipleKeywordAbilities {
                        abilities: {
                            let mut abilities = boseiju_tree::HeapArrayVec::new();
                            abilities.push(keyword_ability.clone());
                            abilities
                        },
                        #[cfg(feature = "spanned_tree")]
                        span: keyword_ability.span(),
                    },
                })
            }
        },
        /* "<keyword abilities>, <keyword ability>" appends one more to the list.
         *
         * Left-recursive so the list is built in reading order and the spans
         * stay contiguous: the accumulated span is merged with the new ability's
         * on every step. */
        rule! {
            [
                ParserNode::MultipleKeywordAbilities { abilities },
                ParserNode::LexerToken(Token::ControlFlow(ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::KeywordAbility { keyword_ability },
            ] => ParserNode::MultipleKeywordAbilities { abilities } => {
                Ok(ParserNode::MultipleKeywordAbilities {
                    abilities: MultipleKeywordAbilities {
                        abilities: {
                            let mut grown = abilities.abilities.clone();
                            grown.push(keyword_ability.clone());
                            grown
                        },
                        #[cfg(feature = "spanned_tree")]
                        span: abilities.span.merge(&keyword_ability.span()),
                    },
                })
            }
        },
    ]
    .into_iter()
}
