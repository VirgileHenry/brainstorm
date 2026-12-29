pub mod additional_land_plays;
mod creature_can_do_action;
mod creature_can_only_do_action;
mod creature_cant_do_action;
mod creature_must_do_action;
pub mod deed_cant_happen;
pub mod deed_may_happen;
mod deed_must_happen;
pub mod maximum_hand_size;
pub mod play_with_revealed;
pub mod stack_object_cant_be_state;

pub use additional_land_plays::AdditionalLandPlaysEffect;
pub use creature_can_do_action::CreatureCanDoAction;
pub use creature_can_only_do_action::CreatureCanOnlyDoAction;
pub use creature_cant_do_action::CreatureCantDoAction;
pub use creature_must_do_action::CreatureMustDoAction;
pub use deed_cant_happen::DeedCantHappenEffect;
pub use deed_may_happen::DeedMayHappenEffect;
pub use deed_must_happen::DeedMustHappenEffect;
pub use maximum_hand_size::MaximumHandSizeEffect;
pub use play_with_revealed::PlayWithRevealedEffect;
pub use stack_object_cant_be_state::StackObjectCantBeStateEffect;

/// Continuous effect that modify rules.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "modify rule effect", label = "modify rule effect")]
pub enum ModifyRuleEffect {
    CreatureCantDoAction(CreatureCantDoAction),
    MaximumHandSize(MaximumHandSizeEffect),
    DeedCantHappen(DeedCantHappenEffect),
    StackObjectCantBeState(StackObjectCantBeStateEffect),
    /* Appended last so that no existing variant id moves. */
    CreatureMustDoAction(CreatureMustDoAction),
    DeedMustHappen(DeedMustHappenEffect),
    DeedMayHappen(DeedMayHappenEffect),
    AdditionalLandPlays(AdditionalLandPlaysEffect),
    CreatureCanOnlyDoAction(CreatureCanOnlyDoAction),
    CreatureCanDoAction(CreatureCanDoAction),
    PlayWithRevealed(PlayWithRevealedEffect),
}

impl Default for ModifyRuleEffect {
    fn default() -> Self {
        Self::CreatureCantDoAction(Default::default())
    }
}
