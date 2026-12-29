//! "cast this spell only `<restriction>`" — the spell sibling of the "activate
//! only ..." instruction `rules/activation_restriction.rs` reads [CR 601.3e].
//!
//! 53 printings write one of these and it is the head of the `Cast` error
//! group. Every one of them starts on the same four tokens -- the keyword
//! action "cast", the demonstrative "this spell" and the restrictive adverb
//! "only" -- and differs only in what the restriction turns out to be, which is
//! how `rules/activation_restriction.rs` is written too.
//!
//! It builds a [`ParserNode::Statement`] rather than reaching back for the
//! effect it restricts, for the reason `statement/mana_restriction.rs` gives:
//! the sentence stands on its own ("destroy target creature. cast this spell
//! only during combat."), so as a statement it chains through
//! `rules/spell_ability.rs`'s sentence joining for free. See D-194.
//!
//! The two complements the corpus writes are a condition ("only if you control
//! a snow land.", "only during your turn.") and a window in the turn ("only
//! during combat.", "only during the declare blockers step.", "only after
//! combat."). The window is a [`ParserNode::StepOrPhase`], so every step and
//! every phase the lexer knows is read by the same two rules; the article is
//! written out because "during combat" has none and "during the declare
//! attackers step" does.

use crate::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;
use boseiju_tree::ability_tree::cast_restriction;
use boseiju_tree::ability_tree::conditional;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Wraps a finished restriction into the statement the sentence is.
fn cast_restriction(restriction: cast_restriction::CastRestriction) -> ParserNode {
    ParserNode::Statement {
        statement: boseiju_tree::ability_tree::statement::Statement::CastRestriction(restriction),
    }
}

