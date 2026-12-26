use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A keyword ability parameterised by a number *and* a cost, written with a long
/// dash between them: "awaken 3—{4}{U}{U}", "impending 4—{1}{U}{U}".
///
/// It is the two-parameter sibling of [`super::NumericKeywordAbility`] and
/// [`super::CostKeywordAbility`], and keeps the keyword itself as data for the
/// same reason they do: every keyword of this shape reads identically, so one
/// node serves them all rather than one node type per keyword.
///
/// The number and the cost mean something different for each keyword — awaken's
/// number counts the +1/+1 counters the land gets, impending's counts the time
/// counters the permanent enters with — but neither reading is written on the
/// card, so the node records what the text says and no more.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumericCostKeywordAbility {
    pub keyword_ability: boseiju_lexer::terminal::StandaloneKeywordAbility,
    pub amount: crate::ability_tree::number::Number,
    pub cost: crate::ability_tree::cost::Cost,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for NumericCostKeywordAbility {
    fn node_id(&self) -> crate::NodeKind {
        use crate::node_kind::KeywordAbilityNodeKind;
        crate::NodeKind::KeywordAbility(KeywordAbilityNodeKind::NumericCost)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        let keyword_id = crate::NodeKind::ExpandedKeywordAbility(self.keyword_ability.clone());
        let keyword = crate::dummy_terminal::TreeNodeDummyTerminal::new(keyword_id);
        children.push(keyword as &dyn Node);
        children.push(&self.amount as &dyn Node);
        children.push(&self.cost as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "{} ", self.keyword_ability)?;
        self.amount.display(out)?;
        out.push_final_branch()?;
        write!(out, "cost:")?;
        out.push_final_branch()?;
        self.cost.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "numeric cost keyword ability"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for NumericCostKeywordAbility {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl idris::Idris for NumericCostKeywordAbility {
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        std::any::type_name::<Self>()
    }
}

impl Default for NumericCostKeywordAbility {
    fn default() -> Self {
        Self {
            keyword_ability: boseiju_lexer::terminal::StandaloneKeywordAbility::Awaken,
            amount: Default::default(),
            cost: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
