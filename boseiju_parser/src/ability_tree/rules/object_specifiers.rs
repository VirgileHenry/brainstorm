mod affected_this_way_specifiers;
mod affected_with_specifiers;
mod artifact_specifiers;
mod attached_to_specifiers;
mod block_specifiers;
mod card_specifiers;
mod chosen_characteristic_specifiers;
mod common_specifiers;
mod controller_reference;
mod counter_specifiers;
mod creature_specifiers;
mod enchantment_specifiers;
mod land_specifiers;
mod non_specifiers;
mod permanent_specifiers;
mod permanent_subtype_specifiers;
/* Not a rule module: it declares no `rules()` of its own, it only hands out the left-hand side
 * of the "that's ..." clause so that each family's module can write the rule that produces its
 * own specifiers node. */
mod relative_clause;
mod spell_specifiers;
mod state_specifiers;
mod supertype_specifiers;
mod type_specifiers;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        affected_this_way_specifiers::rules().collect::<Vec<_>>(),
        affected_with_specifiers::rules().collect::<Vec<_>>(),
        artifact_specifiers::rules().collect::<Vec<_>>(),
        attached_to_specifiers::rules().collect::<Vec<_>>(),
        block_specifiers::rules().collect::<Vec<_>>(),
        card_specifiers::rules().collect::<Vec<_>>(),
        chosen_characteristic_specifiers::rules().collect::<Vec<_>>(),
        common_specifiers::rules().collect::<Vec<_>>(),
        controller_reference::rules().collect::<Vec<_>>(),
        counter_specifiers::rules().collect::<Vec<_>>(),
        creature_specifiers::rules().collect::<Vec<_>>(),
        enchantment_specifiers::rules().collect::<Vec<_>>(),
        land_specifiers::rules().collect::<Vec<_>>(),
        non_specifiers::rules().collect::<Vec<_>>(),
        permanent_specifiers::rules().collect::<Vec<_>>(),
        permanent_subtype_specifiers::rules().collect::<Vec<_>>(),
        spell_specifiers::rules().collect::<Vec<_>>(),
        state_specifiers::rules().collect::<Vec<_>>(),
        supertype_specifiers::rules().collect::<Vec<_>>(),
        type_specifiers::rules().collect::<Vec<_>>(),
    ]
    .into_iter()
    .flatten()
}
