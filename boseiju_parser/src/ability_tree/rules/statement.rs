mod cast_restriction;
mod conditional_imperative;
mod imperatives;
mod mana_restriction;
mod may_ability;
mod reflexive_trigger;
mod x_defined;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        imperatives::rules().collect::<Vec<_>>(),
        may_ability::rules().collect::<Vec<_>>(),
        conditional_imperative::rules().collect::<Vec<_>>(),
        reflexive_trigger::rules().collect::<Vec<_>>(),
        mana_restriction::rules().collect::<Vec<_>>(),
        cast_restriction::rules().collect::<Vec<_>>(),
        x_defined::rules().collect::<Vec<_>>(),
    ]
    .into_iter()
    .flatten()
}