/// The "if" clause of a conditional, the shape every reader of a condition
/// takes -- `rules/activation_restriction.rs` builds the same one out of
/// "activate only if ...".
fn conditional_if(
    condition: conditional::Condition,
    #[cfg(feature = "spanned_tree")] span: boseiju_span::Span,
) -> cast_restriction::CastRestriction {
    cast_restriction::CastRestriction::Conditional(conditional::Conditional::If(conditional::ConditionalIf {
        condition,
        #[cfg(feature = "spanned_tree")]
        span,
    }))
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "cast this spell only if <condition>" is the condition the ability already knows
         * how to build, read as the "if" clause of a conditional. */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: _cast_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: _this_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Spell {
                    #[cfg(feature = "spanned_tree")]
                    span: _spell_span,
                })),
                ParserNode::LexerToken(Token::AdverbialRestrictive(intermediate::AdverbialRestrictive::Only {
                    #[cfg(feature = "spanned_tree")]
                    span: _only_span,
                })),
                ParserNode::LexerToken(Token::EnglishConditional(intermediate::EnglishConditional::If {
                    #[cfg(feature = "spanned_tree")]
                    span: if_span,
                })),
                ParserNode::Condition { condition },
            ] => ParserNode::Statement { statement } => {
                Ok(cast_restriction(conditional_if(
                    condition.clone(),
                    #[cfg(feature = "spanned_tree")]
                    if_span.merge(&condition.span()),
                )))
            }
        },
        /* "cast this spell only during your turn" is the same "it is your turn" condition
         * the trigger conditions build out of the same three words. */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: _cast_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: _this_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Spell {
                    #[cfg(feature = "spanned_tree")]
                    span: _spell_span,
                })),
                ParserNode::LexerToken(Token::AdverbialRestrictive(intermediate::AdverbialRestrictive::Only {
                    #[cfg(feature = "spanned_tree")]
                    span: _only_span,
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
            ] => ParserNode::Statement { statement } => {
                Ok(cast_restriction(conditional_if(
                    conditional::Condition::ThisIsYourTurn(conditional::ConditionThisIsYourTurn {
                        #[cfg(feature = "spanned_tree")]
                        span: during_span.merge(turn_span),
                    }),
                    #[cfg(feature = "spanned_tree")]
                    during_span.merge(turn_span),
                )))
            }
        },
        /* "cast this spell only during <step or phase>", as in "only during combat": the
         * window the cast has to fall inside. */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: _cast_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: _this_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Spell {
                    #[cfg(feature = "spanned_tree")]
                    span: _spell_span,
                })),
                ParserNode::LexerToken(Token::AdverbialRestrictive(intermediate::AdverbialRestrictive::Only {
                    #[cfg(feature = "spanned_tree")]
                    span: _only_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::During {
                    #[cfg(feature = "spanned_tree")]
                    span: during_span,
                })),
                ParserNode::StepOrPhase { step_or_phase },
            ] => ParserNode::Statement { statement } => {
                Ok(cast_restriction(cast_restriction::CastRestriction::DuringStepOrPhase(
                    cast_restriction::CastDuringStepOrPhase {
                        step_or_phase: step_or_phase.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: during_span.merge(&step_or_phase.span()),
                    },
                )))
            }
        },
        /* "cast this spell only during the <step or phase>", as in "only during the declare
         * blockers step": the same window, said with the article the step names carry and
         * the phase names do not. */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: _cast_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: _this_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Spell {
                    #[cfg(feature = "spanned_tree")]
                    span: _spell_span,
                })),
                ParserNode::LexerToken(Token::AdverbialRestrictive(intermediate::AdverbialRestrictive::Only {
                    #[cfg(feature = "spanned_tree")]
                    span: _only_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::During {
                    #[cfg(feature = "spanned_tree")]
                    span: during_span,
                })),
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: _the_span,
                })),
                ParserNode::StepOrPhase { step_or_phase },
            ] => ParserNode::Statement { statement } => {
                Ok(cast_restriction(cast_restriction::CastRestriction::DuringStepOrPhase(
                    cast_restriction::CastDuringStepOrPhase {
                        step_or_phase: step_or_phase.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: during_span.merge(&step_or_phase.span()),
                    },
                )))
            }
        },
        /* "cast this spell only after <step or phase>", as in "only after combat": the
         * window that opens once the step or phase is over. */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: _cast_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: _this_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Spell {
                    #[cfg(feature = "spanned_tree")]
                    span: _spell_span,
                })),
                ParserNode::LexerToken(Token::AdverbialRestrictive(intermediate::AdverbialRestrictive::Only {
                    #[cfg(feature = "spanned_tree")]
                    span: _only_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::After {
                    #[cfg(feature = "spanned_tree")]
                    span: after_span,
                })),
                ParserNode::StepOrPhase { step_or_phase },
            ] => ParserNode::Statement { statement } => {
                Ok(cast_restriction(cast_restriction::CastRestriction::AfterStepOrPhase(
                    cast_restriction::CastAfterStepOrPhase {
                        step_or_phase: step_or_phase.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: after_span.merge(&step_or_phase.span()),
                    },
                )))
            }
        },
        /* "cast this spell only after the <step or phase>" is the same window with the
         * article a step name carries. */
        rule! {
            [
                ParserNode::LexerToken(Token::KeywordAction(intermediate::TensedKeywordAction {
                    token: intermediate::KeywordAction {
                        keyword_action: mtg_data::KeywordAction::Cast,
                        #[cfg(feature = "spanned_tree")]
                        span: _cast_span,
                    },
                    tense: boseiju_lexer::Tense::BaseForm,
                })),
                ParserNode::LexerToken(Token::EnglishDemonstrative(intermediate::EnglishDemonstrative::This {
                    #[cfg(feature = "spanned_tree")]
                    span: _this_span,
                })),
                ParserNode::LexerToken(Token::GameTerm(intermediate::GameTerm::Spell {
                    #[cfg(feature = "spanned_tree")]
                    span: _spell_span,
                })),
                ParserNode::LexerToken(Token::AdverbialRestrictive(intermediate::AdverbialRestrictive::Only {
                    #[cfg(feature = "spanned_tree")]
                    span: _only_span,
                })),
                ParserNode::LexerToken(Token::EnglishTemporal(intermediate::EnglishTemporal::After {
                    #[cfg(feature = "spanned_tree")]
                    span: after_span,
                })),
                ParserNode::LexerToken(Token::EnglishArticle(intermediate::EnglishArticle::The {
                    #[cfg(feature = "spanned_tree")]
                    span: _the_span,
                })),
                ParserNode::StepOrPhase { step_or_phase },
            ] => ParserNode::Statement { statement } => {
                Ok(cast_restriction(cast_restriction::CastRestriction::AfterStepOrPhase(
                    cast_restriction::CastAfterStepOrPhase {
                        step_or_phase: step_or_phase.clone(),
                        #[cfg(feature = "spanned_tree")]
                        span: after_span.merge(&step_or_phase.span()),
                    },
                )))
            }
        },
    ]
    .into_iter()
}
