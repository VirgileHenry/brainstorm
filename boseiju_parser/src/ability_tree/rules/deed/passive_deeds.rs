use crate::ability_tree::rules::ParserNode;
use crate::ability_tree::rules::ParserRule;
use crate::ability_tree::rules::ParserRuleDeclarationLocation;
use crate::ability_tree::rules::RuleLhs;
use boseiju_derive::rule;
use idris::Idris;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        /* "<add mana passive>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedAddManaPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedAddManaPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::AddMana(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<attack passive>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedAttackPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedAttackPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Attack(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<becomes blocked passive>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedBecomesBlockedPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedBecomesBlockedPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::BecomesBlocked(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<become level passive>" is a passive deed, which is the only way a trigger condition
         * can read it: `rules/event.rs` consumes a `DeedPassiveForm` and nothing else. */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedBecomeLevelPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedBecomeLevelPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::BecomeLevel(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<becomes the target passive>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedBecomesTheTargetPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedBecomesTheTargetPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::BecomesTheTarget(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<blocks passive>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedBlocksPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedBlocksPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Blocks(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive choose deed>" is a passive deed */
        rule! {
            [
                ParserNode::DeedChoosePassive { deed },
            ] => ParserNode::DeedPassiveForm { deed } => {
                Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Choose(deed.clone()),
                })
            }
        },
        /* "<passive choose-player deed>" is a passive deed */
        rule! {
            [
                ParserNode::DeedChoosePlayerPassive { deed },
            ] => ParserNode::DeedPassiveForm { deed } => {
                Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::ChoosePlayer(deed.clone()),
                })
            }
        },
        /* "<passive cast deed>" is an passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedCastPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedCastPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Cast(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive create token deed>" is an passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedCreateTokenPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedCreateTokenPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::CreateToken(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<is dealt damages deed>" is a passive deed */
        rule! {
            [ParserNode::DeedIsDealtDamagesPassive { deed }] => ParserNode::DeedPassiveForm { deed } => {
                Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::IsDealtDamages(deed.clone()),
                })
            }
        },
        /* "<passive deal damages deed>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedDealDamagesPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedDealDamagesPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::DealDamages(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive destroy deed>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedDestroyPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedDestroyPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Destroy(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive discard deed>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedDiscardPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedDiscardPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Discard(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive draw deed>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedDrawPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedDrawPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Draw(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<etb deed>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedEtb {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedEtb { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Etb(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<ltb deed>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedLtb {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedLtb { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Ltb(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive gain life deed>" is an passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedGainLifePassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedGainLifePassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::GainLife(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive get counters deed>" is an passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedGetCountersPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedGetCountersPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::GetCounters(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive lose life deed>" is an passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedLoseLifePassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedLoseLifePassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::LoseLife(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive move card deed>" is an passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedMoveCardPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedMoveCardPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::MoveCard(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive pay mana deed>" is an passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedPayManaPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedPayManaPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::PayMana(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive put counters deed>" is an passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedPutCountersPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedPutCountersPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::PutCounters(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive sacrifice deed>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedSacrificePassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedSacrificePassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Sacrifice(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive look at deed>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedLookAtPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedLookAtPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::LookAt(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive counter deed>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedCounterPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedCounterPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Counter(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive reveal deed>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedRevealPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedRevealPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Reveal(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive search deed>" is an passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedSearchPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedSearchPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Search(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive turn face up deed>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedTurnFaceUpPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedTurnFaceUpPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::TurnFaceUp(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive tap deed>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::TapPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::TapPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Tap(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive mill deed>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedMillPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedMillPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Mill(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive shuffle deed>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedShufflePassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedShufflePassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Shuffle(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive investigate deed>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedInvestigatePassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedInvestigatePassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Investigate(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive amass deed>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedAmassPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedAmassPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Amass(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive discover deed>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedDiscoverPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedDiscoverPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Discover(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive recruit deed>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedRecruitPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedRecruitPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Recruit(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive scry deed>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedScryPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedScryPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Scry(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive surveil deed>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::DeedSurveilPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::DeedSurveilPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Surveil(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive remove counters deed>" is a passive deed */
        rule! {
            [
                ParserNode::DeedRemoveCountersPassive { deed },
            ] => ParserNode::DeedPassiveForm { deed } => {
                Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::RemoveCounters(deed.clone()),
                })
            }
        },
        /* "<passive untap deed>" is a passive deed */
        ParserRule {
            expanded: RuleLhs::new(&[ParserNode::UntapPassive {
                deed: Default::default(),
            }
            .id()]),
            merged: ParserNode::DeedPassiveForm {
                deed: Default::default(),
            }
            .id(),
            reduction: |nodes: &[ParserNode]| match &nodes {
                &[ParserNode::UntapPassive { deed }] => Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Untap(deed.clone()),
                }),
                _ => Err("Provided tokens do not match rule definition"),
            },
            creation_loc: ParserRuleDeclarationLocation::here(),
        },
        /* "<passive play deed>" is a passive deed */
        rule! {
            [ParserNode::DeedPlayPassive { deed }] => ParserNode::DeedPassiveForm { deed } => {
                Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Play(deed.clone()),
                })
            }
        },
        /* "<passive standalone keyword action deed>" is a passive deed */
        rule! {
            [ParserNode::DeedStandaloneKeywordActionPassive { deed }] => ParserNode::DeedPassiveForm { deed } => {
                Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::StandaloneKeywordAction(deed.clone()),
                })
            }
        },
        /* "<passive creature keyword action deed>" is a passive deed:
         * "whenever a creature you control explores, …" */
        rule! {
            [ParserNode::DeedCreatureKeywordActionPassive { deed }] => ParserNode::DeedPassiveForm { deed } => {
                Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::CreatureKeywordAction(deed.clone()),
                })
            }
        },
        /* "<passive copy deed>" is a passive deed: "whenever you copy a spell, …" */
        rule! {
            [ParserNode::DeedCopyPassive { deed }] => ParserNode::DeedPassiveForm { deed } => {
                Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::Copy(deed.clone()),
                })
            }
        },
        /* "<fixed player action deed>" is a passive deed: "whenever the ring tempts you, …" */
        rule! {
            [ParserNode::DeedFixedPlayerAction { deed }] => ParserNode::DeedPassiveForm { deed } => {
                Ok(ParserNode::DeedPassiveForm {
                    deed: boseiju_tree::ability_tree::deed::Deed::FixedPlayerAction(*deed),
                })
            }
        },
    ]
    .into_iter()
}
