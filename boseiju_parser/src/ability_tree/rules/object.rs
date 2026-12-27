mod affected_by_deed;
mod all_of;
mod artifact;
mod card;
mod creature;
mod damage_receiver;
mod enchantment;
mod land;
mod permanent;
mod spell;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        affected_by_deed::rules().collect::<Vec<_>>(),
        all_of::rules().collect::<Vec<_>>(),
        artifact::rules().collect::<Vec<_>>(),
        card::rules().collect::<Vec<_>>(),
        creature::rules().collect::<Vec<_>>(),
        damage_receiver::rules().collect::<Vec<_>>(),
        enchantment::rules().collect::<Vec<_>>(),
        land::rules().collect::<Vec<_>>(),
        permanent::rules().collect::<Vec<_>>(),
        spell::rules().collect::<Vec<_>>(),
    ]
    .into_iter()
    .flatten()
}
