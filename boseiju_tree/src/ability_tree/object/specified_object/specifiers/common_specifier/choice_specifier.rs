/// A specifier naming the player who picks the object out: "each player sacrifices a creature
/// **of their choice**", "target player sacrifices an enchantment **of their choice**", "put a
/// +1/+1 counter on a creature **of your choice**".
///
/// Unlike every other specifier this one does not narrow the set the noun phrase denotes -- a
/// creature of their choice is any creature -- it says whose choice the passive quantifier in
/// front of the noun stands for. It is a specifier all the same because that is where the oracle
/// text puts it: it sits in the specifier list with the rest ("a creature of their choice with
/// flying", Clip Wings), it conjoins with them ("a creature or enchantment of their choice", Mire
/// in Misery), and the alternative -- a child on every deed whose object is chosen -- would have
/// to be added to each of them separately and could not be written after the noun.
///
/// The chooser is usually the subject of the clause, written as the anaphoric "their", and is
/// then the same player the deed already names; "of an opponent's choice" is the wording that
/// makes it worth recording.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "choice specifier", label = "choice specifier")]
pub struct ChoiceSpecifier {
    #[node(label = "chooser")]
    pub chooser: crate::ability_tree::player::PassivePlayerReference,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for ChoiceSpecifier {
    fn default() -> Self {
        Self {
            chooser: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
