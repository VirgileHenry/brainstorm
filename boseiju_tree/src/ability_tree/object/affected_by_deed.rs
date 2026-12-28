use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// The anaphor that names an object by the deed that was just performed on it, as in
/// "you gain life equal to the sacrificed creature's toughness" or "you may play the exiled card".
///
/// Like [`crate::ability_tree::object::PreviouslyMentionned`] it points back at an object an
/// earlier clause of the same ability introduced, and it names no count of its own: the count
/// belongs to the antecedent.
///
/// What it adds over the plain "that creature" is *which* clause it points back through, which is
/// how the text tells two antecedents apart in "{1}{r}, sacrifice a goblin creature: this creature
/// deals damage equal to the sacrificed creature's power to any target", where "that creature"
/// would be read as the one the ability is on.
///
/// The noun the anaphor is written on ("creature", "card", "permanent") is recorded by the object
/// family this node sits in, exactly as it is for
/// [`crate::ability_tree::object::PreviouslyMentionned`].
///
/// English also writes the same anaphor *after* the noun, as "a creature destroyed this way" or
/// "each card exiled this way", and there the words restrict a noun phrase that keeps its own
/// count and its own other specifiers rather than replacing it. That reading is this node sitting
/// in a specifier enum -- `CreatureSpecifier::AffectedThisWay` and its siblings -- which says the
/// same thing about the same deed in the grammatical position English put it in (D-180).
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AffectedByDeed {
    /// The deed the referent was the object of: `Sacrifice` for "the sacrificed creature",
    /// `Exile` for "the exiled card", `Mill` for "the milled cards".
    pub deed: mtg_data::KeywordAction,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for AffectedByDeed {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::AffectedByDeed
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        arrayvec::ArrayVec::new()
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "affected by {}", self.deed)
    }

    fn node_tag(&self) -> &'static str {
        "affected by deed"
    }

    fn node_description(&self) -> String {
        format!("the object the ability just performed {} on.", self.deed)
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for AffectedByDeed {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for AffectedByDeed {
    /// `mtg_data::KeywordAction` has no `Default` of its own and `mtg_data` is generated, so the
    /// placeholder is picked here. It is only ever read by the parser's rule-id machinery, which
    /// keys a rule on the `ParserNode` variant and never on this payload.
    fn default() -> Self {
        Self {
            deed: mtg_data::KeywordAction::Exile,
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
