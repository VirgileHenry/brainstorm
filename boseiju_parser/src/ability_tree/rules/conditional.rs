mod card_exists;
mod card_is_in_zone;
mod card_is_of_kind;
mod creature_has_state;
mod creature_match_specifier;
mod event_happens;
mod event_occured;
mod permanent_had_counters;
mod permanent_has_counters;
mod permanent_has_state;
mod player_control_permanent;
mod player_had_event_occur;
mod player_has_cards;
mod player_has_designation;
mod player_has_life;
mod player_has_players;
mod stack_object_has_state;

use crate::ParserNode;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use idris::Idris;

/// The copulas a "<object> is <state>" condition can be written with: the explicit
/// "is", and the "'s" contraction the oracle text uses in "as long as it's tapped".
///
/// Both reduce to the same condition, so the state rules below are declared once per
/// copula and share a single reduction.
fn copula_ids() -> [usize; 2] {
    [
        ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
            token: intermediate::EnglishVerb::Be {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
        }))
        .id(),
        ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }))
        .id(),
    ]
}

/// The two present tenses "to have" is written in, agreeing with its subject: "you have no cards
/// in hand" but "an opponent has 10 or less life".
///
/// The tense is part of the token's id, so the "<player> has <count>" rules are generated once
/// per tense rather than matching an or-pattern.
fn present_have_tenses() -> [boseiju_lexer::Tense; 2] {
    [
        boseiju_lexer::Tense::BaseForm,
        boseiju_lexer::Tense::ThirdPersonSingularPresent,
    ]
}

/// The past-tense copula "was", as in "if this spell was kicked".
///
/// Kept apart from [`copula_ids`] on purpose: for a permanent state such as "tapped",
/// "is tapped" and "was tapped" describe two different moments and a condition node
/// carries no tense to tell them apart, so only the conditions whose states name an
/// already-completed action may read the two copulas as one.
fn past_copula_id() -> usize {
    ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
        token: intermediate::EnglishVerb::Be {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        tense: boseiju_lexer::Tense::SimplePast,
    }))
    .id()
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        card_exists::rules().collect::<Vec<_>>(),
        card_is_in_zone::rules().collect::<Vec<_>>(),
        card_is_of_kind::rules().collect::<Vec<_>>(),
        creature_has_state::rules().collect::<Vec<_>>(),
        creature_match_specifier::rules().collect::<Vec<_>>(),
        event_happens::rules().collect::<Vec<_>>(),
        event_occured::rules().collect::<Vec<_>>(),
        permanent_had_counters::rules().collect::<Vec<_>>(),
        permanent_has_counters::rules().collect::<Vec<_>>(),
        permanent_has_state::rules().collect::<Vec<_>>(),
        player_control_permanent::rules().collect::<Vec<_>>(),
        player_had_event_occur::rules().collect::<Vec<_>>(),
        player_has_cards::rules().collect::<Vec<_>>(),
        player_has_designation::rules().collect::<Vec<_>>(),
        player_has_life::rules().collect::<Vec<_>>(),
        player_has_players::rules().collect::<Vec<_>>(),
        stack_object_has_state::rules().collect::<Vec<_>>(),
    ]
    .into_iter()
    .flatten()
}
