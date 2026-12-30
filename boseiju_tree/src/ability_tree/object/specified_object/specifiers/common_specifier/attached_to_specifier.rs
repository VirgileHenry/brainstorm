/// An attachment written after the noun it restricts, naming the object it is attached to: the
/// "attached to a creature" of "destroy target Aura attached to a creature", the "attached to it"
/// of "destroy all Equipment attached to it".
///
/// This is the postnominal counterpart of the prenominal "enchanted creature" / "equipped
/// creature" the lexer reads as one word, and a node of its own because the two look at the
/// relation from opposite ends: "enchanted creature" names the *host*, while this one is written
/// on the Aura or Equipment and names the host it hangs from [CR 301.5c, CR 303.4].
///
/// The host is an active permanent rather than a passive one because that is how the corpus
/// writes it -- "a creature", "it", "that creature", "target creature", "a creature you control"
/// are all active references, and the host is the thing the sentence picks out second, not the
/// thing it is about.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
#[derive(boseiju_derive::Node)]
#[node(tag = "object specifier", label = "attached to")]
pub struct AttachedToSpecifier {
    /// The permanent the specified object is attached to.
    ///
    /// Boxed because a permanent reference carries its own specifiers, so this closes a cycle
    /// through [`crate::ability_tree::object::specified_object::SpecifiedPermanent`].
    pub host: Box<crate::ability_tree::object::ActivePermanent>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}
