use crate::ability_tree::rules::ParserNode;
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

/// The two tenses "get" is written in: "you **get** a poison counter" against "each opponent
/// **gets** a poison counter". They are the same token in two tenses and the id a rule is keyed on
/// includes the tense, so every rule here is generated once per tense.
fn get_verbs() -> impl Iterator<Item = intermediate::TensedActionKeyword> {
    [
        boseiju_lexer::Tense::BaseForm,
        boseiju_lexer::Tense::ThirdPersonSingularPresent,
    ]
    .into_iter()
    .map(|tense| intermediate::TensedActionKeyword {
        token: intermediate::ActionKeyword::Get {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        },
        tense,
    })
}

/// "<player> get(s) <number> <counter>", as in "you get a poison counter.", "each opponent gets a
/// poison counter.", "that player gets two poison counters." or "you get two rad counters."
///
/// One rule per counter kind and per tense, times the active/passive split, because the id a rule
/// is keyed on is the id of the *value* in the token, not of the token family -- the same shape
/// `put_counters` is generated in.
fn counted_rules() -> impl Iterator<Item = ParserRule> {
    terminal::Counter::all().flat_map(|counter| {
        get_verbs()
            .flat_map(move |get| {
                [
                    /* "<active player> get(s) <number> <counter>" is an active get counters deed. */
                    rule! {
                        [
                            ParserNode::PlayerActive { player },
                            /* Both the verb's tense and the counter's kind decide the id and the
                             * patterns below only bind them -- hence the explicit id
                             * expressions. */
                            ParserNode::LexerToken(Token::ActionKeyword(_))
                                = ParserNode::LexerToken(Token::ActionKeyword(get)),
                            ParserNode::Number { number },
                            ParserNode::LexerToken(Token::Counter(counter))
                                = ParserNode::LexerToken(Token::Counter(counter)),
                        ] => ParserNode::DeedGetCountersActive { deed } => {
                            Ok(ParserNode::DeedGetCountersActive {
                                deed: boseiju_tree::ability_tree::deed::get_counters::GetCounters {
                                    player: player.clone(),
                                    amount: number.clone(),
                                    counter: boseiju_tree::ability_tree::deed::put_counters::CounterKind::NewCounter(
                                        counter.clone(),
                                    ),
                                    #[cfg(feature = "spanned_tree")]
                                    span: player.span().merge(&counter.span),
                                },
                            })
                        }
                    },
                    /* "<passive player> get(s) <number> <counter>" is a passive get counters deed. */
                    rule! {
                        [
                            ParserNode::PlayerPassive { player },
                            ParserNode::LexerToken(Token::ActionKeyword(_))
                                = ParserNode::LexerToken(Token::ActionKeyword(get)),
                            ParserNode::Number { number },
                            ParserNode::LexerToken(Token::Counter(counter))
                                = ParserNode::LexerToken(Token::Counter(counter)),
                        ] => ParserNode::DeedGetCountersPassive { deed } => {
                            Ok(ParserNode::DeedGetCountersPassive {
                                deed: boseiju_tree::ability_tree::deed::get_counters::GetCounters {
                                    player: player.clone(),
                                    amount: number.clone(),
                                    counter: boseiju_tree::ability_tree::deed::put_counters::CounterKind::NewCounter(
                                        counter.clone(),
                                    ),
                                    #[cfg(feature = "spanned_tree")]
                                    span: player.span().merge(&counter.span),
                                },
                            })
                        }
                    },
                ]
            })
            .collect::<Vec<_>>()
    })
}

/// The longest run of juxtaposed counter symbols the corpus writes: "you get {E}{E}{E}{E}".
const MAX_COUNTER_RUN: usize = 4;

