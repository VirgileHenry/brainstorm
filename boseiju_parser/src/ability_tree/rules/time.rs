mod step_or_phase;

use super::ParserNode;
use super::ParserRule;
use super::ParserRuleDeclarationLocation;
use super::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use idris::Idris;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* until end of turn to forward duration */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::ForwardDuration(
                boseiju_lexer::terminal::ForwardDuration::UntilEndOfTurn {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                },
            ))
            .id()]),
            merged: ParserNode::ForwardDuration {
                duration: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LexerToken(Token::ForwardDuration(duration))] => Ok(ParserNode::ForwardDuration {
                    duration: duration.clone(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* until end of next turn to forward duration */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::ForwardDuration(
                boseiju_lexer::terminal::ForwardDuration::UntilEndOfYourNextTurn {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                },
            ))
            .id()]),
            merged: ParserNode::ForwardDuration {
                duration: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LexerToken(Token::ForwardDuration(duration))] => Ok(ParserNode::ForwardDuration {
                    duration: duration.clone(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "until your next turn" to forward duration.
         *
         * A separate duration from "until the end of your next turn": this one ends at the
         * *beginning* of your next turn. Both are read in the same two positions -- trailing
         * ("it gains haste until your next turn") and sentence-initial ("until your next turn,
         * creatures can't attack you") -- and both get there from this one node. */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::LexerToken(Token::ForwardDuration(
                boseiju_lexer::terminal::ForwardDuration::UntilYourNextTurn {
                    #[cfg(feature = "spanned_tree")]
                    span: Default::default(),
                },
            ))
            .id()]),
            merged: ParserNode::ForwardDuration {
                duration: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::LexerToken(Token::ForwardDuration(duration))] => Ok(ParserNode::ForwardDuration {
                    duration: duration.clone(),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "this turn" read forwards is the duration "until end of turn".
         *
         * The token is the *backward* one -- the same "this turn" of "if an opponent lost life this
         * turn" -- because the lexer is greedy-longest and a second terminal spelled "this turn"
         * would make the word ambiguous rather than the reading. It is the grammar that reads it
         * forwards, and only where a duration is what it expects. As the duration of an effect the
         * two wordings mean the same thing (CR 611.2: the effect lasts for the rest of the turn). */
        rule! {
            [
                ParserNode::LexerToken(Token::BackwardDuration(
                    boseiju_lexer::terminal::BackwardDuration::ThisTurn {
                        #[cfg(feature = "spanned_tree")]
                        span: this_turn_span,
                    },
                )),
            ] => ParserNode::ForwardDuration { duration } => {
                Ok(ParserNode::ForwardDuration {
                    duration: boseiju_lexer::terminal::ForwardDuration::UntilEndOfTurn {
                        #[cfg(feature = "spanned_tree")]
                        span: *this_turn_span,
                    },
                })
            }
        },
    ]
    .into_iter()
    .chain(step_or_phase::rules())
}
