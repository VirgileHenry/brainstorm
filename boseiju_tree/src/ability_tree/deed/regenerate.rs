use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Deed for regenerating a permanent (CR 701.15).
///
/// The shape is the one every single-object deed has: the permanent the shield is
/// created for is the only child. It is a deed rather than a keyword ability because
/// "regenerate <permanent>" is an instruction that happens when the spell or ability
/// resolves, exactly like "destroy <permanent>".
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Regenerate<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub object: crate::ability_tree::object::Permanent<Q>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> crate::Node for Regenerate<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::Regenerate)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.object as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "regenerate:")?;
        out.push_final_branch()?;
        write!(out, "object:")?;
        out.push_final_branch()?;
        self.object.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "regenerate"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for Regenerate<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for Regenerate<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
    Q: Default,
{
    fn default() -> Self {
        Self {
            object: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

pub type RegenerateActive = Regenerate<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type RegeneratePassive = Regenerate<crate::ability_tree::quantifier::PassiveQuantifier>;
