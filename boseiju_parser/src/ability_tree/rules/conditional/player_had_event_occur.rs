//! "<player> had <event> <timeframe>" as a condition.
//!
//! The causative frame the landfall family is written in: "if you had a land enter the
//! battlefield under your control this turn, draw three cards instead" (Mysteries of the Deep),
//! "if an opponent had an artifact enter the battlefield under their control this turn, you may
//! pay {1}{g} rather than pay this spell's mana cost" (the Kaladesh evoke cycle), "{t}: tap
//! target creature. activate only if you had a creature enter the battlefield under your control
//! this turn." (Zhalfirin Decoy).
//!
//! The event and the timeframe are the two [`super::event_occured`] already reads, and this rule
//! reads them the same way, so every event the grammar builds is an event this frame can take.
//! What the frame adds is its subject, which is why the condition is a node of its own: "their"
//! in "under their control" points back at the player named here and nowhere else, so dropping
//! the subject would leave the anaphor pointing at nothing.
//!
//! One timeframe is generated, the same one [`super::event_occured`] generates: "this turn".
//! "last turn" is not a [`terminal::BackwardDuration`] at all, so the one ability that writes it
//! stays out of reach of both rules.

use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_lexer::terminal;
use boseiju_tree::ability_tree::conditional;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = ParserRule> {
    [terminal::BackwardDuration::ThisTurn {
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    }]
    .into_iter()
    .map(|duration| {
        /* "<active player ref> had <event> <timeframe>" is a player had event occur condition */
        rule! {
            [
                ParserNode::PlayerActive { player },
                ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                    token: intermediate::EnglishVerb::Have {
                        #[cfg(feature = "spanned_tree")]
                        span: _had_span,
                    },
                    tense: boseiju_lexer::Tense::SimplePast,
                })),
                ParserNode::Event { event },
                /* The id depends on the duration this rule was generated for, and the pattern
                 * below only binds it -- hence the explicit id expression. */
                ParserNode::LexerToken(Token::BackwardDuration(duration))
                    = ParserNode::LexerToken(Token::BackwardDuration(duration)),
            ] => ParserNode::Condition { condition } => {
                Ok(ParserNode::Condition {
                    condition: conditional::Condition::PlayerHadEventOccur(
                        conditional::ConditionPlayerHadEventOccur {
                            player: player.clone(),
                            event: event.clone(),
                            timeframe: *duration,
                            #[cfg(feature = "spanned_tree")]
                            span: player.span().merge(&duration.span()),
                        },
                    ),
                })
            }
        }
    })
}
