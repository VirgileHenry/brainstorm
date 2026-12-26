use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

const MAX_DAMAGES_DEALT: usize = MAX_CHILDREN_PER_NODE - 1;

/// Deed for dealing damages to damage receiver.
///
/// The source carries the deed's own voice, exactly like every other deed: an
/// instruction names the source actively ("~ deals 3 damage to any target"), while a
/// trigger condition names it passively ("whenever a creature you control deals combat
/// damage to a player"). Before the source was generic the whole deed only existed with
/// an active source, so a trigger could only ever be written about a source that names
/// itself -- `~`, "this creature" -- and never about "a creature" or "another creature
/// you control".
///
/// Fixme: the receiver can be passive too: "whenever a creature is dealt damage"
/// (repercussion). That is the other half of this node and is still missing: the
/// wording names no source at all, so it wants a source that may be absent.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DealDamages<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub source: crate::ability_tree::object::Card<Q>,
    pub damages: crate::HeapArrayVec<DamagesDealt, MAX_DAMAGES_DEALT>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> crate::Node for DealDamages<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::DealDamages)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.source as &dyn Node);
        for damage in self.damages.iter() {
            children.push(damage as &dyn Node);
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "deal damage:")?;
        out.push_inter_branch()?;
        write!(out, "source:")?;
        out.push_final_branch()?;
        self.source.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "damages dealt:")?;
        for (i, damage) in self.damages.iter().enumerate() {
            if i == self.damages.len() - 1 {
                out.push_final_branch()?;
            } else {
                out.push_inter_branch()?;
            }
            damage.display(out)?;
            out.pop_branch();
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "deal damages imperative"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for DealDamages<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for DealDamages<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
    Q: Default,
{
    fn default() -> Self {
        Self {
            source: Default::default(),
            damages: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

pub type DealDamagesActive = DealDamages<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type DealDamagesPassive = DealDamages<crate::ability_tree::quantifier::PassiveQuantifier>;

/// Single damage dealing action.
///
/// This can be the same damage to multiple targets, or shared damage among targets,
/// or anything that was mentionned in a single damage dealing action.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DamagesDealt {
    pub to: crate::ability_tree::object::DamageReceiver,
    pub amount: crate::ability_tree::number::Number,
    pub kind: boseiju_lexer::terminal::DamageKind,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for DamagesDealt {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DamagesDealt
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.to as &dyn Node);
        children.push(&self.amount as &dyn Node);
        children.push(&self.kind as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "damage dealt:")?;
        out.push_inter_branch()?;
        write!(out, "to:")?;
        out.push_final_branch()?;
        self.to.display(out)?;
        out.pop_branch();
        out.next_inter_branch()?;
        write!(out, "amount:")?;
        out.push_final_branch()?;
        self.amount.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "kind:")?;
        out.push_final_branch()?;
        self.kind.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "damage dealt"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for DamagesDealt {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for DamagesDealt {
    fn default() -> Self {
        Self {
            to: Default::default(),
            amount: Default::default(),
            kind: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// Deed for a permanent being dealt damages, as in "whenever ~ is dealt damage".
///
/// This is the other voice of [`DealDamages`], and it is a node of its own rather than a
/// form of that one because the two wordings name different things. "<source> deals
/// damage to <receiver>" names the source and may leave the receiver implicit;
/// "<object> is dealt damage" names the *object taking* the damage and never names a
/// source at all -- the ability triggers on damage from anywhere, which is the whole point
/// of the wording. Squeezing it into `DealDamages` would mean a source that may be absent,
/// which is a worse thing to say than a separate deed.
///
/// The amount is `Number::AnyNumber` when the wording does not give one, the way the
/// implicit receiver of a bare "deals combat damage" is `AnyTarget`.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IsDealtDamages<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub object: crate::ability_tree::object::Permanent<Q>,
    pub amount: crate::ability_tree::number::Number,
    pub kind: boseiju_lexer::terminal::DamageKind,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> crate::Node for IsDealtDamages<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::IsDealtDamages)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.object as &dyn Node);
        children.push(&self.amount as &dyn Node);
        children.push(&self.kind as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "is dealt damage:")?;
        out.push_inter_branch()?;
        write!(out, "object:")?;
        out.push_final_branch()?;
        self.object.display(out)?;
        out.pop_branch();
        out.next_inter_branch()?;
        write!(out, "amount:")?;
        out.push_final_branch()?;
        self.amount.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "kind:")?;
        out.push_final_branch()?;
        self.kind.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "is dealt damages"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for IsDealtDamages<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for IsDealtDamages<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
    Q: Default,
{
    fn default() -> Self {
        Self {
            object: Default::default(),
            amount: Default::default(),
            kind: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

pub type IsDealtDamagesPassive = IsDealtDamages<crate::ability_tree::quantifier::PassiveQuantifier>;
