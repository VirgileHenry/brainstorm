/// "the greatest power among creatures you control" — one end of the range a numeric
/// characteristic takes over a set of permanents.
///
/// The third sibling of the game state numbers that read a characteristic: `NumberOfPermanents`
/// asks how many objects match a reference and [`super::ObjectCharacteristicValue`] reads the
/// amount off one named object, while this one reads it off every object matching a reference and
/// keeps the extreme [CR 107.3].
///
/// The reference is the *active* one for the same reason the counting phrase takes it: the bare
/// plural "creatures you control" after "among" is the implicit-"all" active quantifier, and it
/// is what carries "creatures they control", "creatures on the battlefield", "other creatures you
/// control" and "tapped creatures your opponents control" without a rule each.
///
/// What it does not carry is the set written as cards ("the greatest mana value among cards in
/// your graveyard") or as players ("the highest life total among all players"), which are not
/// permanents [CR 110.1, CR 109.1] and want a sibling each, in the way `NumberOfCards` and
/// `NumberOfActivePlayers` sit beside `NumberOfActivePermanents`. See `D-236`.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[derive(boseiju_derive::Node)]
#[node(tag = "number", label = "extreme characteristic among permanents:")]
pub struct ExtremeCharacteristicAmong {
    pub extremum: super::Extremum,
    pub characteristic: super::ObjectCharacteristicKind,
    #[node(label = "among")]
    pub permanent: crate::ability_tree::object::ActivePermanent,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}
