mod specifiers_spell;
mod specifiers_spell_specifiers;
mod spell;

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        specifiers_spell::rules().collect::<Vec<_>>(),
        specifiers_spell_specifiers::rules().collect::<Vec<_>>(),
        spell::rules().collect::<Vec<_>>(),
    ]
    .into_iter()
    .flatten()
}
