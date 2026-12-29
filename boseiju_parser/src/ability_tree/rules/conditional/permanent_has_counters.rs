//! "<permanent> has <number> <counter> on it/them" as a condition.
//!
//! The predicative form of the "with <number> <counter> on it" specifier
//! `rules/object_specifiers/counter_specifiers.rs` builds: "this creature has flying as long as
//! it has a +1/+1 counter on it" (Lightwalker) says of a permanent exactly what "creature with a
//! +1/+1 counter on it" says of it, so the count goes through [`ParserNode::Number`] here too and
//! the trailing pronoun is consumed without being recorded.
//!
//! Only the present tenses are read. "had" is a [`boseiju_lexer::Tense::SimplePast`] of the same
//! verb and appears in dies-triggers ("when this creature dies, if it had a +1/+1 counter on it,
//! draw a card"), but [`super::past_copula_id`] already makes the call for the sibling state
//! condition: a condition node carries no tense, so a past reading would say the present one.

use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_lexer::terminal;
use boseiju_tree::ability_tree::conditional;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The two present tenses "to have" is written in, agreeing with its subject: "it has a +1/+1
/// counter on it" and "they have a +1/+1 counter on them".
///
/// The tense is part of the token's id, so a rule is generated for each of them rather than
/// matched as an or-pattern.
fn present_tenses() -> [boseiju_lexer::Tense; 2] {
    [
        boseiju_lexer::Tense::ThirdPersonSingularPresent,
        boseiju_lexer::Tense::BaseForm,
    ]
}

/// The two pronouns the tail of the clause is written with, agreeing with the subject the same
/// way `rules/object_specifiers/counter_specifiers.rs` does.
fn tail_pronouns() -> [Token; 2] {
    [
        Token::EnglishPronoun(intermediate::EnglishPronoun::It {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }),
        Token::EnglishPronoun(intermediate::EnglishPronoun::Them {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }),
    ]
}

pub fn rules() -> impl Iterator<Item = ParserRule> {
    terminal::Counter::all().flat_map(|counter| {
        present_tenses().into_iter().flat_map(move |tense| {
            tail_pronouns().map(move |pronoun| {
                /* "<permanent passive> has <number> <counter> on it" is a permanent has
                 * counters condition */
                rule! {
                    [
                        ParserNode::PermanentPassive { permanent },
                        /* The id depends on the tense this rule was generated for, and the
                         * pattern below only binds it -- hence the explicit id expression. */
                        ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                            token: intermediate::EnglishVerb::Have { .. },
                            tense: _tense,
                        })) = ParserNode::LexerToken(Token::EnglishVerb(intermediate::TensedEnglishVerb {
                            token: intermediate::EnglishVerb::Have {
                                #[cfg(feature = "spanned_tree")]
                                span: Default::default(),
                            },
                            tense,
                        })),
                        ParserNode::Number { number },
                        /* Same again for the counter kind and the pronoun. */
                        ParserNode::LexerToken(Token::Counter(counter)) = ParserNode::LexerToken(Token::Counter(counter)),
                        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::On {
                            #[cfg(feature = "spanned_tree")]
                            span: _on_span,
                        })),
                        ParserNode::LexerToken(Token::EnglishPronoun(_pronoun))
                            = ParserNode::LexerToken(pronoun.clone()),
                    ] => ParserNode::Condition { condition } => {
                        Ok(ParserNode::Condition {
                            condition: conditional::Condition::PermanentHasCounters(
                                conditional::ConditionPermanentHasCounters {
                                    permanent: permanent.clone(),
                                    amount: number.clone(),
                                    counter: *counter,
                                    #[cfg(feature = "spanned_tree")]
                                    span: permanent.span().merge(&_pronoun.span()),
                                },
                            ),
                        })
                    }
                }
            })
        })
    })
}
