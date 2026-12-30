use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use idris::Idris;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<pay mana deed>" makes up an atomic cost */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::PayMana {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::AtomicCost {
                cost: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::PayMana { deed }] => Ok(ParserNode::AtomicCost {
                    cost: boseiju_tree::ability_tree::cost::AtomicCost::Mana(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<pay life deed>" makes up an atomic cost */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::PayLife {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::AtomicCost {
                cost: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::PayLife { deed }] => Ok(ParserNode::AtomicCost {
                    cost: boseiju_tree::ability_tree::cost::AtomicCost::Life(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<pay counters deed>" makes up an atomic cost: "{t}, pay {e}: scry 1.",
         * "equip—pay {e}{e}." */
        rule! {
            [
                ParserNode::PayCounters { deed },
            ] => ParserNode::AtomicCost { cost } => {
                Ok(ParserNode::AtomicCost {
                    cost: boseiju_tree::ability_tree::cost::AtomicCost::Counters(deed.clone()),
                })
            }
        },
        /* "<discard deed>" makes up an atomic cost */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedDiscardPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::AtomicCost {
                cost: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedDiscardPassive { deed }] => Ok(ParserNode::AtomicCost {
                    cost: boseiju_tree::ability_tree::cost::AtomicCost::Discard(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive move card deed>" makes up an atomic cost: "{t}, exile this artifact:",
         * "{1}{g}, exile two cards from your graveyard:", "evoke—exile a red card from your
         * hand." */
        rule! {
            [
                ParserNode::DeedMoveCardPassive { deed },
            ] => ParserNode::AtomicCost { cost } => {
                Ok(ParserNode::AtomicCost {
                    cost: boseiju_tree::ability_tree::cost::AtomicCost::MoveCard(deed.clone()),
                })
            }
        },
        /* "<remove counters deed>" makes up an atomic cost */
        rule! {
            [
                ParserNode::DeedRemoveCountersPassive { deed },
            ] => ParserNode::AtomicCost { cost } => {
                Ok(ParserNode::AtomicCost {
                    cost: boseiju_tree::ability_tree::cost::AtomicCost::RemoveCounters(deed.clone()),
                })
            }
        },
        /* "<put counters deed>" makes up an atomic cost: "{t}, put a page counter on this
         * artifact: scry 1.", "cumulative upkeep—put a -1/-1 counter on this creature." */
        rule! {
            [
                ParserNode::DeedPutCountersPassive { deed },
            ] => ParserNode::AtomicCost { cost } => {
                Ok(ParserNode::AtomicCost {
                    cost: boseiju_tree::ability_tree::cost::AtomicCost::PutCounters(deed.clone()),
                })
            }
        },
        /* "<sacrifice deed>" makes up an atomic cost */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedSacrificePassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::AtomicCost {
                cost: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedSacrificePassive { deed }] => Ok(ParserNode::AtomicCost {
                    cost: boseiju_tree::ability_tree::cost::AtomicCost::Sacrifice(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<tap deed>" makes up an atomic cost */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::TapPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::AtomicCost {
                cost: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::TapPassive { deed }] => Ok(ParserNode::AtomicCost {
                    cost: boseiju_tree::ability_tree::cost::AtomicCost::Tap(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<loyalty symbol>" makes up an atomic cost */
        rule! {
            [
                ParserNode::LoyaltyCost { cost },
            ] => ParserNode::AtomicCost { cost } => {
                Ok(ParserNode::AtomicCost {
                    cost: boseiju_tree::ability_tree::cost::AtomicCost::Loyalty(cost.clone()),
                })
            }
        },
        /* "<untap deed>" makes up an atomic cost */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::UntapPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::AtomicCost {
                cost: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::UntapPassive { deed }] => Ok(ParserNode::AtomicCost {
                    cost: boseiju_tree::ability_tree::cost::AtomicCost::Untap(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
}
