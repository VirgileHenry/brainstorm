mod characteristic_defining;
mod creature_get_p_t;
mod creature_get_p_t_and_has_ab;
mod creature_has_ab;
mod object_set_colors;
mod object_set_land_type;

/// Collects the abilities an object is given by one clause into one ability tree.
///
/// "has flying and vigilance" grants both abilities as a single effect, so the
/// whole list goes into one `GainAbility` modification rather than one per
/// ability. Shared by the rules that end in an ability list.
fn gained_ability_tree(abilities: &[&boseiju_tree::ability_tree::ability::Ability]) -> boseiju_tree::AbilityTree {
    boseiju_tree::AbilityTree {
        abilities: abilities.iter().map(|ability| (*ability).clone()).collect(),
        #[cfg(feature = "spanned_tree")]
        span: {
            use boseiju_span::Spanned;

            abilities
                .iter()
                .map(|ability| ability.span())
                .reduce(|span, next| span.merge(&next))
                .unwrap_or_default()
        },
    }
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        characteristic_defining::rules().collect::<Vec<_>>(),
        creature_get_p_t::rules().collect::<Vec<_>>(),
        creature_get_p_t_and_has_ab::rules().collect::<Vec<_>>(),
        creature_has_ab::rules().collect::<Vec<_>>(),
        object_set_colors::rules().collect::<Vec<_>>(),
        object_set_land_type::rules().collect::<Vec<_>>(),
    ]
    .into_iter()
    .flatten()
}
