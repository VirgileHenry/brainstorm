/// A condition that is met when a card is in a given zone, written as the copular
/// "<card> is in <zone>".
///
/// For example "if this card is in your graveyard, you may cast it" (the flashback-like
/// graveyard cards), "as long as this card is in your graveyard, each Human creature you
/// control enters with an additional +1/+1 counter on it" (Dearly Departed) and "this creature
/// has haste as long as a Warrior card is in your graveyard" (Vengeful Firebrand).
///
/// Kept apart from [`super::ConditionCardExists`], which reads the existential "there is
/// <card>" and gets its place from the *zone specifier* on the card reference itself ("if
/// there are seven or more cards in your graveyard"). The difference is what the sentence
/// names: the existential asks whether any card in a zone matches a description, this one
/// takes a card the text already has in hand -- almost always "this card" -- and asks where it
/// is. Folding this wording into the existential would have made "a Warrior card is in your
/// graveyard" and "there is a Warrior card in your graveyard" one tree, which is right, but
/// "this card is in your graveyard" and "there is this card in your graveyard" one tree too,
/// which is not a sentence.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "condition", label = "card is in zone")]
#[derive(Default)]
pub struct ConditionCardIsInZone {
    pub card: crate::ability_tree::object::PassiveCard,
    pub zone: crate::ability_tree::zone::ZoneReference,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}
