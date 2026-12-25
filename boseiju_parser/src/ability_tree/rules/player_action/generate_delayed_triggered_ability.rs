use crate::ability_tree::rules::ParserNode;
use boseiju_derive::rule;
use boseiju_lexer::Token;
use boseiju_lexer::intermediate;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

/// Wraps a single imperative into the spell ability a delayed triggered ability waits to put on
/// the stack.
///
/// The postfix wording writes the deed first and the instant after it ("exile it at the beginning
/// of the next end step."), so what the rule has in hand is one imperative, while
/// [`boseiju_tree::ability_tree::ability::triggered::DelayedTriggerAbility`] holds the effect as a
/// whole spell ability. The two intermediate nodes are the same ones the grammar would have built
/// had the clause stood alone as a sentence.
fn spell_ability_of(
    imperative: &boseiju_tree::ability_tree::imperative::Imperative,
) -> boseiju_tree::ability_tree::ability::spell::SpellAbility {
    let mut imperatives = boseiju_tree::HeapArrayVec::new();
    imperatives.push(imperative.clone());

    let list = boseiju_tree::ability_tree::imperative_list::ImperativeList {
        imperatives,
        #[cfg(feature = "spanned_tree")]
        span: imperative.span(),
    };

    let mut effects = boseiju_tree::HeapArrayVec::new();
    effects.push(boseiju_tree::ability_tree::statement::Statement::Imperatives(list));

    boseiju_tree::ability_tree::ability::spell::SpellAbility {
        effects,
        #[cfg(feature = "spanned_tree")]
        span: imperative.span(),
    }
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "at <incoming instant>, <spell ability>" generates a delayed triggered ability:
         * "at the beginning of the next end step, return that creature to its owner's hand."
         *
         * Keyed on the instant *node*, so every incoming instant the grammar can build opens one.
         * The effect is taken as a whole spell ability because the clause after the comma runs to
         * the end of the sentence. */
        rule! {
            [
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::At {
                    #[cfg(feature = "spanned_tree")]
                    span: at_span,
                })),
                ParserNode::IncomingInstant { instant },
                ParserNode::LexerToken(Token::ControlFlow(intermediate::ControlFlow::Comma {
                    #[cfg(feature = "spanned_tree")]
                    span: _comma_span,
                })),
                ParserNode::SpellAbility { ability },
            ] => ParserNode::PlayerAction { action } => {
                Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::GenerateDelayedTriggeredAbility(
                        boseiju_tree::ability_tree::player_action::generate_delayed_triggered_ability::GenerateDelayedTriggeredAbility {
                            ability: boseiju_tree::ability_tree::ability::triggered::DelayedTriggerAbility {
                                instant: instant.clone(),
                                effect: ability.clone(),
                                #[cfg(feature = "spanned_tree")]
                                span: at_span.merge(&ability.span()),
                            },
                            #[cfg(feature = "spanned_tree")]
                            span: at_span.merge(&ability.span()),
                        },
                    ),
                })
            }
        },
        /* "<imperative> at <incoming instant>" generates the same delayed triggered ability with
         * the instant written last: "exile it at the beginning of the next end step.",
         * "sacrifice them at the beginning of the next end step."
         *
         * The deed side is one imperative rather than a spell ability, because the instant
         * qualifies the clause it is attached to and not every sentence before it. */
        rule! {
            [
                ParserNode::Imperative { imperative },
                ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::At {
                    #[cfg(feature = "spanned_tree")]
                    span: _at_span,
                })),
                ParserNode::IncomingInstant { instant },
            ] => ParserNode::PlayerAction { action } => {
                Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::GenerateDelayedTriggeredAbility(
                        boseiju_tree::ability_tree::player_action::generate_delayed_triggered_ability::GenerateDelayedTriggeredAbility {
                            ability: boseiju_tree::ability_tree::ability::triggered::DelayedTriggerAbility {
                                instant: instant.clone(),
                                effect: spell_ability_of(imperative),
                                #[cfg(feature = "spanned_tree")]
                                span: imperative.span().merge(&instant.span()),
                            },
                            #[cfg(feature = "spanned_tree")]
                            span: imperative.span().merge(&instant.span()),
                        },
                    ),
                })
            }
        },
    ]
    .into_iter()
}
