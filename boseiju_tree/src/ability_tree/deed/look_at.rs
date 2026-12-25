use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Deed for looking at one or more objects.
///
/// Modelled on [`crate::ability_tree::deed::reveal::Reveal`], which is the
/// closest deed in shape: a player looks at something, the player being
/// implicit "you" for the imperative wording ("look at the top card of your
/// library") and explicit for the "<player> looks at ..." wording.
///
/// Looking and revealing differ only in who gets the information, so the two
/// deeds share their grammar down to the object they take. See D-024.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LookAt<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub player: crate::ability_tree::player::PlayerReference<Q>,
    pub looked_at: LookedAtObject,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> Node for LookAt<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::LookAt)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.player as &dyn Node);
        children.push(&self.looked_at as &dyn Node);
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "look at:")?;
        out.push_inter_branch()?;
        write!(out, "player")?;
        out.push_final_branch()?;
        self.player.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "looked at:")?;
        out.push_final_branch()?;
        self.looked_at.display(out)?;
        out.pop_branch();
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "look at"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for LookAt<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for LookAt<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn default() -> Self {
        Self {
            player: Default::default(),
            looked_at: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// What a [`LookAt`] deed looks at.
///
/// The three shapes are the ones
/// [`crate::ability_tree::deed::reveal::RevealedObject`] has, and for the same
/// reason: which one it is does not follow from who looks.
/// - a definite card: "look at the top four cards of your library",
///   "look at it".
/// - an indefinite card: the quantifier family of a card named in a trigger
///   condition ("whenever a player looks at a card").
/// - a whole zone: "look at target opponent's hand".
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LookedAtObject {
    ActiveCard(crate::ability_tree::object::ActiveCard),
    PassiveCard(crate::ability_tree::object::PassiveCard),
    Zone(crate::ability_tree::zone::ZoneReference),
}

impl Node for LookedAtObject {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::LookedAtObject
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
        "looked at object"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for LookedAtObject {
    fn span(&self) -> boseiju_span::Span {
        match self {
            Self::ActiveCard(child) => child.span(),
            Self::PassiveCard(child) => child.span(),
            Self::Zone(child) => child.span(),
        }
    }
}

impl Default for LookedAtObject {
    fn default() -> Self {
        Self::ActiveCard(Default::default())
    }
}

pub type LookAtActive = LookAt<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type LookAtPassive = LookAt<crate::ability_tree::quantifier::PassiveQuantifier>;
