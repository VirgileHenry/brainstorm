use crate::Node;

/// The cards an object's own ability did a deed to, as in "you may cast spells from among **cards
/// exiled with this artifact**" (Forger's Foundry, Idol of Endurance, Rod of Absorption), "return
/// **a card exiled with this creature** to its owner's hand" (Bane Alley Broker), "this creature
/// has all activated abilities of **all creature cards exiled with it**" (Dark Impostor, Myr
/// Welder, Patchwork Crawler).
///
/// Magic's templating writes "exiled with `<object>`" for the cards a particular permanent's
/// ability exiled and which that permanent keeps track of, so the phrase names two things and this
/// node holds both: the `deed` that was done, and the `source` whose ability did it.
///
/// It is the sibling of [`super::AffectedByDeed`], which names the same relation when the doer is
/// the ability currently resolving -- "cards exiled this way" -- and so needs no object at all.
/// The two are separate nodes rather than one with an optional object because they point at
/// different things: "this way" points back inside the ability being read, while "with this
/// artifact" points at a pile that outlives it and that any ability of the named object may have
/// filled (D-228).
///
/// Like its sibling it sits in a specifier enum rather than replacing a noun phrase: the words come
/// after the noun and leave the count and the other specifiers alone -- "all creature cards exiled
/// with it" keeps both.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "card specifier", custom_display)]
pub struct AffectedByDeedWith {
    /// The deed the referent was the object of: `Exile` for "cards exiled with this artifact".
    #[node(skip)]
    pub deed: mtg_data::KeywordAction,
    /// The object whose ability did it.
    ///
    /// Pinned to the active quantifier family the way
    /// [`crate::ability_tree::player::ObjectController`] is: every wording the corpus writes here
    /// is a self-reference ("this artifact", "this creature", "~", "it") and the active family is
    /// the one all of them reduce into.
    #[node(label = "with")]
    pub source: Box<super::ActivePermanent>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl AffectedByDeedWith {
    /// The label names the deed, the way [`super::AffectedByDeed`]'s does, so the derive's
    /// field-by-field display is forwarded here instead: a label built from the payload is the one
    /// thing it cannot generate.
    fn display_node(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "affected by {} with:", self.deed)?;
        out.push_final_branch()?;
        self.source.display(out)?;
        out.pop_branch();
        Ok(())
    }
}

impl Default for AffectedByDeedWith {
    /// `mtg_data::KeywordAction` has no `Default` of its own and `mtg_data` is generated, so the
    /// placeholder is picked here, exactly as [`super::AffectedByDeed`] does. It is only ever read
    /// by the parser's rule-id machinery, which keys a rule on the `ParserNode` variant and never
    /// on this payload.
    fn default() -> Self {
        Self {
            deed: mtg_data::KeywordAction::Exile,
            source: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
