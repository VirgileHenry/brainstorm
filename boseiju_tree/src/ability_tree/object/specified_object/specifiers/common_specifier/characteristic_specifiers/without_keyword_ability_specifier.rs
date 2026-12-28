/// An object picked out by a keyword ability it does **not** have.
///
/// "Destroy target creature without flying.", "creatures without first strike assign combat
/// damage...", "creature without flanking". This is the negation of
/// [`super::KeywordAbilitySpecifier`], and it has to be its own node rather than a flag on that
/// one: the specifier enums render through their child, so a `Without` variant holding the
/// positive node would print exactly like the positive reading.
///
/// It is not a [`crate::ability_tree::object::specified_object::NonSpecifier`] either -- that
/// reads the "non" of "noncreature", a card *type* negated inside the word, while "without
/// flying" is an ability the object happens to lack.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
/* The derive writes the colon after a struct's label itself, so the label does not carry one. */
#[node(tag = "specifier", label = "without keyword ability specifier")]
pub struct WithoutKeywordAbilitySpecifier {
    pub keyword_ability: Box<crate::ability_tree::ability::KeywordAbility>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for WithoutKeywordAbilitySpecifier {
    fn default() -> Self {
        Self {
            keyword_ability: Box::new(Default::default()),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
