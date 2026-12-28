use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Deed for attaching one permanent to another: "attach target Equipment to target creature",
/// "when this Equipment enters, attach it to target creature you control".
///
/// Two participants, both permanents: `object` is what moves -- the Equipment, Aura or Fortification
/// -- and `host` is what it ends up attached to. Both are typed as permanents because the corpus
/// writes an Aura host as "another permanent of that type" as readily as it writes a creature, and
/// because an attachment is the only thing that can be the `object` whatever its card type.
///
/// This is an active-only deed: every printing is an instruction ("attach ...", "you may attach
/// ..."). The passive voice of this verb is not an event in the corpus, it is the specifier
/// "target Aura attached to a creature", which lives on the object side instead.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attach<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub object: crate::ability_tree::object::Permanent<Q>,
    pub host: crate::ability_tree::object::Permanent<Q>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> crate::Node for Attach<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::Attach)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.object as &dyn Node);
        children.push(&self.host as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "attach:")?;
        out.push_inter_branch()?;
        write!(out, "object:")?;
        out.push_final_branch()?;
        self.object.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "attached to:")?;
        out.push_final_branch()?;
        self.host.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "attach"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for Attach<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for Attach<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
    Q: Default,
{
    fn default() -> Self {
        Self {
            object: Default::default(),
            host: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

pub type AttachActive = Attach<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type AttachPassive = Attach<crate::ability_tree::quantifier::PassiveQuantifier>;
