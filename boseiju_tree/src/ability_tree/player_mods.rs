/// A continuous effect that grants abilities to a player.
///
/// The player-subject sibling of
/// [`crate::ability_tree::object_mods::ObjectModsEffect`]. A player is not an
/// object, so no widening of `ObjectModsEffect::object` reaches "you have
/// shroud." -- and the modifications an object can take (power and toughness,
/// colour, types) are not modifications a player can take either, so the only
/// one of them a player shares, gaining an ability, is the whole of this node.
///
/// A player having an ability is CR 113.3d and CR 702.11b: "you have shroud.",
/// "you have hexproof." and "you have protection from <quality>" are the
/// keyword abilities the rules grant a player.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "modify player effect", label = "player gains abilities effect")]
pub struct PlayerGainsAbilitiesEffect {
    pub player: crate::ability_tree::player::ActivePlayerReference,
    #[node(label = "gained abilities")]
    pub abilities: crate::AbilityTree,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for PlayerGainsAbilitiesEffect {
    fn default() -> Self {
        Self {
            player: Default::default(),
            abilities: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
