use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Deed for a creature blocking.
///
/// It is the mirror of [`crate::ability_tree::deed::attack::Attack`]'s creature
/// branch, with one addition: blocking names a second creature when the text says
/// which attacker is blocked, as in "whenever this creature blocks a creature".
/// Only a creature ever blocks, so there is no player branch to mirror.
///
/// The creature that is blocked is always a passive one: it is described, never
/// acted upon, even when the blocking creature is the object of an imperative.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blocks<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub creature: crate::ability_tree::object::Creature<Q>,
    pub blocked_creature: Option<crate::ability_tree::object::PassiveCreature>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> crate::Node for Blocks<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::Blocks)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.creature as &dyn Node);
        match self.blocked_creature.as_ref() {
            Some(blocked_creature) => children.push(blocked_creature as &dyn Node),
            None => {
                let none_node = crate::dummy_terminal::TreeNodeDummyTerminal::none_node();
                children.push(none_node as &dyn Node);
            }
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "blocks:")?;
        out.push_inter_branch()?;
        write!(out, "creature:")?;
        out.push_final_branch()?;
        self.creature.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "blocked creature:")?;
        match self.blocked_creature.as_ref() {
            Some(blocked_creature) => {
                out.push_final_branch()?;
                blocked_creature.display(out)?;
                out.pop_branch();
            }
            None => write!(out, " none")?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "blocks"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for Blocks<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for Blocks<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
    Q: Default,
{
    fn default() -> Self {
        Self {
            creature: Default::default(),
            blocked_creature: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

pub type BlocksActive = Blocks<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type BlocksPassive = Blocks<crate::ability_tree::quantifier::PassiveQuantifier>;
