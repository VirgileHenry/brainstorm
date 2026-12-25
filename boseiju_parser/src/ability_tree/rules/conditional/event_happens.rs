use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use idris::Idris;

#[cfg(feature = "spanned_tree")]
use boseiju_span::Spanned;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* A bare, present tense event is a condition on that event happening now:
         * "unless an opponent sacrifices a land", "if that player discards a card".
         *
         * The past tense reading, "if a creature died this turn", is the sibling rule in
         * `event_occured.rs`, which consumes a backward duration after the event. The two
         * can never derive the same span: this one stops at the event, that one always
         * eats one more token. */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::Event {
                event: Default::default(),
            }
            .id()]),
            merged: ParserNode::Condition {
                condition: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::Event { event }] => Ok(ParserNode::Condition {
                    condition: boseiju_tree::ability_tree::conditional::Condition::EventHappens(
                        boseiju_tree::ability_tree::conditional::ConditionEventHappens {
                            #[cfg(feature = "spanned_tree")]
                            span: event.span(),
                            event: event.clone(),
                        },
                    ),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
}
