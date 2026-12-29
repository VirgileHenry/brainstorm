//! "with <number> <counter> counters on it/them".
//!
//! The counters sitting on an object are not one of its characteristics, so this is a specifier
//! of its own rather than a variant of the `*CharacteristicSpecifier` enums the sibling modules
//! build (D-109). The count goes through [`ParserNode::Number`], which is what makes the article
//! in "with a +1/+1 counter on it" and the literal in "with two time counters on it" the same
//! rule -- the same way `rules/deed/put_counters.rs` reads the amount of counters it puts.
//!
//! The trailing pronoun is grammatical glue: a specifier already applies to the noun it is
//! written on, so "on it" and "on them" carry nothing beyond number agreement and are consumed
//! without being recorded.

use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_lexer::terminal;
use boseiju_tree::ability_tree::object::specified_object;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The two pronouns the tail of the specifier is written with.
///
/// Oracle text agrees the pronoun with the noun the specifier is written on -- "creature with a
/// +1/+1 counter on it", "creatures you control with counters on them" -- and both name the same
/// objects, so the rules below are generated for each of them.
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
    let with_counters = terminal::Counter::all()
        .flat_map(|counter| {
            tail_pronouns().map(move |pronoun| {
                /* "with <number> <counter> on it" is a counter specifier */
                rule! {
                    [
                        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::With {
                            #[cfg(feature = "spanned_tree")]
                            span: start_span,
                        })),
                        ParserNode::Number { number },
                        /* The id depends on which counter this rule was generated for, and the
                         * pattern below only binds it -- hence the explicit id expression. */
                        ParserNode::LexerToken(Token::Counter(counter)) = ParserNode::LexerToken(Token::Counter(counter)),
                        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::On {
                            #[cfg(feature = "spanned_tree")]
                            span: _on_span,
                        })),
                        /* Same again for the pronoun: "it" and "them" are the same token family. */
                        ParserNode::LexerToken(Token::EnglishPronoun(_pronoun))
                            = ParserNode::LexerToken(pronoun.clone()),
                    ] => ParserNode::CounterSpecifier { specifier } => {
                        Ok(ParserNode::CounterSpecifier {
                            specifier: specified_object::CounterSpecifier {
                                amount: number.clone(),
                                counter: counter.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: start_span.merge(&_pronoun.span()),
                            },
                        })
                    }
                }
            })
        })
        .collect::<Vec<_>>();

    let lifted_to_families = vec![
        /* "<counter specifier>" is a creature specifier */
        rule! {
            [ParserNode::CounterSpecifier { specifier }] => ParserNode::CreatureSpecifier { specifier } => {
                Ok(ParserNode::CreatureSpecifier {
                    specifier: specified_object::CreatureSpecifier::Counter(specifier.clone()),
                })
            }
        },
        /* "<counter specifier>" is a permanent specifier */
        rule! {
            [ParserNode::CounterSpecifier { specifier }] => ParserNode::PermanentSpecifier { specifier } => {
                Ok(ParserNode::PermanentSpecifier {
                    specifier: specified_object::PermanentSpecifier::Counter(specifier.clone()),
                })
            }
        },
        /* "<counter specifier>" is a card specifier */
        rule! {
            [ParserNode::CounterSpecifier { specifier }] => ParserNode::CardSpecifier { specifier } => {
                Ok(ParserNode::CardSpecifier {
                    specifier: specified_object::CardSpecifier::Counter(specifier.clone()),
                })
            }
        },
    ];

    with_counters.into_iter().chain(lifted_to_families)
}
