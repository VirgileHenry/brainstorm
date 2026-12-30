mod atomic_cost;
mod cost_grouping;
mod counter_cost;
mod dashed_cost;
mod imperative_cost;
mod life_cost;
mod loyalty_cost;
mod mana_cost;
mod tap_cost;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        atomic_cost::rules().collect::<Vec<_>>(),
        cost_grouping::rules().collect::<Vec<_>>(),
        counter_cost::rules().collect::<Vec<_>>(),
        dashed_cost::rules().collect::<Vec<_>>(),
        imperative_cost::rules().collect::<Vec<_>>(),
        life_cost::rules().collect::<Vec<_>>(),
        loyalty_cost::rules().collect::<Vec<_>>(),
        mana_cost::rules().collect::<Vec<_>>(),
        tap_cost::rules().collect::<Vec<_>>(),
    ]
    .into_iter()
    .flatten()
}
