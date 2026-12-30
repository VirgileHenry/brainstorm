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
#[derive(boseiju_derive::Node)]
#[node(tag = "damage receiver", label = "damage receiver:")]
pub enum DamageReceiver {
    AnyTarget(AnyTarget),
    /// Several receivers, all of which are dealt the damage, as in "~ deals 2
    /// damage to each creature and each player".
    ///
    /// The "and" counterpart of [`Self::OneAmong`], and the same union every
    /// other coordinated reference family carries. It is needed here and not
    /// reachable through one of them because the members of the coordination
    /// are not of one family: "each creature" is an object reference and "each
    /// player" is a player reference, and only a damage receiver is the kind of
    /// thing both of them already reduce to.
    AllOf(crate::ability_tree::object::AllOf<Self>),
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

impl Default for DamageReceiver {
    fn default() -> Self {
        Self::Reference(Default::default())
    }
}

/// Any target for damage receiver.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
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
