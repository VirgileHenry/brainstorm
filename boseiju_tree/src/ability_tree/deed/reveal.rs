use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Deed for revealing one or more objects.
///
/// Modelled on [`crate::ability_tree::deed::search::Search`]: the revealing
/// player is a child, implicit "you" for the imperative wording ("reveal the
/// top card of your library") and explicit for the "<player> reveals ..."
/// wording.
///
/// What gets revealed is a [`RevealedObject`] rather than a card of the deed's
/// own form, because the two are independent: "reveal a creature card" is an
/// imperative over an indefinite card, and "whenever a player reveals the top
/// card of their library" is a trigger condition over a definite one. See
/// D-019.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reveal<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub player: crate::ability_tree::player::PlayerReference<Q>,
    pub revealed: RevealedObject,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> Node for Reveal<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::Reveal)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.player as &dyn Node);
        children.push(&self.revealed as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "reveal:")?;
        out.push_inter_branch()?;
        write!(out, "player")?;
        out.push_final_branch()?;
        self.player.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "revealed:")?;
        out.push_final_branch()?;
        self.revealed.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "reveal"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for Reveal<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for Reveal<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn default() -> Self {
        Self {
            player: Default::default(),
            revealed: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// What a [`Reveal`] deed reveals.
///
/// The corpus writes it three ways, and which one it is does not follow from
/// who reveals:
/// - a definite card: "reveal the top three cards of your library",
///   "reveal that card", "reveal it".
/// - an indefinite card: "reveal a creature card", "reveal a land card".
/// - a whole zone: "reveals their hand", "reveal your hand".
///
/// Spelling the card out twice, once per quantifier family, is the same
/// compromise [`crate::ability_tree::object::DamageReceiver`] takes, and for
/// the same reason: the quantifier lives inside the reference, so there is no
/// quantifier-free card node to collapse the two into.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RevealedObject {
    ActiveCard(crate::ability_tree::object::ActiveCard),
    PassiveCard(crate::ability_tree::object::PassiveCard),
    Zone(crate::ability_tree::zone::ZoneReference),
}

impl Node for RevealedObject {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::RevealedObject
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        match self {
            Self::ActiveCard(child) => children.push(child as &dyn Node),
            Self::PassiveCard(child) => children.push(child as &dyn Node),
            Self::Zone(child) => children.push(child as &dyn Node),
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        match self {
            Self::ActiveCard(child) => child.display(out)?,
            Self::PassiveCard(child) => child.display(out)?,
            Self::Zone(child) => child.display(out)?,
        }
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "revealed object"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for RevealedObject {
    fn span(&self) -> boseiju_span::Span {
        match self {
            Self::ActiveCard(child) => child.span(),
            Self::PassiveCard(child) => child.span(),
            Self::Zone(child) => child.span(),
        }
    }
}

impl Default for RevealedObject {
    fn default() -> Self {
        Self::PassiveCard(Default::default())
    }
}

pub type RevealActive = Reveal<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type RevealPassive = Reveal<crate::ability_tree::quantifier::PassiveQuantifier>;
