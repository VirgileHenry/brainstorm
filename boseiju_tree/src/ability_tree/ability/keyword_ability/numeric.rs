use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A keyword ability whose whole parameter is a number, e.g. "modular 2",
/// "dredge 3", "soulshift 4".
///
/// Those keywords are all the same shape — the keyword, then an amount — so
/// rather than one node type per keyword this node keeps the keyword itself as
/// data, exactly like [`super::StandaloneKeywordAbility`] does for the
/// parameterless keywords.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumericKeywordAbility {
    pub keyword_ability: boseiju_lexer::terminal::StandaloneKeywordAbility,
    pub amount: crate::ability_tree::number::Number,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for NumericKeywordAbility {
    fn node_id(&self) -> crate::NodeKind {
        use crate::node_kind::KeywordAbilityNodeKind;
        crate::NodeKind::KeywordAbility(KeywordAbilityNodeKind::Numeric)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        let keyword_id = crate::NodeKind::ExpandedKeywordAbility(self.keyword_ability.clone());
        let keyword = crate::dummy_terminal::TreeNodeDummyTerminal::new(keyword_id);
        children.push(keyword as &dyn Node);
        children.push(&self.amount as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "{} ", self.keyword_ability)?;
        self.amount.display(out)?;
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "numeric keyword ability"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for NumericKeywordAbility {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl idris::Idris for NumericKeywordAbility {
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        std::any::type_name::<Self>()
    }
}

impl Default for NumericKeywordAbility {
    fn default() -> Self {
        Self {
            keyword_ability: boseiju_lexer::terminal::StandaloneKeywordAbility::Modular,
            amount: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
