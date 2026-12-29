mod top_cards_of_libary;

pub use top_cards_of_libary::TopCardsOfLibrary;

use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;
use crate::ability_tree::object::AffectedByDeed;
use crate::ability_tree::object::AllOf;
use crate::ability_tree::object::AttachedObject;
use crate::ability_tree::object::FromAmong;
use crate::ability_tree::object::OneAmong;
use crate::ability_tree::object::PreviouslyMentionned;
use crate::ability_tree::object::SelfReferencing;
use crate::ability_tree::object::SomeOf;
use crate::ability_tree::object::TheOther;
use crate::ability_tree::object::TheRest;
use crate::ability_tree::object::reference::CardReference;

/// An object reference is a way to refer to one or more objects in the game.
///
/// Objects can be anything like cards, tokens, emblems, spells on the stack, etc.
///
/// Whenever an ability will refer to objects, they will almost always use object references.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Card<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    AllOf(AllOf<Self>),
    Attached(AttachedObject),
    OneAmong(OneAmong<Self>),
    PreviouslyMentionned(PreviouslyMentionned),
    SelfReferencing(SelfReferencing),
    Reference(CardReference<Q>),
    TopCardsOfLibrary(TopCardsOfLibrary),
    /// "the exiled card", appended last so that no existing variant moves.
    AffectedByDeed(AffectedByDeed),
    /// "put the rest on the bottom of your library in any order", appended last for the same
    /// reason.
    TheRest(TheRest),
    /// "put one of them into your hand", the partitive naming the part of the set
    /// [`Self::TheRest`] names the complement of. Appended last for the same reason.
    SomeOf(SomeOf<Self>),
    /// "put one of them into your hand and the other into your graveyard", the anaphor naming the
    /// one card left of a pair where [`Self::TheRest`] names however many are. Appended last for
    /// the same reason.
    TheOther(TheOther),
    /// "you may reveal a creature card from among them", the card picked out of a set another
    /// clause named where [`Self::SomeOf`] counts them off. Appended last for the same reason.
    FromAmong(FromAmong<Self>),
}

impl<Q> crate::Node for Card<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::Card
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        match self {
            Self::AffectedByDeed(child) => children.push(child as &dyn Node),
            Self::AllOf(child) => children.push(child as &dyn Node),
            Self::Attached(child) => children.push(child as &dyn Node),
            Self::OneAmong(child) => children.push(child as &dyn Node),
            Self::PreviouslyMentionned(child) => children.push(child as &dyn Node),
            Self::SelfReferencing(child) => children.push(child as &dyn Node),
            Self::Reference(child) => children.push(child as &dyn Node),
            Self::TopCardsOfLibrary(child) => children.push(child as &dyn Node),
            Self::TheRest(child) => children.push(child as &dyn Node),
            Self::SomeOf(child) => children.push(child as &dyn Node),
            Self::TheOther(child) => children.push(child as &dyn Node),
            Self::FromAmong(child) => children.push(child as &dyn Node),
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "card:")?;
        out.push_final_branch()?;
        match self {
            Self::AffectedByDeed(child) => child.display(out)?,
            Self::AllOf(child) => child.display(out)?,
            Self::Attached(child) => child.display(out)?,
            Self::OneAmong(child) => child.display(out)?,
            Self::PreviouslyMentionned(child) => child.display(out)?,
            Self::SelfReferencing(child) => child.display(out)?,
            Self::Reference(child) => child.display(out)?,
            Self::TopCardsOfLibrary(child) => child.display(out)?,
            Self::TheRest(child) => child.display(out)?,
            Self::SomeOf(child) => child.display(out)?,
            Self::TheOther(child) => child.display(out)?,
            Self::FromAmong(child) => child.display(out)?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "card"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for Card<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        match self {
            Self::AffectedByDeed(child) => child.span(),
            Self::AllOf(child) => child.span(),
            Self::Attached(child) => child.span(),
            Self::OneAmong(child) => child.span(),
            Self::PreviouslyMentionned(child) => child.span(),
            Self::SelfReferencing(child) => child.span(),
            Self::Reference(child) => child.span(),
            Self::TopCardsOfLibrary(child) => child.span(),
            Self::TheRest(child) => child.span(),
            Self::SomeOf(child) => child.span(),
            Self::TheOther(child) => child.span(),
            Self::FromAmong(child) => child.span(),
        }
    }
}

impl<Q> Default for Card<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
    Q: Default,
{
    fn default() -> Self {
        Self::Reference(Default::default())
    }
}
