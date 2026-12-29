use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Deed for a Class permanent reaching one of its levels: "{1}{R}: Level 2",
/// "When this Class becomes level 2, draw two cards." \[CR 717\].
///
/// The two voices are the same event read from the two ends. The active one is the effect of a
/// Class's level-up activated ability \[CR 717.2\], which Oracle text writes with no subject at
/// all -- just "level 2" after the cost -- so the permanent is filled with the self reference the
/// way `cost/tap_cost.rs` does for "{T}". The passive one is the event the abilities a Class
/// gains answer, and that one does name its subject: "when **this Class** becomes level 2".
///
/// The permanent is a child rather than left implicit precisely because the passive form writes
/// it, and `level` is a [`crate::ability_tree::number::Number`] rather than a literal because a
/// level is counted like any other number the text names.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BecomeLevel<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub object: crate::ability_tree::object::Permanent<Q>,
    pub level: crate::ability_tree::number::Number,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> crate::Node for BecomeLevel<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::BecomeLevel)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.object as &dyn Node);
        children.push(&self.level as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "become level:")?;
        out.push_inter_branch()?;
        write!(out, "object:")?;
        out.push_final_branch()?;
        self.object.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "level:")?;
        out.push_final_branch()?;
        self.level.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "become level"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for BecomeLevel<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for BecomeLevel<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
    Q: Default,
{
    fn default() -> Self {
        Self {
            object: Default::default(),
            level: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

pub type BecomeLevelActive = BecomeLevel<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type BecomeLevelPassive = BecomeLevel<crate::ability_tree::quantifier::PassiveQuantifier>;