/// "<player> get(s) <counter><counter>...", as in "you get {E}{E}." or "whenever you get {E}".
///
/// A run of juxtaposed counter symbols carries its amount in its own length, with no number word
/// anywhere: "you get {E}{E}." is two energy counters. That spelling belongs to the energy counter
/// alone and for a lexical reason, not a card-specific one -- it is the only counter the lexer
/// accepts as a mana-style symbol (`"{e}"` in `terminal/counter.rs`), and only a symbol can be
/// written twice in a row without a word between. Every other counter is spelled "<number> <kind>
/// counter(s)" and is covered by `counted_rules` above.
///
/// Written with an explicit `RuleLhs` rather than `rule!`, because the arity is what the rule is
/// generated over: `rule!` takes one fixed shape and these are four. One rule per length rather
/// than a left-recursive run node, so that a run of n symbols has exactly one derivation.
fn run_rules() -> impl Iterator<Item = ParserRule> {
    let symbol_counters = terminal::Counter::all()
        .filter(|counter| matches!(counter.kind, terminal::CounterKind::Energy))
        .collect::<Vec<_>>();

    symbol_counters.into_iter().flat_map(|counter| {
        get_verbs()
            .flat_map(move |get| {
                (1..=MAX_COUNTER_RUN).flat_map(move |run_length| {
                    let counter_ids = std::iter::repeat_n(ParserNode::LexerToken(Token::Counter(counter)).id(), run_length);
                    let verb_id = ParserNode::LexerToken(Token::ActionKeyword(get)).id();

                    let active_lhs = std::iter::once(
                        ParserNode::PlayerActive {
                            player: Default::default(),
                        }
                        .id(),
                    )
                    .chain(std::iter::once(verb_id))
                    .chain(counter_ids.clone())
                    .collect::<Vec<_>>();
                    let passive_lhs = std::iter::once(
                        ParserNode::PlayerPassive {
                            player: Default::default(),
                        }
                        .id(),
                    )
                    .chain(std::iter::once(verb_id))
                    .chain(counter_ids)
                    .collect::<Vec<_>>();

                    [
                        /* "<active player> get(s) <counter run>" is an active get counters deed. */
                        ParserRule {
                            expanded: RuleLhs::new(&active_lhs),
                            merged: ParserNode::DeedGetCountersActive {
                                deed: Default::default(),
                            }
                            .id(),
                            reduction: |nodes: &[ParserNode]| match nodes {
                                [
                                    ParserNode::PlayerActive { player },
                                    ParserNode::LexerToken(Token::ActionKeyword(_)),
                                    counters @ ..,
                                ] => {
                                    let run = counter_run(counters)?;
                                    Ok(ParserNode::DeedGetCountersActive {
                                        deed: boseiju_tree::ability_tree::deed::get_counters::GetCounters {
                                            player: player.clone(),
                                            amount: run.amount,
                                            counter: run.counter,
                                            #[cfg(feature = "spanned_tree")]
                                            span: player.span().merge(&run.span),
                                        },
                                    })
                                }
                                _ => Err("Provided tokens do not match rule definition"),
                            },
                            creation_loc: ParserRuleDeclarationLocation::here(),
                        },
                        /* "<passive player> get(s) <counter run>" is a passive get counters deed. */
                        ParserRule {
                            expanded: RuleLhs::new(&passive_lhs),
                            merged: ParserNode::DeedGetCountersPassive {
                                deed: Default::default(),
                            }
                            .id(),
                            reduction: |nodes: &[ParserNode]| match nodes {
                                [
                                    ParserNode::PlayerPassive { player },
                                    ParserNode::LexerToken(Token::ActionKeyword(_)),
                                    counters @ ..,
                                ] => {
                                    let run = counter_run(counters)?;
                                    Ok(ParserNode::DeedGetCountersPassive {
                                        deed: boseiju_tree::ability_tree::deed::get_counters::GetCounters {
                                            player: player.clone(),
                                            amount: run.amount,
                                            counter: run.counter,
                                            #[cfg(feature = "spanned_tree")]
                                            span: player.span().merge(&run.span),
                                        },
                                    })
                                }
                                _ => Err("Provided tokens do not match rule definition"),
                            },
                            creation_loc: ParserRuleDeclarationLocation::here(),
                        },
                    ]
                })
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
        counter: boseiju_tree::ability_tree::deed::put_counters::CounterKind::NewCounter(first.clone()),
        #[cfg(feature = "spanned_tree")]
        span,
    })
}

pub fn rules() -> impl Iterator<Item = ParserRule> {
    counted_rules().chain(run_rules())
}
