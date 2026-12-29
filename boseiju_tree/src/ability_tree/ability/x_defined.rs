/// "`<ability>`, where X is `<number>`" — an ability that says in its own text what the X it
/// used stands for [CR 107.3].
///
/// "~ gets -X/-X, where X is your life total." (Death's Shadow), "{T}: Add X mana of any one
/// color, where X is ~'s power." (Sanctum Weaver), "When this creature enters, scry X, where X is
/// its power." (Spotter Thopter): the clause is a trailing apposition on the whole ability and
/// never a sentence of its own, which is why it wraps the ability rather than sitting beside it
/// in a list.
///
/// The X the ability's own text used is read as [`crate::ability_tree::number::XDefinition`]'s
/// `FromCost` variant, because a bare "X" is built long before this clause is seen and a
/// reduction cannot reach back into a finished subtree to refill it. The definition this node
/// carries is therefore where the value actually comes from, and it overrides the cost reading
/// of every X inside `ability`. See `D-234`.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[derive(boseiju_derive::Node)]
#[node(tag = "ability", label = "x defined ability:")]
pub struct XDefinedAbility {
    #[node(label = "ability")]
    pub ability: super::WrittenAbility,
    #[node(label = "where x is")]
    pub definition: crate::ability_tree::number::XDefinition,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}
