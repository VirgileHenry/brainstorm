/* Also a rule module, but its participle list and deed lookup are shared with
 * `object_specifiers/affected_this_way_specifiers.rs`, which reads the same words after the noun
 * instead of before it (D-180), hence the wider visibility. */
/* `pub` and not `pub(crate)`: `object` is itself a private module, so the two spellings reach
 * exactly as far as each other, and `dev/harness/rule_registration.sh` matches `(pub )?mod` --
 * a `pub(crate) mod` line reads to it as no `mod` line at all. */
pub mod affected_by_deed;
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
