use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;
use crate::ability_tree::ability::WrittenAbility;

/// A Saga's chapter ability.
///
/// From the comprehensive rules [CR 714.2b]: a chapter ability is a triggered
/// ability that triggers when lore counters are put on the Saga, written as the
/// chapter numbers it triggers on, a long dash, and the effect.
///
/// The chapter numbers are what this node adds over the ability underneath it:
/// "I — Destroy target creature." and "I, II, III — Mill three cards." say the
/// same effect at a different point in the story. The effect itself is whatever
/// the text wrote, which is why this holds a [`WrittenAbility`] — most chapters
/// are a spell ability, but "III — Historic spells you cast this turn cost {2}
/// less to cast." is a static one.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[derive(boseiju_derive::Node)]
#[node(tag = "ability", label = "saga chapter ability")]
pub struct SagaChapterAbility {
    #[node(label = "triggered on")]
    pub chapters: SagaChapters,
    #[node(label = "effect")]
    pub ability: WrittenAbility,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

/// The chapter numbers a chapter ability triggers on: "I", "I, II", "I, II, III".
///
/// A repeated child is the one node shape `#[derive(Node)]` does not cover -- a
/// `HeapArrayVec` is not itself a `Node` -- so this is written out like
/// [`crate::ability_tree::imperative_list::ImperativeList`], which is the same
/// shape for the same reason.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SagaChapters {
    pub chapters: crate::HeapArrayVec<boseiju_lexer::terminal::SagaChapterNumber, MAX_CHILDREN_PER_NODE>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for SagaChapters {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::SagaChapters
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        for chapter in self.chapters.iter() {
            children.push(chapter as &dyn Node);
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "saga chapters:")?;
        for (i, chapter) in self.chapters.iter().enumerate() {
            if i == self.chapters.len() - 1 {
                out.push_final_branch()?;
            } else {
                out.push_inter_branch()?;
            }
            chapter.display(out)?;
            out.pop_branch();
        }
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "saga chapters"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for SagaChapters {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for SagaChapters {
    fn default() -> Self {
        Self {
            chapters: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
