/// "`<statement>`, where X is `<number>`" — a sentence that says what the X it used stands for
/// [CR 107.3].
///
/// The statement sibling of [`crate::ability_tree::ability::x_defined::XDefinedAbility`], and the
/// one the corpus needs whenever the ability does not end on the clause: "reveal the top X cards
/// of your library, where X is the number of creature cards in your graveyard. Put the rest on
/// the bottom of your library in a random order." (Hatchery Spider) writes it on the first of
/// three sentences, and "Domain — Whenever this creature deals combat damage to a player, reveal
/// the top X cards of your library, where X is the number of basic land types among lands you
/// control." (Sphinx of Clear Skies) writes it inside the ability an ability word labels, where
/// nothing above the statement is a bare written ability any more.
///
/// The two nodes are deliberately not one. A static ability carries a continuous effect and no
/// statement at all, so "~ gets -X/-X, where X is your life total." can only merge at the ability
/// level; a sentence in the middle of a spell ability can only merge here. See `D-235`.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[derive(boseiju_derive::Node)]
#[node(tag = "statement", label = "x defined statement:")]
pub struct XDefinedStatement {
    #[node(label = "statement")]
    pub statement: Box<crate::ability_tree::statement::Statement>,
    #[node(label = "where x is")]
    pub definition: crate::ability_tree::number::XDefinition,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}
