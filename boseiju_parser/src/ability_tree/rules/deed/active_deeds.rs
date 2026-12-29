use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use idris::Idris;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<add mana active>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedAddManaActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedAddManaActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::AddMana(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<attach active>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedAttachActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedAttachActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Attach(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<attack active>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedAttackActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedAttackActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Attack(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<becomes blocked active>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedBecomesBlockedActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedBecomesBlockedActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::BecomesBlocked(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<becomes the target active>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedBecomesTheTargetActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedBecomesTheTargetActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::BecomesTheTarget(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<blocks active>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedBlocksActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedBlocksActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Blocks(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active cast deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedCastActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedCastActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Cast(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active create token deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedCreateTokenActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedCreateTokenActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::CreateToken(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active deal damages deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedDealDamagesActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedDealDamagesActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::DealDamages(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active destroy deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedDestroyActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedDestroyActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Destroy(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active discard deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedDiscardActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedDiscardActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Discard(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active draw deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedDrawActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedDrawActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Draw(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active gain life deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedGainLifeActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedGainLifeActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::GainLife(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active get counters deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedGetCountersActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedGetCountersActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::GetCounters(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active lose life deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedLoseLifeActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedLoseLifeActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::LoseLife(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active move card deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedMoveCardActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedMoveCardActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::MoveCard(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active put counters deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedPutCountersActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedPutCountersActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::PutCounters(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active sacrifice deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedSacrificeActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedSacrificeActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Sacrifice(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active look at deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedLookAtActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedLookAtActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::LookAt(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active counter deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedCounterActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedCounterActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Counter(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active reveal deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedRevealActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedRevealActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Reveal(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active search deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedSearchActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedSearchActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Search(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active tap deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::TapActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::TapActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Tap(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active mill deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedMillActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedMillActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Mill(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active shuffle deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedShuffleActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedShuffleActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Shuffle(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active investigate deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedInvestigateActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedInvestigateActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Investigate(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active amass deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedAmassActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedAmassActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Amass(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active discover deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedDiscoverActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedDiscoverActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Discover(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active recruit deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedRecruitActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedRecruitActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Recruit(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active choose deed>" is an active deed */
        rule! {
            [
                ParserNode::DeedChooseActive { deed },
            ] => ParserNode::DeedActiveForm { deed } => {
                Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Choose(deed.clone()),
                })
            }
        },
        /* "<active choose-player deed>" is an active deed */
        rule! {
            [
                ParserNode::DeedChoosePlayerActive { deed },
            ] => ParserNode::DeedActiveForm { deed } => {
                Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::ChoosePlayer(deed.clone()),
                })
            }
        },
        /* "<active regenerate deed>" is an active deed */
        rule! {
            [
                ParserNode::DeedRegenerateActive { deed },
            ] => ParserNode::DeedActiveForm { deed } => {
                Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Regenerate(deed.clone()),
                })
            }
        },
        /* "<active remove counters deed>" is an active deed */
        rule! {
            [
                ParserNode::DeedRemoveCountersActive { deed },
            ] => ParserNode::DeedActiveForm { deed } => {
                Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::RemoveCounters(deed.clone()),
                })
            }
        },
        /* "<active scry deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedScryActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedScryActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Scry(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active surveil deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedSurveilActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedSurveilActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Surveil(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active untap deed>" is an active deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::UntapActive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedActiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::UntapActive { deed }] => Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Untap(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<active play deed>" is an active deed */
        rule! {
            [ParserNode::DeedPlayActive { deed }] => ParserNode::DeedActiveForm { deed } => {
                Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Play(deed.clone()),
                })
            }
        },
        /* "<active standalone keyword action deed>" is an active deed */
        rule! {
            [ParserNode::DeedStandaloneKeywordActionActive { deed }] => ParserNode::DeedActiveForm { deed } => {
                Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::StandaloneKeywordAction(deed.clone()),
                })
            }
        },
        /* "<active creature keyword action deed>" is an active deed: "it explores." */
        rule! {
            [ParserNode::DeedCreatureKeywordActionActive { deed }] => ParserNode::DeedActiveForm { deed } => {
                Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::CreatureKeywordAction(deed.clone()),
                })
            }
        },
        /* "<active copy deed>" is an active deed: "copy target instant or sorcery spell." */
        rule! {
            [ParserNode::DeedCopyActive { deed }] => ParserNode::DeedActiveForm { deed } => {
                Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Copy(deed.clone()),
                })
            }
        },
        /* "<active retargeting deed>" is an active deed: "choose new targets for the copy." */
        rule! {
            [ParserNode::DeedChooseNewTargetsActive { deed }] => ParserNode::DeedActiveForm { deed } => {
                Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::ChooseNewTargets(deed.clone()),
                })
            }
        },
        /* "<fixed player action deed>" is an active deed: "you become the monarch." */
        rule! {
            [ParserNode::DeedFixedPlayerAction { deed }] => ParserNode::DeedActiveForm { deed } => {
                Ok(ParserNode::DeedActiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::FixedPlayerAction(*deed),
                })
            }
        },
    ]
    .into_iter()
}
