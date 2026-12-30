use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;
use crate::ability_tree::object::AllOf;
use crate::ability_tree::object::Card;
use crate::ability_tree::object::FromAmong;
use crate::ability_tree::object::OneAmong;
use crate::ability_tree::object::PreviouslyMentionned;
use crate::ability_tree::object::SelfReferencing;
use crate::ability_tree::object::reference::SpellReference;

/// An object reference is a way to refer to one or more objects in the game.
///
/// Objects can be anything like Spells, tokens, emblems, spells on the stack, etc.
///
/// Whenever an ability will refer to objects, they will almost always use object references.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Spell<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    AllOf(AllOf<Self>),
    OneAmong(OneAmong<Self>),
    PreviouslyMentionned(PreviouslyMentionned),
    SelfReferencing(SelfReferencing),
    Reference(SpellReference<Q>),
    /// "you may cast **an instant or sorcery spell from among them** without paying its mana
    /// cost." (Mindclaw Shaman, Etali Primal Storm, Apex of Power), "you may cast **spells from
    /// among cards exiled with ~**." (Rona Disciple of Gix, Shell of the Last Kappa, Hedonist's
    /// Trove). Appended last so that no existing variant's position moves.
    ///
    /// The set is a [`Card`] and not another `Spell`: what the card names is a pile of cards
    /// ("them", "those cards", "cards exiled with ~"), and only the one picked out of it becomes
    /// a spell when it is cast.
    FromAmong(FromAmong<Self, Card<Q>>),
    /// The card a casting names: "you may cast **that card** without paying its mana cost."
    /// (Dread Return and 25 neighbours), "you may cast **this card** from your graveyard."
    /// (Gravecrawler), "you may cast **target instant or sorcery card** from your graveyard."
    /// Appended last so that no existing variant's position moves.
    ///
    /// The object of a casting is a card in a non-stack zone, which becomes a spell only once
    /// it is put on the stack [CR 601.2a], so the text names a card where the deed expects a
    /// spell. The tree keeps it a card for the same reason [`FromAmong`] does: "that card" is
    /// the card the earlier sentence exiled or milled, and what it says about the object is
    /// card-shaped -- the zone it sits in, its mana value, its type line.
    Card(Box<Card<Q>>),
}

impl<Q> crate::Node for Spell<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::Spell
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        match self {
            Self::AllOf(child) => children.push(child as &dyn Node),
            Self::OneAmong(child) => children.push(child as &dyn Node),
            Self::PreviouslyMentionned(child) => children.push(child as &dyn Node),
            Self::SelfReferencing(child) => children.push(child as &dyn Node),
            Self::Reference(child) => children.push(child as &dyn Node),
            Self::FromAmong(child) => children.push(child as &dyn Node),
            Self::Card(child) => children.push(child.as_ref() as &dyn Node),
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "spell:")?;
        out.push_final_branch()?;
        match self {
            Self::AllOf(child) => child.display(out)?,
            Self::OneAmong(child) => child.display(out)?,
            Self::PreviouslyMentionned(child) => child.display(out)?,
            Self::SelfReferencing(child) => child.display(out)?,
            Self::Reference(child) => child.display(out)?,
            Self::FromAmong(child) => child.display(out)?,
            Self::Card(child) => child.display(out)?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "spell"
    }
}

#[cfg(feature = "spanned_tree")]
impl<Q> boseiju_span::Spanned for Spell<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
{
    fn span(&self) -> boseiju_span::Span {
        match self {
            Self::AllOf(child) => child.span(),
            Self::OneAmong(child) => child.span(),
            Self::PreviouslyMentionned(child) => child.span(),
            Self::SelfReferencing(child) => child.span(),
            Self::Reference(child) => child.span(),
            Self::FromAmong(child) => child.span(),
            Self::Card(child) => child.span(),
        }
    }
}

impl<Q> Default for Spell<Q>
where
    Q: crate::ability_tree::quantifier::Quantifier,
    Q: Default,
{
    fn default() -> Self {
        Self::Reference(Default::default())
    }
}
