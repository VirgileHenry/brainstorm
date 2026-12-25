use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::number;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "the number of <permanent active>" counts the permanents matching that reference.
         *
         * The lexer fuses "the number" into a single `Number::ThatNumber` token (it is matched
         * before the bare article, as `lex` prefers the longest word run), so the words of the
         * phrase are `ThatNumber` then the preposition "of".
         *
         * The counted reference is the *active* one, as the bare plural the counting phrase
         * takes ("the number of creatures you control") is the implicit-"all" active
         * quantifier, exactly as "for each <permanent active>" already reads it.
         *
         * The words are part of the rule on purpose: a bare permanent reference is *not* a
         * number, and letting it reduce to one would make every permanent in the corpus also
         * parse as a count. */
        ParserRule {
            expanded: RuleLhs::new(&[
                ParserNode::LexerToken(Token::Number(intermediate::Number::ThatNumber {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                }))
                .id(),
                ParserNode::PermanentActive {
                    permanent: Default::default(),
                }
                .id(),
            ]),
            merged: ParserNode::GameStateNumber {
                number: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[
                    ParserNode::LexerToken(Token::Number(intermediate::Number::ThatNumber {
                        #[cfg(feature = "spanned_tree")]
                            span: start_span,
                    })),
                    ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::Of { .. })),
                    ParserNode::PermanentActive { permanent },
                ] => Ok(ParserNode::GameStateNumber {
                    number: number::GameStateNumber::NumberOfActivePermanents(
                        number::game_state_number::NumberOfActivePermanents {
                            permanent: permanent.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: permanent.span().merge(start_span),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* A count read off the game state is a number like any other. */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::GameStateNumber {
                number: Default::default(),
            }
            .id()]),
            merged: ParserNode::Number {
                number: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::GameStateNumber { number }] => Ok(ParserNode::Number {
                    number: number::Number::GameState(number::GameStateCountNumber {
                        count: Box::new(number.clone()),
                        #[cfg(feature = "spanned_tree")]
                        span: number.span(),
                    }),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
}
