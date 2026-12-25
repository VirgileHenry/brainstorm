use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Deed for a creature *being* blocked, the passive voice of
/// [`crate::ability_tree::deed::blocks::Blocks`].
///
/// English lets the two voices name different participants, and the corpus uses
/// that: "whenever ~ blocks" names the blocker and leaves the attacker unsaid,
/// while "whenever ~ becomes blocked" names the attacker and leaves the blocker
/// unsaid (168 printings against 61 that go on to say "by <creature>"). The two
/// cannot be one node, because each voice makes a *different* participant the
/// mandatory one: `Blocks` requires its blocker, this requires its attacker.
///
/// So `creature` is the creature that becomes blocked — the one the text names
/// first — and `blocking_creature` is the blocker, present only when the text
/// adds "by <creature>". That is the exact mirror of `Blocks`, where `creature`
/// is the blocker and `blocked_creature` the attacker.
///
/// The blocker is always a passive creature: like the blocked attacker of
/// `Blocks`, it is only ever described, never acted upon.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BecomesBlocked<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub creature: crate::ability_tree::object::Creature<Q>,
    pub blocking_creature: Option<crate::ability_tree::object::PassiveCreature>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> crate::Node for BecomesBlocked<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::BecomesBlocked)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.creature as &dyn Node);
        match self.blocking_creature.as_ref() {
            Some(blocking_creature) => children.push(blocking_creature as &dyn Node),
            None => {
                let none_node = crate::dummy_terminal::TreeNodeDummyTerminal::none_node();
                children.push(none_node as &dyn Node);
            }
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "becomes blocked:")?;
        out.push_inter_branch()?;
        write!(out, "creature:")?;
        out.push_final_branch()?;
        self.creature.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "blocking creature:")?;
        match self.blocking_creature.as_ref() {
            Some(blocking_creature) => {
                out.push_final_branch()?;
                blocking_creature.display(out)?;
                out.pop_branch();
            }
            None => write!(out, " none")?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "becomes blocked"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for BecomesBlocked<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for BecomesBlocked<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
    Q: Default,
{
    fn default() -> Self {
        Self {
            creature: Default::default(),
            blocking_creature: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

pub type BecomesBlockedActive = BecomesBlocked<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type BecomesBlockedPassive = BecomesBlocked<crate::ability_tree::quantifier::PassiveQuantifier>;
