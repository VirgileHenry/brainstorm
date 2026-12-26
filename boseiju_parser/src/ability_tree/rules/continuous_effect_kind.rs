mod gain_control;
mod modify_rules_effects;
mod prevent_damage;

use crate::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use boseiju_tree::ability_tree::continuous_effect;
use idris::Idris;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<cost modification effect>" is a continuous effect kind */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::CostModificationEffect {
                cost_modification: Default::default(),
            }
            .id()]),
            merged: ParserNode::ContinuousEffectKind {
                kind: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::CostModificationEffect { cost_modification }] => Ok(ParserNode::ContinuousEffectKind {
                    kind: continuous_effect::ContinuousEffectKind::CostModificationEffect(cost_modification.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<replacement effect>" is a continuous effect kind */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::ReplacementEffect {
                effect: Default::default(),
            }
            .id()]),
            merged: ParserNode::ContinuousEffectKind {
                kind: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::ReplacementEffect { effect }] => Ok(ParserNode::ContinuousEffectKind {
                    kind: continuous_effect::ContinuousEffectKind::ReplacementEffect(effect.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<object mod effect>" is a continuous effect kind */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::ObjectModsEffect {
                effect: Default::default(),
            }
            .id()]),
            merged: ParserNode::ContinuousEffectKind {
                kind: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::ObjectModsEffect { effect }] => Ok(ParserNode::ContinuousEffectKind {
                    kind: continuous_effect::ContinuousEffectKind::ObjectModEffect(effect.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<player gains abilities effect>" is a continuous effect kind */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::PlayerGainsAbilitiesEffect {
                effect: Default::default(),
            }
            .id()]),
            merged: ParserNode::ContinuousEffectKind {
                kind: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::PlayerGainsAbilitiesEffect { effect }] => Ok(ParserNode::ContinuousEffectKind {
                    kind: continuous_effect::ContinuousEffectKind::PlayerGainsAbilities(effect.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<card gains abilities effect>" is a continuous effect kind */
        rule! {
            [ParserNode::CardGainsAbilitiesEffect { effect }] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(ParserNode::ContinuousEffectKind {
                    kind: continuous_effect::ContinuousEffectKind::CardGainsAbilities(effect.clone()),
                })
            }
        },
        /* "<spell gains abilities effect>" is a continuous effect kind */
        rule! {
            [ParserNode::SpellGainsAbilitiesEffect { effect }] => ParserNode::ContinuousEffectKind { kind } => {
                Ok(ParserNode::ContinuousEffectKind {
                    kind: continuous_effect::ContinuousEffectKind::SpellGainsAbilities(effect.clone()),
                })
            }
        },
        /* "<prevent damage effect>" is a continuous effect kind */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::PreventDamageEffect {
                effect: Default::default(),
            }
            .id()]),
            merged: ParserNode::ContinuousEffectKind {
                kind: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::PreventDamageEffect { effect }] => Ok(ParserNode::ContinuousEffectKind {
                    kind: continuous_effect::ContinuousEffectKind::PreventDamage(effect.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<gain control effect>" is a continuous effect kind */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::GainControlEffect {
                effect: Default::default(),
            }
            .id()]),
            merged: ParserNode::ContinuousEffectKind {
                kind: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::GainControlEffect { effect }] => Ok(ParserNode::ContinuousEffectKind {
                    kind: continuous_effect::ContinuousEffectKind::GainControl(effect.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
    ]
    .into_iter()
    .chain(gain_control::rules())
    .chain(modify_rules_effects::rules())
    .chain(prevent_damage::rules())
}
