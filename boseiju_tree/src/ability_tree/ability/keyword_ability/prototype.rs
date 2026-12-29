use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
/// "Prototype {2}{G}{G} — 3/3": the alternative cost *and* the alternative size.
///
/// Every printing of prototype writes both halves [CR 702.160a], and the size is not a
/// consequence of the cost: the cost is what the spell may be cast for and the p/t is what the
/// permanent is then printed as. So the node carries both. See `D-201`.
pub struct PrototypeKeywordAbility {
    pub cost: crate::ability_tree::cost::Cost,
    pub power_toughness: crate::ability_tree::power_toughness::PowerToughness,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for PrototypeKeywordAbility {
    fn node_id(&self) -> crate::NodeKind {
        use crate::node_kind::KeywordAbilityNodeKind;
        crate::NodeKind::KeywordAbility(KeywordAbilityNodeKind::Prototype)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.cost as &dyn Node);
        children.push(&self.power_toughness as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "prototype")?;
        out.push_inter_branch()?;
        write!(out, "cost: ")?;
        self.cost.display(out)?;
        out.next_final_branch()?;
        self.power_toughness.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "prototype keyword ability"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for PrototypeKeywordAbility {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl idris::Idris for PrototypeKeywordAbility {
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        std::any::type_name::<Self>()
    }
}

impl Default for PrototypeKeywordAbility {
    fn default() -> Self {
        Self {
            cost: Default::default(),
            power_toughness: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
