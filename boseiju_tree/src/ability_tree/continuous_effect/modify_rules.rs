mod creature_cant_do_action;

pub use creature_cant_do_action::CreatureCantDoAction;

/// Continuous effect that modify rules.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "modify rule effect", label = "modify rule effect")]
pub enum ModifyRuleEffect {
    CreatureCantDoAction(CreatureCantDoAction),
}

impl Default for ModifyRuleEffect {
    fn default() -> Self {
        Self::CreatureCantDoAction(Default::default())
    }
}
