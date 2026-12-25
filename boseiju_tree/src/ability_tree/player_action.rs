pub mod for_each;
pub mod generate_continuous_effect;
pub mod modal;

use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// All actions players can take.
///
/// This is a sublist of the deeds in the active form, acting
/// as a barrier to prevent any deed from being a player action.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlayerAction {
    AddMana(crate::ability_tree::deed::add_mana::AddManaActive),
    CreateToken(crate::ability_tree::deed::create_token::CreateTokenActive),
    DealDamages(crate::ability_tree::deed::deal_damages::DealDamages),
    Destroy(crate::ability_tree::deed::destroy::DestroyActive),
    Discard(crate::ability_tree::deed::discard::DiscardActive),
    Draw(crate::ability_tree::deed::draw::DrawActive),
    GainLife(crate::ability_tree::deed::gain_life::GainLifeActive),
    GenerateContinuousEffect(generate_continuous_effect::GenerateContinuousEffect),
    Modal(modal::ModalAction),
    MoveCard(crate::ability_tree::deed::move_card::MoveCardActive),
    PutCounters(crate::ability_tree::deed::put_counters::PutCountersActive),
    Search(crate::ability_tree::deed::search::SearchActive),
    Tap(crate::ability_tree::deed::tap::TapActive),
    Untap(crate::ability_tree::deed::untap::UntapActive),
    LoseLife(crate::ability_tree::deed::lose_life::LoseLifeActive),
    ForEach(for_each::ForEachAction),
    Sacrifice(crate::ability_tree::deed::sacrifice::SacrificeActive),
    Reveal(crate::ability_tree::deed::reveal::RevealActive),
    LookAt(crate::ability_tree::deed::look_at::LookAtActive),
    Counter(crate::ability_tree::deed::counter::CounterActive),
    Mill(crate::ability_tree::deed::mill::MillActive),
}

impl Node for PlayerAction {
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::PlayerAction
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        match self {
            Self::AddMana(child) => children.push(child as &dyn Node),
            Self::CreateToken(child) => children.push(child as &dyn Node),
            Self::DealDamages(child) => children.push(child as &dyn Node),
            Self::Destroy(child) => children.push(child as &dyn Node),
            Self::Discard(child) => children.push(child as &dyn Node),
            Self::Draw(child) => children.push(child as &dyn Node),
            Self::GainLife(child) => children.push(child as &dyn Node),
            Self::GenerateContinuousEffect(child) => children.push(child as &dyn Node),
            Self::Modal(child) => children.push(child as &dyn Node),
            Self::MoveCard(child) => children.push(child as &dyn Node),
            Self::PutCounters(child) => children.push(child as &dyn Node),
            Self::Search(child) => children.push(child as &dyn Node),
            Self::Tap(child) => children.push(child as &dyn Node),
            Self::Untap(child) => children.push(child as &dyn Node),
            Self::LoseLife(child) => children.push(child as &dyn Node),
            Self::ForEach(child) => children.push(child as &dyn Node),
            Self::Sacrifice(child) => children.push(child as &dyn Node),
            Self::Reveal(child) => children.push(child as &dyn Node),
            Self::LookAt(child) => children.push(child as &dyn Node),
            Self::Counter(child) => children.push(child as &dyn Node),
            Self::Mill(child) => children.push(child as &dyn Node),
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "player action:")?;
        out.push_final_branch()?;
        match self {
            Self::AddMana(child) => child.display(out)?,
            Self::CreateToken(child) => child.display(out)?,
            Self::DealDamages(child) => child.display(out)?,
            Self::Destroy(child) => child.display(out)?,
            Self::Discard(child) => child.display(out)?,
            Self::Draw(child) => child.display(out)?,
            Self::GainLife(child) => child.display(out)?,
            Self::GenerateContinuousEffect(child) => child.display(out)?,
            Self::Modal(child) => child.display(out)?,
            Self::MoveCard(child) => child.display(out)?,
            Self::PutCounters(child) => child.display(out)?,
            Self::Search(child) => child.display(out)?,
            Self::Tap(child) => child.display(out)?,
            Self::Untap(child) => child.display(out)?,
            Self::LoseLife(child) => child.display(out)?,
            Self::ForEach(child) => child.display(out)?,
            Self::Sacrifice(child) => child.display(out)?,
            Self::Reveal(child) => child.display(out)?,
            Self::LookAt(child) => child.display(out)?,
            Self::Counter(child) => child.display(out)?,
            Self::Mill(child) => child.display(out)?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "player action"
    }
}

#[cfg(feature = "spanned_tree")]
impl boseiju_span::Spanned for PlayerAction {
    fn span(&self) -> boseiju_span::Span {
        match self {
            Self::AddMana(child) => child.span(),
            Self::CreateToken(child) => child.span(),
            Self::DealDamages(child) => child.span(),
            Self::Destroy(child) => child.span(),
            Self::Discard(child) => child.span(),
            Self::Draw(child) => child.span(),
            Self::GainLife(child) => child.span(),
            Self::GenerateContinuousEffect(child) => child.span(),
            Self::Modal(child) => child.span(),
            Self::MoveCard(child) => child.span(),
            Self::PutCounters(child) => child.span(),
            Self::Search(child) => child.span(),
            Self::Tap(child) => child.span(),
            Self::Untap(child) => child.span(),
            Self::LoseLife(child) => child.span(),
            Self::ForEach(child) => child.span(),
            Self::Sacrifice(child) => child.span(),
            Self::Reveal(child) => child.span(),
            Self::LookAt(child) => child.span(),
            Self::Counter(child) => child.span(),
            Self::Mill(child) => child.span(),
        }
    }
}

impl Default for PlayerAction {
    fn default() -> Self {
        Self::Destroy(Default::default())
    }
}
