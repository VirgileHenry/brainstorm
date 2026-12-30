//! "tap or untap \<permanent\>", two instructions sharing one object.
//!
//! "{U}, {T}: you may tap or untap target creature." (Puppeteer), "you may tap or untap target
//! permanent." (Psychic Puppetry), "{T}: you may tap or untap another target permanent."
//! (Fatestitcher), "you may tap or untap target artifact, creature, or land." (Twiddle) --
//! an enumeration of instructions with the object they share written once, after the lot.
//!
//! The instruction side of `deed/shared_subject.rs`, which reads the same choice when what the
//! alternatives share is their *subject* ("whenever ~ blocks or becomes blocked"). Here it is the
//! object, so the shape is the mirror image: both verbs are bare, and the only noun phrase in the
//! sentence belongs to both of them.
//!
//! **Only "tap or untap" is written.** Oracle text coordinates two object-taking imperatives this
//! way for exactly one pair of verbs -- 44 occurrences in the corpus, every one of them "tap or
//! untap", against none for any other pair -- so the rule names the two verbs rather than
//! generalising over every pair of deed-building verbs. A rule over all pairs would have to read
//! the object twice, once per alternative's own rule, which is not a thing the Earley table can be
//! asked for: the object is a single span and each alternative needs its own copy of the deed
//! built from it.
//!
//! It reduces straight to a [`boseiju_tree::ability_tree::player_action::PlayerAction`] rather than
//! to a deed, because that is the one route an active deed has to a statement -- `DeedActiveForm`
//! is consumed by nothing but the shared-subject rules, the same reason `deed/become_level.rs`
//! has no `active_deeds.rs` entry.

use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::object;
use boseiju_tree::ability_tree::player_action::PlayerAction;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    std::iter::once(rule! {
        [
            ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                tense: boseiju_lexer::Tense::BaseForm,
                token: intermediate::KeywordAction {
                    keyword_action: mtg_data::KeywordAction::Tap,
                    #[cfg(feature = "spanned_tree")]
                    span: tap_span,
                },
            })),
            /* The conjunction's own span is inside the span the alternatives already merge. */
            ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::Or {
                #[cfg(feature = "spanned_tree")]
                span: _or_span,
            })),
            ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                tense: boseiju_lexer::Tense::BaseForm,
                token: intermediate::KeywordAction {
                    keyword_action: mtg_data::KeywordAction::Untap,
                    #[cfg(feature = "spanned_tree")]
                    span: untap_span,
                },
            })),
            ParserNode::PermanentActive { permanent },
        ] => ParserNode::PlayerAction { action } => {
            let mut references = boseiju_tree::HeapArrayVec::new();
            references
                .try_push(PlayerAction::Tap(boseiju_tree::ability_tree::deed::tap::Tap {
                    object: permanent.clone(),
                    #[cfg(feature = "spanned_tree")]
                    span: tap_span.merge(&permanent.span()),
                }))
                .map_err(|_| "Too many alternatives for a single one among player action")?;
            references
                .try_push(PlayerAction::Untap(boseiju_tree::ability_tree::deed::untap::Untap {
                    object: permanent.clone(),
                    #[cfg(feature = "spanned_tree")]
                    span: untap_span.merge(&permanent.span()),
                }))
                .map_err(|_| "Too many alternatives for a single one among player action")?;

            Ok(ParserNode::PlayerAction {
                action: PlayerAction::OneAmong(object::OneAmong {
                    references,
                    #[cfg(feature = "spanned_tree")]
                    span: tap_span.merge(&permanent.span()),
                }),
            })
        }
    })
}
