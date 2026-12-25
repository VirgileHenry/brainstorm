use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;
use crate::ability_tree::object::OneAmong;
use crate::ability_tree::object::PreviouslyMentionned;
use crate::ability_tree::object::SelfReferencing;
use crate::ability_tree::object::reference::DamageReceiverReference;
use crate::ability_tree::player::ActivePlayerReference;
use crate::ability_tree::player::PassivePlayerReference;

/// An object reference is a way to refer to one or more objects in the game.
///
/// Objects can be anything like DamageReceivers, tokens, emblems, spells on the stack, etc.
///
/// Whenever an ability will refer to objects, they will almost always use object references.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DamageReceiver {
    AnyTarget(AnyTarget),
    OneAmong(OneAmong<Self>),
    PreviouslyMentionned(PreviouslyMentionned),
    SelfReferencing(SelfReferencing),
    Reference(DamageReceiverReference),
    /// A player receiving damages, as in "deals 3 damage to target player".
    ///
    /// A player reference already carries its own count, so it cannot go under
    /// [`DamageReceiverReference`], which puts a quantifier in front of its kind.
    Player(ActivePlayerReference),
    /// The same receiver, described rather than acted upon, as in "whenever ~
    /// deals combat damage to a player". Until [`DamageReceiver`] is itself
    /// parameterised over the quantifier, both families need a variant: the
    /// imperative wordings are active ("to target player", "to each opponent")
    /// and the trigger-condition wordings are passive ("to a player").
    PlayerPassive(PassivePlayerReference),
    /// A creature receiving damages through a reference that carries no count of
    /// its own, as in "deals 1 damage to that creature".
    ///
    /// The mirror of [`Self::Player`], and there for the same reason: a
    /// [`DamageReceiverReference`] puts a quantifier in front of its kind, so
    /// the anaphoric forms, which name no count, cannot go under it. The counted
    /// wordings ("target creature") keep their quantifier plus kind path, so
    /// only the anaphors reduce here.
    Creature(crate::ability_tree::object::ActiveCreature),
}

impl crate::Node for DamageReceiver {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DamageReceiver
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        match self {
            Self::AnyTarget(child) => children.push(child as &dyn Node),
            Self::OneAmong(child) => children.push(child as &dyn Node),
            Self::PreviouslyMentionned(child) => children.push(child as &dyn Node),
            Self::SelfReferencing(child) => children.push(child as &dyn Node),
            Self::Reference(child) => children.push(child as &dyn Node),
            Self::Player(child) => children.push(child as &dyn Node),
            Self::PlayerPassive(child) => children.push(child as &dyn Node),
            Self::Creature(child) => children.push(child as &dyn Node),
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "damage receiver:")?;
        out.push_final_branch()?;
        match self {
            Self::AnyTarget(child) => child.display(out)?,
            Self::OneAmong(child) => child.display(out)?,
            Self::PreviouslyMentionned(child) => child.display(out)?,
            Self::SelfReferencing(child) => child.display(out)?,
            Self::Reference(child) => child.display(out)?,
            Self::Player(child) => child.display(out)?,
            Self::PlayerPassive(child) => child.display(out)?,
            Self::Creature(child) => child.display(out)?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "damage receiver"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for DamageReceiver {
    fn span(&self) -> boseiju_span::Span {
        match self {
            Self::AnyTarget(child) => child.span(),
            Self::OneAmong(child) => child.span(),
            Self::PreviouslyMentionned(child) => child.span(),
            Self::SelfReferencing(child) => child.span(),
            Self::Reference(child) => child.span(),
            Self::Player(child) => child.span(),
            Self::PlayerPassive(child) => child.span(),
            Self::Creature(child) => child.span(),
        }
    }
}

impl Default for DamageReceiver {
    fn default() -> Self {
        Self::Reference(Default::default())
    }
}

/// Any target for damage receiver.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnyTarget {
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Node for AnyTarget {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::AnyTarget
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        arrayvec::ArrayVec::new_const()
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "any target")?;
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "any target"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for AnyTarget {
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl Default for AnyTarget {
    fn default() -> Self {
        Self {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}
