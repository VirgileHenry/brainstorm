use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// The layout of a Level Up creature, "leveler" layout.
///
/// A leveler [CR 711] is a single faced card: its mana cost, type line and Oracle
/// text sit in the same fields a normal card's do, and what the frame adds is the
/// level symbols printed down its text box, which are abilities and so live in the
/// ability tree as [`crate::ability_tree::ability::Ability::LevelBand`]. See
/// `D-208`.
#[derive(Debug, Clone)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Default)]
pub struct LevelerLayout {
    pub mana_cost: Option<crate::ability_tree::mana_cost::ManaCost>,
    pub card_type: crate::ability_tree::type_line::TypeLine,
    pub abilities: crate::AbilityTree,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl crate::card::layout::LayoutImpl for LevelerLayout {
    fn card_types(&self) -> crate::ability_tree::type_line::SimplifiedCardTypes {
        (&self.card_type).into()
    }

    fn mana_value(&self) -> usize {
        self.mana_cost.as_ref().map(|cost| cost.mana_value()).unwrap_or(0)
    }
}

impl Node for LevelerLayout {
    fn node_id(&self) -> crate::NodeKind {
        use crate::node_kind::LayoutNodeKind;
        crate::NodeKind::Layout(LayoutNodeKind::Leveler)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        use crate::dummy_terminal::TreeNodeDummyTerminal;
        let mut children = arrayvec::ArrayVec::<&dyn Node, _>::new();

        /* The same six child slots every layout fills, in the order
         * `NormalLayout::children` documents. */
        match self.mana_cost.as_ref() {
            Some(child) => children.push(child as &dyn Node),
            None => children.push(TreeNodeDummyTerminal::none_node() as &dyn Node),
        }
        children.push(TreeNodeDummyTerminal::empty_node() as &dyn Node);

        children.push(&self.card_type as &dyn Node);
        children.push(TreeNodeDummyTerminal::empty_node() as &dyn Node);

        children.push(&self.abilities as &dyn Node);
        children.push(TreeNodeDummyTerminal::empty_node() as &dyn Node);

        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "leveler layout")?;
        out.push_inter_branch()?;
        match self.mana_cost.as_ref() {
            Some(mana_cost) => mana_cost.display(out)?,
            None => write!(out, "no mana cost")?,
        }
        out.next_inter_branch()?;
        self.card_type.display(out)?;
        out.next_final_branch()?;
        self.abilities.display(out)?;
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "leveler layout"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for LevelerLayout {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}
