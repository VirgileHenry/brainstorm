use crate::Node;

/// An object picked out of a set another clause named, described rather than counted: "look at the
/// top four cards of your library. you may reveal **a creature card from among them** and put it
/// into your hand." (Foul Emissary, Glint-Nest Crane, Commune with Nature).
///
/// The phrase says two things and this node holds both: what is picked (`selected`, a whole
/// reference, so the quantifier it carries -- "a creature card", "any number of artifact cards",
/// "a land card" -- comes along for free) and the set it is picked out of (`among`, itself a
/// reference, almost always an anaphor and nothing here assumes that).
///
/// It is the described reading of [`super::SomeOf`], which is the same relation keyed on a count
/// ("one of them") rather than on a description, and the two are deliberately separate nodes: the
/// count and the description are not interchangeable, and a reader of the tree would have no way
/// to tell which the sentence wrote if they shared one.
///
/// The two halves need not belong to the same family, which is why `A` is a second parameter
/// defaulting to `T`: "you may cast **an instant or sorcery spell from among them**" (Mindclaw
/// Shaman, Etali Primal Storm, Apex of Power) picks a *spell* out of a set of *cards*, and the
/// phrase is otherwise the same one. Every same-family use spells `FromAmong<Self>` as before.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "object", label = "from among")]
pub struct FromAmong<T: Node, A: Node = T> {
    #[node(label = "selected")]
    pub selected: Box<T>,
    #[node(label = "among")]
    pub among: Box<A>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<T: Node + Default, A: Node + Default> Default for FromAmong<T, A> {
    fn default() -> Self {
        Self {
            selected: Default::default(),
            among: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
