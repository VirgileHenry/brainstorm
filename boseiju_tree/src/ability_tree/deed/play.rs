use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// Deed for a card being played.
///
/// "Play" is the game action that covers both halves of what a player may do
/// with a card from their hand: casting it, or putting a land onto the
/// battlefield. The corpus keeps the two apart wherever it means only one of
/// them -- "you may cast that card", "put that card onto the battlefield" --
/// and writes "play" exactly where either is allowed, so this is not
/// [`super::cast::Cast`] under another name and cannot be folded into it.
///
/// The played object is a [`PassiveCard`](crate::ability_tree::object::Card),
/// not a permanent and not a spell: what is played is always a card, and the
/// corpus names it as one whether it writes "that card", "a card", "lands" or
/// "an additional land" -- "lands" reaches `CardKind::Permanent` through the
/// specified permanent, so one field reads every wording.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Play<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub player: crate::ability_tree::player::PlayerReference<Q>,
    pub card: crate::ability_tree::object::PassiveCard,
    /// The "without paying its mana cost" tail, as on
    /// [`Cast`](super::cast::Cast): "until end of turn, you may play that card
    /// without paying its mana cost." Appended last so that no existing child
    /// index moves.
    pub mana_cost_waiver: Option<super::mana_cost_waiver::ManaCostWaiver>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> crate::Node for Play<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::DeedKind(crate::node_kind::DeedNodeKind::Play)
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.player as &dyn Node);
        children.push(&self.card as &dyn Node);
        match self.mana_cost_waiver.as_ref() {
            Some(waiver) => children.push(waiver as &dyn Node),
            None => {
                let none_node = crate::dummy_terminal::TreeNodeDummyTerminal::none_node();
                children.push(none_node as &dyn Node);
            }
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "play:")?;
        out.push_inter_branch()?;
        write!(out, "player:")?;
        out.push_final_branch()?;
        self.player.display(out)?;
        out.pop_branch();
        out.next_inter_branch()?;
        write!(out, "card:")?;
        out.push_final_branch()?;
        self.card.display(out)?;
        out.pop_branch();
        out.next_final_branch()?;
        write!(out, "mana cost waiver:")?;
        match self.mana_cost_waiver.as_ref() {
            Some(waiver) => {
                out.push_final_branch()?;
                waiver.display(out)?;
                out.pop_branch();
            }
            None => write!(out, " none")?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "play"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for Play<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for Play<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn default() -> Self {
        Self {
            player: Default::default(),
            card: Default::default(),
            mana_cost_waiver: Default::default(),
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

pub type PlayActive = Play<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type PlayPassive = Play<crate::ability_tree::quantifier::PassiveQuantifier>;
