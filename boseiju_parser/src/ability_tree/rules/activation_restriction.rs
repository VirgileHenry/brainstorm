use super::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::ability::activated;
use boseiju_tree::ability_tree::conditional;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/* The "Activate only ..." sentence an activated ability may carry after its effect
 * (CR 113.3b).
 *
 * The sentence is read in two layers. Each "only ..." clause reduces on its own, to an
 * `ActivationRestrictionClause`, and the verb "activate" then turns one clause into the
 * finished restriction. That split is what lets the conjunction of "activate only during
 * your turn and only once each turn." work: its second clause is written without the verb,
 * so it is only reachable as a node if the clause is a node. Every clause wording therefore
 * combines with every other, in either order and in chains of three, out of one joining
 * rule rather than one rule per ordered pair. */
pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    clause_rules().chain(join_rules())
}

/* The "only ..." clauses themselves, one rule per wording. The span each one takes starts at
 * its own "only", not at the "activate" that may precede it, so that a clause written second
 * and a clause written first are spanned the same way. */
fn clause_rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    /* "only as a sorcery" / "only as an instant": the two timings the comprehensive rules
     * give an activation (CR 602.5d). The article is part of the rule because "a" and "an"
     * are distinct tokens, so each timing comes with the one English spells it with. */
    let timing_rules = [
        (
            mtg_data::CardType::Sorcery,
            intermediate::EnglishArticle::A {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
        ),
        (
            mtg_data::CardType::Instant,
            intermediate::EnglishArticle::An {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
        ),
    ]
    .into_iter()
    .map(|(card_type, article)| {
        let card_type = boseiju_lexer::terminal::CardType {
            card_type,
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        };
        rule! {
            [
                ParserNode::LexerToken(Token::AdverbialRestrictive(intermediate::AdverbialRestrictive::Only {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::As {
                    #[cfg(feature = "spanned_tree")]
                    span: _as_span,
                })),
                /* Both the article and the card type decide the id of the rule this
                 * closure generates, and the patterns only bind them. */
                ParserNode::LexerToken(Token::EnglishArticle(_article))
                    = ParserNode::LexerToken(Token::EnglishArticle(article)),
                ParserNode::LexerToken(Token::CardType(card_type))
                    = ParserNode::LexerToken(Token::CardType(card_type)),
            ] => ParserNode::ActivationRestrictionClause { restriction } => {
                Ok(ParserNode::ActivationRestrictionClause {
                    restriction: activated::ActivationRestriction::Timing(
                        activated::ActivationTimingRestriction {
                            card_type: *card_type,
                            #[cfg(feature = "spanned_tree")]
                            span: start_span.merge(&card_type.span()),
                        },
                    ),
                })
            }
        }
    });

    let default_rules = vec![
        /* "only once each turn" is a cap of one activation per turn (CR 602.5e). The count
         * is a number rather than a flag so that a wording naming another cap has somewhere
         * to go. */
        rule! {
            [
                ParserNode::LexerToken(Token::AdverbialRestrictive(intermediate::AdverbialRestrictive::Only {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::Once {
                    #[cfg(feature = "spanned_tree")]
                    span: once_span,
                })),
                ParserNode::LexerToken(Token::CountSpecifier(intermediate::CountSpecifier::All {
                    #[cfg(feature = "spanned_tree")]
                    span: _each_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Turn {
                    #[cfg(feature = "spanned_tree")]
                    span: turn_span,
                })),
            ] => ParserNode::ActivationRestrictionClause { restriction } => {
                Ok(ParserNode::ActivationRestrictionClause {
                    restriction: activated::ActivationRestriction::Frequency(
                        activated::ActivationFrequencyRestriction {
                            count: boseiju_tree::ability_tree::number::Number::Flat(
                                boseiju_tree::ability_tree::number::FlatNumber {
                                    number: 1,
                                    #[cfg(feature = "spanned_tree")]
                                    span: *once_span,
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: start_span.merge(turn_span),
                        },
                    ),
                })
            }
        },
        /* "only if <condition>" is the condition the ability already knows how to build, read
         * as the "if" clause of a conditional. */
        rule! {
            [
                ParserNode::LexerToken(Token::AdverbialRestrictive(intermediate::AdverbialRestrictive::Only {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::EnglishConditional(intermediate::EnglishConditional::If {
                    #[cfg(feature = "spanned_tree")]
                    span: _if_span,
                })),
                ParserNode::Condition { condition },
            ] => ParserNode::ActivationRestrictionClause { restriction } => {
                Ok(ParserNode::ActivationRestrictionClause {
                    restriction: activated::ActivationRestriction::Conditional(conditional::Conditional::If(
                        conditional::ConditionalIf {
                            condition: condition.clone(),
                            #[cfg(feature = "spanned_tree")]
                            span: start_span.merge(&condition.span()),
                        },
                    )),
                })
            }
        },
        /* "only during your turn" is the same "it is your turn" condition the trigger
         * conditions build out of the same three words. */
        rule! {
            [
                ParserNode::LexerToken(Token::AdverbialRestrictive(intermediate::AdverbialRestrictive::Only {
                    #[cfg(feature = "spanned_tree")]
                    span: start_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::During {
                    #[cfg(feature = "spanned_tree")]
                    span: during_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Your {
                    #[cfg(feature = "spanned_tree")]
                    span: _your_span,
                })),
                ParserNode::LexerToken(Token::AmbiguousToken(intermediate::AmbiguousToken::Turn {
                    #[cfg(feature = "spanned_tree")]
                    span: turn_span,
                })),
            ] => ParserNode::ActivationRestrictionClause { restriction } => {
                Ok(ParserNode::ActivationRestrictionClause {
                    restriction: activated::ActivationRestriction::Conditional(conditional::Conditional::If(
                        conditional::ConditionalIf {
                            condition: conditional::Condition::ThisIsYourTurn(
                                conditional::ConditionThisIsYourTurn {
                                    #[cfg(feature = "spanned_tree")]
                                    span: during_span.merge(turn_span),
                                },
                            ),
                            #[cfg(feature = "spanned_tree")]
                            span: start_span.merge(turn_span),
                        },
                    )),
                })
            }
        },
    ];

    default_rules.into_iter().chain(timing_rules)
}

/* The two rules that turn clauses into the finished instruction: the verb opens the sentence,
 * and "and" adds a clause to a sentence that is already one. */
fn join_rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "activate <clause>" is the one-clause instruction, which is every wording of it
         * apart from the conjunction below. */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Activate,
                        #[cfg(feature = "spanned_tree")]
                        span: _,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::ActivationRestrictionClause { restriction },
            ] => ParserNode::ActivationRestriction { restriction } => {
                Ok(ParserNode::ActivationRestriction {
                    restriction: restriction.clone(),
                })
            }
        },
        /* "<activation restriction> and <clause>" adds a clause to the instruction, as in
         * "activate only during your turn and only once each turn." (Nature's Chosen),
         * "activate only as a sorcery and only once each turn." (Sarkhan the Masterless) and
         * "activate only if you control an enchantment and only as a sorcery." (Starfield
         * Mystic). Written over a *finished* restriction on the left so that a third clause
         * costs nothing, the way `super::triggered_condition` joins trigger conditions. */
        rule! {
            [
                ParserNode::ActivationRestriction { restriction: first },
                ParserNode::LexerToken(Token::EnglishConjunction(intermediate::EnglishConjunction::And {
                    #[cfg(feature = "spanned_tree")]
                    span: _,
                })),
                ParserNode::ActivationRestrictionClause { restriction: second },
            ] => ParserNode::ActivationRestriction { restriction } => {
                Ok(ParserNode::ActivationRestriction {
                    restriction: all_restrictions(first, second)?,
                })
            }
        },
    ]
    .into_iter()
}

/* Gather two activation restrictions into the one instruction that holds every clause of both,
 * flattening a left-hand side that is itself a gathering so that "activate only A and only B
 * and only C" stays one list rather than nesting -- the shape `super::triggered_condition`
 * builds for a chain of trigger conditions.
 *
 * The clauses are conjunctive: the ability may be activated only at a moment that satisfies
 * all of them, so this is an `AllOf` and not the `OneAmong` a trigger condition's "and"
 * builds, where either occasion fires the ability by itself. */
fn all_restrictions(
    first: &activated::ActivationRestriction,
    second: &activated::ActivationRestriction,
) -> Result<activated::ActivationRestriction, &'static str> {
    const TOO_MANY: &str = "Too many clauses for a single activation restriction";

    let mut clauses = boseiju_tree::HeapArrayVec::new();
    match first {
        activated::ActivationRestriction::All(gathered) => {
            for clause in gathered.references.iter() {
                clauses.try_push(clause.clone()).map_err(|_| TOO_MANY)?;
            }
        }
        _ => clauses.try_push(first.clone()).map_err(|_| TOO_MANY)?,
    }
    clauses.try_push(second.clone()).map_err(|_| TOO_MANY)?;

    Ok(activated::ActivationRestriction::All(
        boseiju_tree::ability_tree::object::AllOf {
            references: clauses,
            #[cfg(feature = "spanned_tree")]
            span: first.span().merge(&second.span()),
        },
    ))
}
