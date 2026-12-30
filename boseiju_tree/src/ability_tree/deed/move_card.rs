use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// How many kinds of counter a single move may name, which is `MAX_CHILDREN_PER_NODE` minus the
/// eight participants every move has.
///
/// The corpus writes two kinds at the very most ("with a hexproof counter and an indestructible
/// counter on it"), so the bound is a type-level ceiling rather than a limit any card reaches.
const MAX_MOVED_COUNTER_KINDS: usize = MAX_CHILDREN_PER_NODE - 8;

/// An imperative for returning an object from one zone to another.
///
/// The imperative is called "return" as it's usually how it's phrased in cards,
/// but it mostly moves the object from a zone to another.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveCard<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    pub card: crate::ability_tree::object::Card<Q>,
    pub from: crate::ability_tree::zone::ZoneReference,
    pub to: crate::ability_tree::zone::ZoneReference,
    /// Who controls the object once it has moved: "return it to the battlefield **under its
    /// owner's control**".
    ///
    /// Only a move onto the battlefield makes an object a permanent somebody controls
    /// [CR 110.2], and even there the text usually leaves it out, so this is an option rather
    /// than a fourth required participant. `None` is "the text did not say", not "nobody": a
    /// card returned to a hand or a library has no controller to name.
    pub controller: Option<crate::ability_tree::player::ActivePlayerReference>,
    /// What status the object has once it has moved: "put it onto the battlefield **tapped**".
    ///
    /// Only a permanent has a status [CR 110.5], so like `controller` this is only ever written on
    /// a move onto the battlefield, and even there usually left out -- hence an option rather than
    /// a fifth required participant. `None` is "the text did not say", which for a move onto the
    /// battlefield means untapped by default; it is not the same statement as an explicit
    /// "untapped".
    ///
    /// Boxed because `PermanentState::Targeted` holds a spell reference, which can reach back to a
    /// deed through the object it targets.
    pub state: Option<Box<crate::ability_tree::state::PermanentState>>,
    /// The event that ends the move: "exile target creature **until this creature leaves the
    /// battlefield**".
    ///
    /// A move with an `until` is temporary: the object goes to `to` now and comes back when the
    /// event happens [CR 610.3]. Like `controller` and `state` this is an option rather than a
    /// sixth required participant, and `None` is "the text did not say" -- a plain "exile target
    /// creature." is a move with no end, not a move that ends immediately.
    ///
    /// The event is a whole passive deed rather than a leave-the-battlefield in particular,
    /// because an until-clause names an event and that is the shape every event in the tree has.
    ///
    /// Boxed because a passive deed can itself be a `MoveCard`, which would make this type
    /// infinitely sized.
    pub until: Option<Box<crate::ability_tree::deed::Deed<crate::ability_tree::deed::form::PassiveForm>>>,
    /// What counters the object has once it has moved: "return it to the battlefield **with a
    /// finality counter on it**".
    ///
    /// Only a permanent has counters put on it this way, so like `controller` and `state` this is
    /// only ever written on a move onto the battlefield -- with the one exception the Oracle text
    /// spells out anyway, "exile it with three time counters on it".
    ///
    /// A list rather than an option because the text may name two kinds at once: "return that card
    /// to the battlefield with a hexproof counter and an indestructible counter on it". Empty is
    /// "the text did not say", not "no counters".
    pub counters: crate::HeapArrayVec<crate::ability_tree::deed::put_counters::CounterOnPermanent, MAX_MOVED_COUNTER_KINDS>,
    /// In what order several moved cards are arranged in an ordered destination zone: "put the
    /// rest on the bottom of your library **in any order**", "put them back **in a random
    /// order**".
    ///
    /// Only a move of more than one card into a library can say this, and even there the text
    /// leaves it out whenever a single card moves, so like `controller` and `state` this is an
    /// option rather than another required participant. `None` is "the text did not say", which
    /// for one card is the only thing it can be.
    ///
    /// Appended after `counters` in `children()` so that no existing child's position moves.
    pub order: Option<boseiju_lexer::terminal::Order>,
    /// Who performs the move, when the text names them: "**target player** exiles a card from
    /// their graveyard.", "**each opponent** exiles the top card of their library."
    ///
    /// Every other deed in the tree carries its own subject -- `Sacrifice`, `Discard` and `Draw`
    /// all name the player -- and a move is the one that mostly does not, because most moves are
    /// written as an imperative and the ability's controller performs them. When the text does
    /// name a subject it is saying something the imperative does not: the named player makes
    /// whatever choice the move leaves open, so "target player exiles a card from their
    /// graveyard" and "exile a card from target player's graveyard" pick the card differently
    /// [CR 601.2].
    ///
    /// Like `controller`, `state` and `order` this is an option rather than another required
    /// participant, and `None` is "the text did not say" -- which for an imperative means the
    /// ability's controller, not nobody.
    ///
    /// Quantified with the deed, the way `Sacrifice` and `Discard` quantify their own subject: the
    /// imperative "target player exiles a card" and the cost clause "unless its controller exiles
    /// all cards from their graveyard" are the active and the passive reading of one sentence, and
    /// the subject follows the reading rather than being quantified on its own.
    ///
    /// Appended after `order` in `children()` so that no existing child's position moves.
    pub player: Option<crate::ability_tree::player::PlayerReference<Q>>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl<Q> Node for MoveCard<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::ChangeZoneImperative
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        children.push(&self.card as &dyn Node);
        children.push(&self.from as &dyn Node);
        children.push(&self.to as &dyn Node);
        match self.controller.as_ref() {
            Some(controller) => children.push(controller as &dyn Node),
            None => {
                let none_node = crate::dummy_terminal::TreeNodeDummyTerminal::none_node();
                children.push(none_node as &dyn Node);
            }
        }
        match self.state.as_ref() {
            Some(state) => children.push(state.as_ref() as &dyn Node),
            None => {
                let none_node = crate::dummy_terminal::TreeNodeDummyTerminal::none_node();
                children.push(none_node as &dyn Node);
            }
        }
        match self.until.as_ref() {
            Some(until) => children.push(until.as_ref() as &dyn Node),
            None => {
                let none_node = crate::dummy_terminal::TreeNodeDummyTerminal::none_node();
                children.push(none_node as &dyn Node);
            }
        }
        for counter in self.counters.iter() {
            children.push(counter as &dyn Node);
        }
        match self.order.as_ref() {
            Some(order) => children.push(order as &dyn Node),
            None => {
                let none_node = crate::dummy_terminal::TreeNodeDummyTerminal::none_node();
                children.push(none_node as &dyn Node);
            }
        }
        match self.player.as_ref() {
            Some(player) => children.push(player as &dyn Node),
            None => {
                let none_node = crate::dummy_terminal::TreeNodeDummyTerminal::none_node();
                children.push(none_node as &dyn Node);
            }
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "move card:")?;
        out.push_inter_branch()?;
        write!(out, "card:")?;
        out.push_final_branch()?;
        self.card.display(out)?;
        out.pop_branch();
        out.next_inter_branch()?;
        write!(out, "from:")?;
        out.push_final_branch()?;
        self.from.display(out)?;
        out.pop_branch();
        out.next_inter_branch()?;
        write!(out, "to:")?;
        out.push_final_branch()?;
        self.to.display(out)?;
        out.pop_branch();
        out.next_inter_branch()?;
        match self.controller.as_ref() {
            Some(controller) => {
                write!(out, "under the control of:")?;
                out.push_final_branch()?;
                controller.display(out)?;
                out.pop_branch();
            }
            None => write!(out, "under the control of: none")?,
        }
        out.next_inter_branch()?;
        match self.state.as_ref() {
            Some(state) => {
                write!(out, "with status:")?;
                out.push_final_branch()?;
                state.display(out)?;
                out.pop_branch();
            }
            None => write!(out, "with status: none")?,
        }
        out.next_inter_branch()?;
        match self.until.as_ref() {
            Some(until) => {
                write!(out, "until:")?;
                out.push_final_branch()?;
                until.display(out)?;
                out.pop_branch();
            }
            None => write!(out, "until: none")?,
        }
        out.next_inter_branch()?;
        if self.counters.is_empty() {
            write!(out, "with counters: none")?;
        } else {
            write!(out, "with counters:")?;
            for (i, counter) in self.counters.iter().enumerate() {
                if i == self.counters.len() - 1 {
                    out.push_final_branch()?;
                } else {
                    out.push_inter_branch()?;
                }
                counter.display(out)?;
                out.pop_branch();
            }
        }
        out.next_inter_branch()?;
        match self.order.as_ref() {
            Some(order) => {
                write!(out, "in order:")?;
                out.push_final_branch()?;
                order.display(out)?;
                out.pop_branch();
            }
            None => write!(out, "in order: none")?,
        }
        out.next_final_branch()?;
        match self.player.as_ref() {
            Some(player) => {
                write!(out, "performed by:")?;
                out.push_final_branch()?;
                player.display(out)?;
                out.pop_branch();
            }
            None => write!(out, "performed by: none")?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "move card between zones"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for MoveCard<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        self.span
    }
}

impl<Q> Default for MoveCard<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
    Q: Default,
{
    fn default() -> Self {
        Self {
            card: Default::default(),
            from: Default::default(),
            to: Default::default(),
            controller: None,
            state: None,
            until: None,
            counters: Default::default(),
            order: None,
            player: None,
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

pub type MoveCardActive = MoveCard<crate::ability_tree::quantifier::ActiveQuantifier>;
pub type MoveCardPassive = MoveCard<crate::ability_tree::quantifier::PassiveQuantifier>;
