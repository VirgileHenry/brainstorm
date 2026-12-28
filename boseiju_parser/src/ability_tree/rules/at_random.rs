//! The "at random" tail.
//!
//! "Discard a card at random", "target player discards two cards at random", "whenever you
//! discard one or more cards at random": the clause is written the same way after every verb,
//! always last, and it says the same thing each time -- the choice the clause calls for is made
//! by chance rather than by a player. So it attaches to the *finished* clause rather than being
//! re-spelled inside each verb's rules, which is what lets two rules cover every subject and
//! every object the verbs already read.
//!
//! The two rules are the two families an active clause can end up in. An imperative is a
//! [`ParserNode::PlayerAction`] -- `rules/player_action.rs` lifts each active deed straight into
//! one, so there is no generic active deed between the verb and the sentence for the tail to sit
//! on. A trigger condition is a [`ParserNode::DeedPassiveForm`], which *is* the generic node, so
//! the passive side needs only the one rule for all of its verbs.

use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = ParserRule> {
    [
        /* "<player action> at random" is that same action, with its choice made by chance */
        rule! {
            [
                ParserNode::PlayerAction { action },
                ParserNode::LexerToken(Token::EnglishPreposition(
                    intermediate::EnglishPreposition::At {
                        #[cfg(feature = "spanned_tree")]
                        span: _at_span,
                    },
                )),
                ParserNode::LexerToken(Token::AdverbialManner(
                    intermediate::AdverbialManner::Random {
                        #[cfg(feature = "spanned_tree")]
                        span: random_span,
                    },
                )),
            ] => ParserNode::PlayerAction { action } => {
                Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::AtRandom(
                        boseiju_tree::ability_tree::at_random::AtRandom {
                            #[cfg(feature = "spanned_tree")]
                            span: action.span().merge(random_span),
                            inner: Box::new(action.clone()),
                        },
                    ),
                })
            }
        },
        /* "<passive deed> at random" is that same deed, with its choice made by chance */
        rule! {
            [
                ParserNode::DeedPassiveForm { deed },
                ParserNode::LexerToken(Token::EnglishPreposition(
                    intermediate::EnglishPreposition::At {
                        #[cfg(feature = "spanned_tree")]
                        span: _at_span,
                    },
                )),
                ParserNode::LexerToken(Token::AdverbialManner(
                    intermediate::AdverbialManner::Random {
                        #[cfg(feature = "spanned_tree")]
                        span: random_span,
                    },
                )),
            ] => ParserNode::DeedPassiveForm { deed } => {
                Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::AtRandom(
                        boseiju_tree::ability_tree::at_random::AtRandom {
                            #[cfg(feature = "spanned_tree")]
                            span: deed.span().merge(random_span),
                            inner: Box::new(deed.clone()),
                        },
                    ),
                })
            }
        },
    ]
    .into_iter()
}
