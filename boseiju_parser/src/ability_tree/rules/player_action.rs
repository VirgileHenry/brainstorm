mod for_each;
mod generate_continuous_effect;
mod generate_delayed_triggered_ability;
mod modal;
mod one_among;

use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use idris::Idris;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<active add mana deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedAddManaActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedAddManaActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::AddMana(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active attach deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedAttachActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedAttachActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Attach(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active create token deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedCreateTokenActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedCreateTokenActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::CreateToken(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active deal damage deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedDealDamagesActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedDealDamagesActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::DealDamages(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active destroy deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedDestroyActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedDestroyActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Destroy(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active discard deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedDiscardActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedDiscardActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Discard(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active draw deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedDrawActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedDrawActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Draw(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active gain life deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedGainLifeActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedGainLifeActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::GainLife(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active get counters deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedGetCountersActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedGetCountersActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::GetCounters(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active lose life deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedLoseLifeActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedLoseLifeActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::LoseLife(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active move card deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedMoveCardActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedMoveCardActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::MoveCard(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active put counters deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedPutCountersActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedPutCountersActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::PutCounters(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active look at deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedLookAtActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedLookAtActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::LookAt(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active retargeting deed>" is a player action */
        rule! {
            [ParserNode::DeedChooseNewTargetsActive { deed }] => ParserNode::PlayerAction { action } => {
                Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::ChooseNewTargets(deed.clone()),
                })
            }
        },
        /* "<active copy deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedCopyActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedCopyActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Copy(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active counter deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedCounterActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedCounterActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Counter(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active reveal deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedRevealActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedRevealActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Reveal(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active search library deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedSearchActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedSearchActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Search(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active tap deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::TapActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::TapActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Tap(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active untap deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::UntapActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::UntapActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Untap(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active mill deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedMillActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedMillActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Mill(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active shuffle deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedShuffleActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedShuffleActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Shuffle(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active investigate deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedInvestigateActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedInvestigateActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Investigate(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active amass deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedAmassActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedAmassActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Amass(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active discover deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedDiscoverActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedDiscoverActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Discover(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active recruit deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedRecruitActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedRecruitActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Recruit(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active choose deed>" is a player action */
        rule! {
            [
                ParserNode::DeedChooseActive { deed },
            ] => ParserNode::PlayerAction { action } => {
                Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Choose(deed.clone()),
                })
            }
        },
        /* "<active choose-player deed>" is a player action */
        rule! {
            [
                ParserNode::DeedChoosePlayerActive { deed },
            ] => ParserNode::PlayerAction { action } => {
                Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::ChoosePlayer(deed.clone()),
                })
            }
        },
        /* "<active become level deed>" is a player action.
         *
         * This is what makes the level-up ability's effect an imperative: a `DeedActiveForm` is
         * consumed by nothing but the shared-subject rules, so an active deed reaches a statement
         * only by being lifted into a `PlayerAction` first. There is no `active_deeds.rs` entry
         * beside it for the same reason -- "level 2" has no subject to share with a neighbour. */
        rule! {
            [
                ParserNode::DeedBecomeLevelActive { deed },
            ] => ParserNode::PlayerAction { action } => {
                Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::BecomeLevel(deed.clone()),
                })
            }
        },
        /* "<active regenerate deed>" is a player action */
        rule! {
            [
                ParserNode::DeedRegenerateActive { deed },
            ] => ParserNode::PlayerAction { action } => {
                Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Regenerate(deed.clone()),
                })
            }
        },
        /* "<active scry deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedScryActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedScryActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Scry(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active surveil deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedSurveilActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedSurveilActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Surveil(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active remove counters deed>" is a player action */
        rule! {
            [
                ParserNode::DeedRemoveCountersActive { deed },
            ] => ParserNode::PlayerAction { action } => {
                Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::RemoveCounters(deed.clone()),
                })
            }
        },
        /* "<active sacrifice deed>" is a player action */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedSacrificeActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::PlayerAction {
                action: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedSacrificeActive { deed }] => Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::Sacrifice(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active pay mana deed>" is a player action: "you may pay {3}." */
        rule! {
            [
                ParserNode::DeedPayManaActive { deed },
            ] => ParserNode::PlayerAction { action } => {
                Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::PayMana(deed.clone()),
                })
            }
        },
        /* "<active pay counters deed>" is a player action: "you may pay {e}{e}." */
        rule! {
            [
                ParserNode::DeedPayCountersActive { deed },
            ] => ParserNode::PlayerAction { action } => {
                Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::PayCounters(deed.clone()),
                })
            }
        },
        /* "<active pay life deed>" is a player action: "you may pay 3 life." */
        rule! {
            [
                ParserNode::DeedPayLifeActive { deed },
            ] => ParserNode::PlayerAction { action } => {
                Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::PayLife(deed.clone()),
                })
            }
        },
        /* "<active standalone keyword action deed>" is a player action: "proliferate." */
        rule! {
            [
                ParserNode::DeedStandaloneKeywordActionActive { deed },
            ] => ParserNode::PlayerAction { action } => {
                Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::StandaloneKeywordAction(deed.clone()),
                })
            }
        },
        /* "<active creature keyword action deed>" is a player action: "it explores."
         *
         * The subject is the creature, not the player, exactly as it is for the damage-dealing
         * action above: an imperative sentence is still what the effect instructs, whoever the
         * text names as doing it. */
        rule! {
            [
                ParserNode::DeedCreatureKeywordActionActive { deed },
            ] => ParserNode::PlayerAction { action } => {
                Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::CreatureKeywordAction(deed.clone()),
                })
            }
        },
        /* "<fixed player action deed>" is a player action: "you become the monarch." */
        rule! {
            [
                ParserNode::DeedFixedPlayerAction { deed },
            ] => ParserNode::PlayerAction { action } => {
                Ok(ParserNode::PlayerAction {
                    action: boseiju_tree::ability_tree::player_action::PlayerAction::FixedPlayerAction(*deed),
                })
            }
        },
    ]
    .into_iter()
    .chain(for_each::rules())
    .chain(generate_continuous_effect::rules())
    .chain(generate_delayed_triggered_ability::rules())
    .chain(modal::rules())
    .chain(one_among::rules())
}
