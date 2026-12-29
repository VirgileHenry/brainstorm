use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;
use crate::node_kind::LayoutNodeKind;

/// The layout of a single faced card printed in a frame other than the plain one.
///
/// A Saga, a Class, a Case, a leveler, a mutating creature and a prototype card all
/// have exactly the fields a normal card has -- one `mana_cost`, one `type_line` and
/// one `oracle_text` -- and what their frame adds is said in the Oracle text and read
/// by the ability tree: a Saga's chapters, a leveler's bands [CR 711], a Class's
/// levels. So the parsed shape is the same for all of them, and the frame itself is
/// the only thing that tells them apart; it is kept here so the node answers with the
/// kind of layout it really is rather than a shared placeholder. See `D-208`.
///
/// The multi faced layouts are not this node: they keep their text in `card_faces`
/// rather than in `oracle_text` and have more than one of each of these fields.
#[derive(Debug, Clone)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct SingleFacedLayout {
    pub frame: LayoutNodeKind,
    pub mana_cost: Option<crate::ability_tree::mana_cost::ManaCost>,
    pub card_type: crate::ability_tree::type_line::TypeLine,
    pub abilities: crate::AbilityTree,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for SingleFacedLayout {
    fn default() -> Self {
        Self {
            frame: LayoutNodeKind::Normal,
            mana_cost: Default::default(),
            card_type: Default::default(),
            abilities: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

impl crate::card::layout::LayoutImpl for SingleFacedLayout {
    fn card_types(&self) -> crate::ability_tree::type_line::SimplifiedCardTypes {
        (&self.card_type).into()
    }

    fn mana_value(&self) -> usize {
        self.mana_cost.as_ref().map(|cost| cost.mana_value()).unwrap_or(0)
    }
}

impl Node for SingleFacedLayout {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::Layout(self.frame)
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
        write!(out, "{} layout", self.frame_name())?;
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
        "single faced layout"
    }
}

impl SingleFacedLayout {
    /// The frame this card was printed in, as the word Oracle data names it.
    fn frame_name(&self) -> &'static str {
        match self.frame {
            LayoutNodeKind::Saga => "saga",
            LayoutNodeKind::Leveler => "leveler",
            LayoutNodeKind::Class => "class",
            LayoutNodeKind::Case => "case",
            LayoutNodeKind::Mutate => "mutate",
            LayoutNodeKind::Prototype => "prototype",
            _ => "single faced",
        }
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for SingleFacedLayout {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}
