use crate::Node;

/// A count of objects taken out of a set another sentence named: "look at the top three cards of
/// your library. put **one of them** into your hand and the rest into your graveyard."
///
/// The partitive says two things and this node holds both: how many objects are taken
/// (`amount`, so "one of them", "two of those cards", "up to two of them" and "any number of
/// them" are the same shape read with four numbers) and the set they come out of (`objects`,
/// which is itself a reference -- almost always an anaphor, and nothing here assumes that).
///
/// It is the complement of [`super::TheRest`], which names the other part of the same set, and it
/// is not [`super::OneAmong`]: that one is a *disjunction of references* ("target creature or
/// target land"), where this is one reference with a count read off a set.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "object", label = "some of")]
pub struct SomeOf<T: Node> {
    #[node(label = "number of objects")]
    pub amount: crate::ability_tree::number::Number,
    #[node(label = "objects")]
    pub objects: Box<T>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<T: Node + Default> Default for SomeOf<T> {
    fn default() -> Self {
        Self {
            amount: Default::default(),
            objects: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
