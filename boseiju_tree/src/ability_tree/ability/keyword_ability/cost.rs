use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A keyword ability whose whole parameter is a cost, e.g. "madness {1}{r}",
/// "overload {1}{r}", "squad {3}".
///
/// Those keywords are all the same shape — the keyword, then a cost — so
/// rather than one node type per keyword this node keeps the keyword itself as
/// data, exactly like [`super::StandaloneKeywordAbility`] does for the
/// parameterless keywords and [`super::NumericKeywordAbility`] does for the
/// ones parameterised by an amount.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostKeywordAbility {
    pub keyword_ability: boseiju_lexer::terminal::StandaloneKeywordAbility,
    pub cost: crate::ability_tree::cost::Cost,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for CostKeywordAbility {
    fn node_id(&self) -> crate::NodeKind {
        use crate::node_kind::KeywordAbilityNodeKind;
        crate::NodeKind::KeywordAbility(KeywordAbilityNodeKind::Cost)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        let keyword_id = crate::NodeKind::ExpandedKeywordAbility(self.keyword_ability.clone());
        let keyword = crate::dummy_terminal::TreeNodeDummyTerminal::new(keyword_id);
        children.push(keyword as &dyn Node);
        children.push(&self.cost as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "{} ", self.keyword_ability)?;
        self.cost.display(out)?;
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "cost keyword ability"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for CostKeywordAbility {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl idris::Idris for CostKeywordAbility {
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        std::any::type_name::<Self>()
    }
}

impl Default for CostKeywordAbility {
    fn default() -> Self {
        Self {
            keyword_ability: boseiju_lexer::terminal::StandaloneKeywordAbility::Madness,
            cost: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
