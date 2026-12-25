use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// An imperative for returning an object from one zone to another.
///
/// The imperative is called "return" as it's usually how it's phrased in cards,
/// but it mostly moves the object from a zone to another.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveCard<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub card: crate::ability_tree::object::Card<Q>,
    pub from: crate::ability_tree::zone::ZoneReference,
    pub to: crate::ability_tree::zone::ZoneReference,
    /// Who controls the object once it has moved: "return it to the battlefield **under its
    /// owner's control**".
    ///
    /// Only a move onto the battlefield makes an object a permanent somebody controls
    /// [CR 110.2], and even there the text usually leaves it out, so this is an option rather
    /// than a fourth required participant. `None` is "the text did not say", not "nobody": a
    /// card returned to a hand or a library has no controller to name.
    pub controller: Option<crate::ability_tree::player::ActivePlayerReference>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> Node for MoveCard<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ChangeZoneImperative
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.card as &dyn Node);
        children.push(&self.from as &dyn Node);
        children.push(&self.to as &dyn Node);
        match self.controller.as_ref() {
            Some(controller) => children.push(controller as &dyn Node),
            None => {
                let none_node = crate::dummy_terminal::TreeNodeDummyTerminal::none_node();
                children.push(none_node as &dyn Node);
            }
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "move card:")?;
        out.push_inter_branch()?;
        write!(out, "card:")?;
        out.push_final_branch()?;
        self.card.display(out)?;
        out.pop_branch();
        out.next_inter_branch()?;
        write!(out, "from:")?;
        out.push_final_branch()?;
        self.from.display(out)?;
        out.pop_branch();
        out.next_inter_branch()?;
        write!(out, "to:")?;
        out.push_final_branch()?;
        self.to.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        match self.controller.as_ref() {
            Some(controller) => {
                write!(out, "under the control of:")?;
                out.push_final_branch()?;
                controller.display(out)?;
                out.pop_branch();
            }
            None => write!(out, "under the control of: none")?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "move card between zones"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for MoveCard<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for MoveCard<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
    Q: Default,
{
    fn default() -> Self {
        Self {
            card: Default::default(),
            from: Default::default(),
            to: Default::default(),
            controller: None,
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

pub type MoveCardActive = MoveCard<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type MoveCardPassive = MoveCard<crate::ability_tree::quantifier::PassiveQuantifier>;
