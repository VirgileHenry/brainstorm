//! "pay \<counters\>", the payment side of the counters a player has.
//!
//! "{T}, pay {E}: scry 1." (Aether Theorist), "{T}, pay {E}{E}{E}: draw a card."
//! (Bespoke Battlewagon), "equip—pay {E}{E}." (Inventor's Axe), "unearth—pay eight {E}."
//! (Salvation Colossus), "{W}{U}{U}, {T}, pay X {E}: draw X cards." (Sphinx of the Revelation).
//! Getting those counters already parses -- `rules/deed/get_counters.rs` reads "you get {E}{E}." --
//! and paying them was the half with no rule at all.
//!
//! Two spellings, exactly the two `get_counters` reads and for the same reasons:
//!
//! - a run of juxtaposed symbols, "pay {E}{E}{E}", whose amount is its own length. Written with an
//!   explicit [`RuleLhs`] rather than `rule!` because the arity is what the rule is generated over,
//!   and one rule per length so that a run of n symbols has exactly one derivation.
//! - a number word before a spelled-out counter, "pay six {E}", "pay X {E}", "pay two energy
//!   counters".
//!
//! The payer is not named: [`boseiju_tree::ability_tree::deed::pay_counters::PayCounters`] has no
//! player child for the same reason [`boseiju_tree::ability_tree::deed::pay_life::PayLife`] has
//! none -- in cost position the payer is the ability's controller, and in an instruction the "you
//! may" around it names them.

use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_lexer::terminal;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// The verb every rule here starts with: the bare "pay" of a cost and of an instruction alike.
///
/// The inflected "pays" is deliberately absent. A cost is never written with a subject, and the
/// one place Oracle text writes "that player pays {E}" is a condition on someone else's payment,
/// which is a sentence rather than a cost.
fn pay_verb() -> Token {
    Token::PlayerAction(intermediate::TensedPlayerAction {
        token: intermediate::PlayerAction::Pay {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        tense: boseiju_lexer::Tense::BaseForm,
    })
}

/// "pay \<number\> \<counter\>", as in "pay six {E}", "pay X {E}" or "pay two energy counters".
///
/// One rule per counter kind, because the id a rule is keyed on is the id of the *value* in the
/// token and not of the token family -- the shape `get_counters::counted_rules` is generated in.
fn counted_rules() -> impl Iterator<Item = ParserRule> {
    terminal::Counter::all().map(|counter| {
        rule! {
            [
                ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                    token: intermediate::PlayerAction::Pay {
                        #[cfg(feature = "spanned_tree")]
                        span: pay_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::Number { number },
                /* The counter's kind decides the id and the pattern below only binds it, hence
                 * the explicit id expression. */
                ParserNode::LexerToken(Token::Counter(counter))
                    = ParserNode::LexerToken(Token::Counter(counter)),
            ] => ParserNode::PayCounters { deed } => {
                Ok(ParserNode::PayCounters {
                    deed: boseiju_tree::ability_tree::deed::pay_counters::PayCounters {
                        amount: number.clone(),
                        counter: boseiju_tree::ability_tree::deed::put_counters::CounterKind::NewCounter(
                            *counter,
                        ),
                        #[cfg(feature = "spanned_tree")]
                        span: pay_span.merge(&counter.span),
                    },
                })
            }
        }
    })
}

/// The longest run of juxtaposed counter symbols the corpus pays: "unearth—pay {E}{E}{E}{E}".
const MAX_COUNTER_RUN: usize = 4;

/// "pay \<counter\>\<counter\>...", as in "pay {E}" or "equip—pay {E}{E}."
///
/// A run of juxtaposed counter symbols carries its amount in its own length, with no number word
/// anywhere. That spelling belongs to the energy counter alone and for a lexical reason, not a
/// card-specific one -- it is the only counter the lexer accepts as a mana-style symbol (`"{e}"`
/// in `terminal/counter.rs`), and only a symbol can be written twice in a row without a word
/// between. Every other counter is spelled "\<number\> \<kind\> counter(s)" and is covered by
/// `counted_rules` above.
fn run_rules() -> impl Iterator<Item = ParserRule> {
    let symbol_counters = terminal::Counter::all()
        .filter(|counter| matches!(counter.kind, terminal::CounterKind::Energy))
        .collect::<Vec<_>>();

    symbol_counters.into_iter().flat_map(|counter| {
        (1..=MAX_COUNTER_RUN)
            .map(move |run_length| {
                let lhs = std::iter::once(ParserNode::LexerToken(pay_verb()).id())
                    .chain(std::iter::repeat_n(
                        ParserNode::LexerToken(Token::Counter(counter)).id(),
                        run_length,
                    ))
                    .collect::<Vec<_>>();

                /* "pay <counter run>" is a counter payment. */
                ParserRule {
                    expanded: RuleLhs::new(&lhs),
                    merged: ParserNode::PayCounters {
                        deed: Default::default(),
                    }
                    .id(),
                    reduction: |nodes: &[ParserNode]| match nodes {
                        [
                            ParserNode::LexerToken(Token::PlayerAction(intermediate::TensedPlayerAction {
                                token:
                                    intermediate::PlayerAction::Pay {
                                        #[cfg(feature = "spanned_tree")]
                                            span: pay_span,
                                    },
                                tense: boseiju_lexer::Tense::BaseForm,
                            })),
                            counters @ ..,
                        ] => {
                            let run = counter_run(counters)?;
                            Ok(ParserNode::PayCounters {
                                deed: boseiju_tree::ability_tree::deed::pay_counters::PayCounters {
                                    amount: run.amount,
                                    counter: run.counter,
                                    #[cfg(feature = "spanned_tree")]
                                    span: pay_span.merge(&run.span),
                                },
                            })
                        }
                        _ => Err("Provided tokens do not match rule definition"),
                    },
                    creation_loc: ParserRuleDeclarationLocation::here(),
                }
            })
            .collect::<Vec<_>>()
    })
}

/// What a run of juxtaposed counter symbols amounts to: its length is the amount, and every symbol
/// in it is the same kind because the rule is keyed on that kind at every position.
struct CounterRun {
    amount: boseiju_tree::ability_tree::number::Number,
    counter: boseiju_tree::ability_tree::deed::put_counters::CounterKind,
    #[cfg(feature = "spanned_tree")]
    span: boseiju_span::Span,
}

fn counter_run(nodes: &[ParserNode]) -> Result<CounterRun, &'static str> {
    let [ParserNode::LexerToken(Token::Counter(first)), ..] = nodes else {
        return Err("Provided tokens do not match rule definition");
    };
    #[cfg(feature = "spanned_tree")]
    let mut span = first.span();
    for node in nodes {
        let ParserNode::LexerToken(Token::Counter(counter)) = node else {
            return Err("Provided tokens do not match rule definition");
        };
        #[cfg(feature = "spanned_tree")]
        {
            span = span.merge(&counter.span());
        }
        #[cfg(not(feature = "spanned_tree"))]
        let _ = counter;
    }

    Ok(CounterRun {
        amount: boseiju_tree::ability_tree::number::Number::Flat(boseiju_tree::ability_tree::number::FlatNumber {
            number: nodes.len() as u32,
            #[cfg(feature = "spanned_tree")]
            span,
        }),
        counter: boseiju_tree::ability_tree::deed::put_counters::CounterKind::NewCounter(*first),
        #[cfg(feature = "spanned_tree")]
        span,
    })
}

pub fn rules() -> impl Iterator<Item = ParserRule> {
    counted_rules().chain(run_rules())
}
