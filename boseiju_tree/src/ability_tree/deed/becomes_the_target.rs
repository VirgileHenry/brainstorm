use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Deed for an object *being targeted*: "whenever this creature becomes the target of a spell or
/// ability an opponent controls, ...".
///
/// This is the structural twin of [`super::becomes_blocked::BecomesBlocked`] -- an object, and
/// the thing that did it to it -- and it is a deed of its own for the same reason: English only
/// ever writes this in the passive, so the participant the text names first is the one the deed
/// happens *to*, not the one that acts. There is no active "targets" verb to read it off.
///
/// `object` is what becomes the target, typed as a permanent because that is the widest subject
/// the corpus writes ("this creature" 110 printings, "equipped creature", "a permanent you
/// control", "this enchantment"); a creature subject reaches it through the
/// creature-to-permanent lifting rule, so both spellings are one rule here.
///
/// `stack_obj` is what targeted it, and unlike `BecomesBlocked`'s blocker it is not optional:
/// every printing goes on to say "of <stack object>". It is a `PassiveSpell` for the same reason
/// [`crate::ability_tree::conditional::ConditionStackObjectHasState`] is -- the spell family is
/// the stack-object family in all but name, and `SpellKind::Ability` is what lets "a spell or
/// ability" land in it.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BecomesTheTarget<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub object: crate::ability_tree::object::Permanent<Q>,
    pub stack_obj: crate::ability_tree::object::PassiveSpell,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> crate::Node for BecomesTheTarget<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::BecomesTheTarget)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.object as &dyn Node);
        children.push(&self.stack_obj as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "becomes the target:")?;
        out.push_inter_branch()?;
        write!(out, "object:")?;
        out.push_final_branch()?;
        self.object.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "targeted by:")?;
        out.push_final_branch()?;
        self.stack_obj.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "becomes the target"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for BecomesTheTarget<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for BecomesTheTarget<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
    Q: Default,
{
    fn default() -> Self {
        Self {
            object: Default::default(),
            stack_obj: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

pub type BecomesTheTargetActive = BecomesTheTarget<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type BecomesTheTargetPassive = BecomesTheTarget<crate::ability_tree::quantifier::PassiveQuantifier>;
