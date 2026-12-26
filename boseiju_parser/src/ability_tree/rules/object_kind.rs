mod artifact_kind;
mod card_kind;
mod creature_kind;
mod damage_receiver_kind;
mod enchantment_kind;
mod land_kind;
mod permanent_kind;
mod planeswalker_kind;
mod spell_kind;

/// The card types that are not permanent types [CR 205.2a].
///
/// Every other card type names a permanent, and the kind enums reach it through their
/// `Permanent` variant and the specified-object family behind it. These two have no such family,
/// so the rules in `card_kind` and `spell_kind` are generated over this list instead. They are
/// shared because the same two words build a card kind and a spell kind: "target instant or
/// sorcery card" and "whenever you cast an instant or sorcery spell".
fn non_permanent_card_types() -> [boseiju_lexer::terminal::CardType; 2] {
    [mtg_data::CardType::Instant, mtg_data::CardType::Sorcery].map(|card_type| boseiju_lexer::terminal::CardType {
        card_type,
        #[cfg(feature = "spanned_tree")]
        span: Default::default(),
    })
}

pub fn rules() -> impl Iterator<Item = crate::ability_tree::rules::ParserRule> {
    [
        artifact_kind::rules().collect::<Vec<_>>(),
        card_kind::rules().collect::<Vec<_>>(),
        creature_kind::rules().collect::<Vec<_>>(),
        damage_receiver_kind::rules().collect::<Vec<_>>(),
        enchantment_kind::rules().collect::<Vec<_>>(),
        land_kind::rules().collect::<Vec<_>>(),
        permanent_kind::rules().collect::<Vec<_>>(),
        planeswalker_kind::rules().collect::<Vec<_>>(),
        spell_kind::rules().collect::<Vec<_>>(),
    ]
    .into_iter()
    .flatten()
}
