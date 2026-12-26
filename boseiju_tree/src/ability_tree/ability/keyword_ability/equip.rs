use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// The equip keyword ability, "equip {3}" and "equip elf {2}" alike.
///
/// CR 702.6e lets the keyword name a quality the creature it attaches to must
/// have — "equip legendary creature {1}" attaches only to a legendary creature
/// — and that quality is written as a bare noun with no quantifier, exactly
/// like the subject of "enchant creature". Most equipment names none, so the
/// quality is optional rather than a second mandatory child.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EquipKeywordAbility {
    pub cost: crate::ability_tree::cost::Cost,
    pub quality: Option<crate::ability_tree::object::specified_object::SpecifiedPermanent>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::Node for EquipKeywordAbility {
    fn node_id(&self) -> crate::NodeKind {
        use crate::node_kind::KeywordAbilityNodeKind;
        crate::NodeKind::KeywordAbility(KeywordAbilityNodeKind::Equip)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.cost as &dyn Node);
        match self.quality.as_ref() {
            Some(quality) => children.push(quality as &dyn Node),
            None => {
                let none_node = crate::dummy_terminal::TreeNodeDummyTerminal::none_node();
                children.push(none_node as &dyn Node);
            }
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "equip:")?;
        out.push_inter_branch()?;
        write!(out, "cost:")?;
        out.push_final_branch()?;
        self.cost.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "quality:")?;
        match self.quality.as_ref() {
            Some(quality) => {
                out.push_final_branch()?;
                quality.display(out)?;
                out.pop_branch();
            }
            None => write!(out, " none")?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "equip keyword ability"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for EquipKeywordAbility {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl idris::Idris for EquipKeywordAbility {
    const COUNT: usize = 1;
    fn id(&self) -> usize {
        0
    }
    fn name_from_id(_: usize) -> &'static str {
        std::any::type_name::<Self>()
    }
}

impl Default for EquipKeywordAbility {
    fn default() -> Self {
        Self {
            cost: Default::default(),
            quality: None,
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
