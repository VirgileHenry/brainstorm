mod descend;

pub use descend::DescendAbilityWord;

use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// This is basically a 1-1 copy of the [`mtg_data::AbilityWord`],
/// expect all ability word requiring additional text also have this text.
///
/// For instance, "Descend" on its own isn't truly a word ability: It's "descend 4".
#[derive(idris_derive::Idris)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "ability word", label = "ability word:", kind = ExpandedAbilityWordIdMarker)]
pub enum ExpandedAbilityWord {
    Descend(DescendAbilityWord),
    Standalone(StandaloneAbilityWord),
}

impl Default for ExpandedAbilityWord {
    fn default() -> Self {
        Self::Standalone(Default::default())
    }
}

/// Wrapper around the mtg type for the standalone ability word.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandaloneAbilityWord {
    pub ability_word: boseiju_lexer::terminal::StandaloneAbilityWord,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for StandaloneAbilityWord {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ExpandedAbilityWord(self.ability_word.clone())
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        let child_id = crate::NodeKind::ExpandedAbilityWord(self.ability_word.clone());
        let child = crate::dummy_terminal::TreeNodeDummyTerminal::new(child_id);
        children.push(child as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "standalone: {}", self.ability_word)
    }

    fn node_tag(&self) -> &'static str {
        "standalone ability word"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for StandaloneAbilityWord {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl idris::Idris for StandaloneAbilityWord {
    /* `id()` indexes `StandaloneAbilityWord`, so `COUNT` and `name_from_id` are its too (D-200). */
    const COUNT: usize = boseiju_lexer::terminal::StandaloneAbilityWord::COUNT;
    fn id(&self) -> usize {
        self.ability_word.id()
    }
    fn name_from_id(id: usize) -> &'static str {
        boseiju_lexer::terminal::StandaloneAbilityWord::name_from_id(id)
    }
}

impl Default for StandaloneAbilityWord {
    fn default() -> Self {
        Self {
            ability_word: boseiju_lexer::terminal::StandaloneAbilityWord::Landfall,
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
