//! "<card reference> is in <zone>" as a condition: "if this card is in your graveyard, you may
//! cast it" (the graveyard-recursion cards), "as long as this card is in your graveyard, each
//! human creature you control enters with an additional +1/+1 counter on it" (Dearly Departed),
//! "this creature has haste as long as a warrior card is in your graveyard" (Vengeful Firebrand).
//!
//! The copular sibling of [`super::card_exists`], which reads the existential "there is <card>"
//! and takes its place from the zone *specifier* on the card reference. Here the place is a
//! [`ParserNode::ZoneReference`] of its own, because the subject is a card the text already has
//! in hand -- "this card", "~", "a warrior card" -- and the sentence asks where it is rather
//! than whether anything is there.
//!
//! Neither the subject's count nor its own specifiers are elements of this rule: both are
//! already part of the card reference, so the one rule per copula reads "this card", "a warrior
//! card" and "an artifact card" alike, and every zone `rules/zone.rs` builds is a zone this
//! condition can name.

use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::conditional;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The copulas the sentence is written with: the explicit "is" and the "'s" contraction, the
/// same pair every other "<object> is <predicate>" condition reads.
///
/// The plural "are" is not among them: the corpus writes this sentence about one card every
/// time, and reading a plural subject here would need a card reference whose count says how
/// many of them have to be in the zone, which is what the existential already is.
fn copulas() -> [Token; 2] {
    [
        Token::EnglishVerb(intermediate::TensedEnglishVerb {
            token: intermediate::EnglishVerb::Be {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            tense: boseiju_lexer::Tense::ThirdPersonSingularPresent,
        }),
        Token::AmbiguousToken(intermediate::AmbiguousToken::ApostropheS {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }),
    ]
}

pub fn rules() -> impl Iterator<Item = ParserRule> {
    copulas().into_iter().map(|copula| {
        /* "<card passive> <copula> in <zone>" is a card is in zone condition */
        rule! {
            [
                ParserNode::CardPassive { card },
                /* The copula this rule was generated for; the pattern reads both the same
                 * way, so the id is the only thing that tells them apart. */
                ParserNode::LexerToken(_copula) = ParserNode::LexerToken(copula),
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::In {
                    #[cfg(feature = "spanned_tree")]
                    span: _in_span,
                })),
                ParserNode::ZoneReference { zone },
            ] => ParserNode::Condition { condition } => {
                Ok(ParserNode::Condition {
                    condition: conditional::Condition::CardIsInZone(conditional::ConditionCardIsInZone {
                        card: card.clone(),
                        zone: zone.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: card.span().merge(&zone.span()),
                    }),
                })
            }
        }
    })
}
