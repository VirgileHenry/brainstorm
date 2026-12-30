/// A block written after the noun it restricts, naming the creature on the other side of it:
/// the "blocking it" of "destroy target creature blocking it".
///
/// This is the postnominal counterpart of
/// [`super::CreatureStateSpecifier`]'s "blocking creature", and a node of its own because the two
/// say different things: the bare state word says only that the creature is blocking something,
/// while this one names what it is blocking, which is the restriction the sentence is actually
/// making [CR 509.1].
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
#[derive(boseiju_derive::Node)]
#[node(tag = "creature specifier", label = "blocking")]
pub struct BlockingSpecifier {
    /// The creature the specified creature is blocking.
    ///
    /// Boxed because a creature reference carries its own specifiers, so this closes a cycle
    /// through [`super::super::SpecifiedCreature`].
    pub blocked: Box<crate::ability_tree::object::ActiveCreature>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

/// The other side of [`BlockingSpecifier`]: the "blocked by this creature" of "creatures blocked
/// by this creature".
///
/// Two nodes rather than one carrying a direction, because the direction is the whole content of
/// the specifier and a tree that renders both alike would say nothing: "creature blocking it" and
/// "creature blocked by it" pick out opposite halves of the same combat.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
#[derive(boseiju_derive::Node)]
#[node(tag = "creature specifier", label = "blocked by")]
pub struct BlockedBySpecifier {
    /// The creature blocking the specified creature.
    pub blocker: Box<crate::ability_tree::object::ActiveCreature>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}
