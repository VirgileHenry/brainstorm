use crate::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::terminal;
use boseiju_tree::ability_tree::time;

use crate::ability_tree::rules::ParserRule;

/// A step and a phase are the same kind of thing to everything that reads a time: one
/// discrete slice of a turn.
///
/// The lexer keeps them apart because the vocabularies are separate -- "upkeep" is a
/// [`terminal::Step`], "first main phase" a [`terminal::Phase`] -- and a rule is keyed on the
/// token's payload, so a rule written against `Token::Step` has to be generated once per step
/// and never sees a phase at all. Lifting both families into one node is what lets
/// `rules/instant.rs` state each of its seven readings once, and it is why the phases, which
/// no instant rule reached before, now read like the steps do.
pub fn rules() -> impl Iterator<Item = ParserRule> {
    let steps = <terminal::Step as idris::ConstVariants>::VARIANTS.iter().map(|step| {
        rule! {
            [
                /* The id depends on which step this rule was generated for, and the
                 * pattern below only binds it -- hence the explicit id expression. */
                ParserNode::LexerToken(Token::Step(step)) = ParserNode::LexerToken(Token::Step(*step)),
            ] => ParserNode::StepOrPhase { step_or_phase } => {
                Ok(ParserNode::StepOrPhase {
                    step_or_phase: time::StepOrPhase::Step(step.clone()),
                })
            }
        }
    });

    let phases = <terminal::Phase as idris::ConstVariants>::VARIANTS.iter().map(|phase| {
        rule! {
            [
                /* Same as above: the id is the phase this rule was generated for. */
                ParserNode::LexerToken(Token::Phase(phase)) = ParserNode::LexerToken(Token::Phase(*phase)),
            ] => ParserNode::StepOrPhase { step_or_phase } => {
                Ok(ParserNode::StepOrPhase {
                    step_or_phase: time::StepOrPhase::Phase(phase.clone()),
                })
            }
        }
    });

    steps.chain(phases)
}
