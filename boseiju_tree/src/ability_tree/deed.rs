pub mod form;

pub mod add_mana;
pub mod amass;
pub mod attach;
pub mod attack;
pub mod become_level;
pub mod becomes_blocked;
pub mod becomes_the_target;
pub mod blocks;
pub mod cast;
pub mod choose;
pub mod choose_new_targets;
pub mod choose_player;
pub mod copy;
pub mod counter;
pub mod create_token;
pub mod creature_keyword_action;
pub mod deal_damages;
pub mod destroy;
pub mod discard;
pub mod discover;
pub mod draw;
pub mod etb;
pub mod fixed_player_action;
pub mod gain_life;
pub mod get_counters;
pub mod investigate;
pub mod look_at;
pub mod lose_life;
pub mod ltb;
pub mod mana_cost_waiver;
pub mod mill;
pub mod move_card;
pub mod pay_counters;
pub mod pay_life;
pub mod pay_mana;
pub mod play;
pub mod put_counters;
pub mod recruit;
pub mod regenerate;
pub mod remove_counters;
pub mod reveal;
pub mod sacrifice;
pub mod scry;
pub mod search;
pub mod shuffle;
pub mod standalone_keyword_action;
pub mod surveil;
pub mod tap;
pub mod turn_face_up;
pub mod untap;

use crate::MAX_CHILDREN_PER_NODE;
use crate::Node;

/// A deed is an elementary thing that happens in a game.
///
/// It can either be seen as an event to be listened to, or as an instruction for the player.
/// The idea of the deed node is to regroup both passive and active form of events, to avoid repetition.
///
/// The deed node is generic over the form, so that they both exist.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Deed<F>
where
    F: form::DeedForm,
{
    AddMana(add_mana::AddMana<F::Quantifier>),
    Attack(attack::Attack<F::Quantifier>),
    Cast(cast::Cast<F::Quantifier>),
    CreateToken(create_token::CreateToken<F::Quantifier>),
    DealDamages(deal_damages::DealDamages<F::Quantifier>),
    Destroy(destroy::Destroy<F::Quantifier>),
    Discard(discard::Discard<F::Quantifier>),
    Draw(draw::Draw<F::Quantifier>),
    Etb(etb::EntersTheBattlefield),
    Ltb(ltb::LeavesTheBattlefield),
    GainLife(gain_life::GainLife<F::Quantifier>),
    GetCounters(get_counters::GetCounters<F::Quantifier>),
    MoveCard(move_card::MoveCard<F::Quantifier>),
    PayLife(pay_life::PayLife),
    PayMana(pay_mana::PayMana),
    PutCounters(put_counters::PutCounters<F::Quantifier>),
    Sacrifice(sacrifice::Sacrifice<F::Quantifier>),
    Search(search::Search<F::Quantifier>),
    Tap(tap::Tap<F::Quantifier>),
    Untap(untap::Untap<F::Quantifier>),
    /// A deed that is any one among several deeds, as in
    /// "whenever ~ enters or attacks".
    OneAmong(crate::ability_tree::object::OneAmong<Self>),
    TurnFaceUp(turn_face_up::TurnFaceUp<F::Quantifier>),
    LoseLife(lose_life::LoseLife<F::Quantifier>),
    Reveal(reveal::Reveal<F::Quantifier>),
    LookAt(look_at::LookAt<F::Quantifier>),
    Counter(counter::Counter<F::Quantifier>),
    Mill(mill::Mill<F::Quantifier>),
    Blocks(blocks::Blocks<F::Quantifier>),
    BecomesBlocked(becomes_blocked::BecomesBlocked<F::Quantifier>),
    Scry(scry::Scry<F::Quantifier>),
    Surveil(surveil::Surveil<F::Quantifier>),
    Investigate(investigate::Investigate<F::Quantifier>),
    Amass(amass::Amass<F::Quantifier>),
    Discover(discover::Discover<F::Quantifier>),
    Recruit(recruit::Recruit<F::Quantifier>),
    RemoveCounters(remove_counters::RemoveCounters<F::Quantifier>),
    Shuffle(shuffle::Shuffle<F::Quantifier>),
    Regenerate(regenerate::Regenerate<F::Quantifier>),
    IsDealtDamages(deal_damages::IsDealtDamages<F::Quantifier>),
    Choose(choose::Choose<F::Quantifier>),
    Play(play::Play<F::Quantifier>),
    /// Any one of the deeds above, performed "at random".
    AtRandom(crate::ability_tree::at_random::AtRandom<Self>),
    ChoosePlayer(choose_player::ChoosePlayer<F::Quantifier>),
    /// "whenever this creature becomes the target of a spell or ability" -- the passive-only
    /// twin of `BecomesBlocked`, appended last so that no existing deed id moves.
    BecomesTheTarget(becomes_the_target::BecomesTheTarget<F::Quantifier>),
    /// "attach target Equipment to target creature" -- appended last so that no existing deed id
    /// moves.
    Attach(attach::Attach<F::Quantifier>),
    /// "proliferate.", "populate.", "venture into the dungeon." -- any keyword action that takes
    /// no argument, the keyword itself being the deed's only data. Appended last so that no
    /// existing deed id moves.
    StandaloneKeywordAction(standalone_keyword_action::StandaloneKeywordAction<F::Quantifier>),
    /// "you become the monarch.", "the ring tempts you." -- a fixed sentence that names every
    /// participant itself, so it carries no child and is not parameterised by the deed form
    /// either. Appended last so that no existing deed id moves.
    FixedPlayerAction(fixed_player_action::FixedPlayerAction),
    /// "it explores.", "target creature you control connives." -- a keyword action whose only
    /// participant is the creature performing it. Appended last so that no existing deed id
    /// moves.
    CreatureKeywordAction(creature_keyword_action::CreatureKeywordAction<F::Quantifier>),
    /// "copy target instant or sorcery spell.", "whenever you copy a spell" -- the stack sibling
    /// of `Counter`, taking the same spell reference and naming the same two participants.
    /// Appended last so that no existing deed id moves.
    Copy(copy::Copy<F::Quantifier>),
    /// "you may choose new targets for the copy.", "you may choose new targets for target spell."
    /// -- the deed that retargets something already on the stack, which almost always follows a
    /// `Copy` effect. Appended last so that no existing deed id moves.
    ChooseNewTargets(choose_new_targets::ChooseNewTargets<F::Quantifier>),
    /// "{1}{R}: Level 2", "when this Class becomes level 2" -- a Class permanent reaching one of
    /// its levels [CR 717]. Appended last so that no existing deed id moves.
    BecomeLevel(become_level::BecomeLevel<F::Quantifier>),
}

impl<F> crate::Node for Deed<F>
where
    F: form::DeedForm,
{
    fn node_id(&self) -> crate::NodeKind {
        crate::NodeKind::Deed
    }

    fn children(&self) -> arrayvec::ArrayVec<&dyn Node, MAX_CHILDREN_PER_NODE> {
        let mut children = arrayvec::ArrayVec::new_const();
        match self {
            Self::AddMana(child) => children.push(child as &dyn Node),
            Self::Attack(child) => children.push(child as &dyn Node),
            Self::Cast(child) => children.push(child as &dyn Node),
            Self::CreateToken(child) => children.push(child as &dyn Node),
            Self::DealDamages(child) => children.push(child as &dyn Node),
            Self::Destroy(child) => children.push(child as &dyn Node),
            Self::Discard(child) => children.push(child as &dyn Node),
            Self::Draw(child) => children.push(child as &dyn Node),
            Self::Etb(child) => children.push(child as &dyn Node),
            Self::Ltb(child) => children.push(child as &dyn Node),
            Self::GainLife(child) => children.push(child as &dyn Node),
            Self::GetCounters(child) => children.push(child as &dyn Node),
            Self::MoveCard(child) => children.push(child as &dyn Node),
            Self::PayLife(child) => children.push(child as &dyn Node),
            Self::PayMana(child) => children.push(child as &dyn Node),
            Self::PutCounters(child) => children.push(child as &dyn Node),
            Self::Sacrifice(child) => children.push(child as &dyn Node),
            Self::Search(child) => children.push(child as &dyn Node),
            Self::Tap(child) => children.push(child as &dyn Node),
            Self::Untap(child) => children.push(child as &dyn Node),
            Self::OneAmong(child) => children.push(child as &dyn Node),
            Self::TurnFaceUp(child) => children.push(child as &dyn Node),
            Self::LoseLife(child) => children.push(child as &dyn Node),
            Self::Reveal(child) => children.push(child as &dyn Node),
            Self::LookAt(child) => children.push(child as &dyn Node),
            Self::Counter(child) => children.push(child as &dyn Node),
            Self::Mill(child) => children.push(child as &dyn Node),
            Self::Blocks(child) => children.push(child as &dyn Node),
            Self::BecomesBlocked(child) => children.push(child as &dyn Node),
            Self::Scry(child) => children.push(child as &dyn Node),
            Self::Surveil(child) => children.push(child as &dyn Node),
            Self::Investigate(child) => children.push(child as &dyn Node),
            Self::Amass(child) => children.push(child as &dyn Node),
            Self::Discover(child) => children.push(child as &dyn Node),
            Self::Recruit(child) => children.push(child as &dyn Node),
            Self::RemoveCounters(child) => children.push(child as &dyn Node),
            Self::Shuffle(child) => children.push(child as &dyn Node),
            Self::Regenerate(child) => children.push(child as &dyn Node),
            Self::IsDealtDamages(child) => children.push(child as &dyn Node),
            Self::Choose(child) => children.push(child as &dyn Node),
            Self::Play(child) => children.push(child as &dyn Node),
            Self::AtRandom(child) => children.push(child as &dyn Node),
            Self::ChoosePlayer(child) => children.push(child as &dyn Node),
            Self::BecomesTheTarget(child) => children.push(child as &dyn Node),
            Self::Attach(child) => children.push(child as &dyn Node),
            Self::StandaloneKeywordAction(child) => children.push(child as &dyn Node),
            Self::FixedPlayerAction(child) => children.push(child as &dyn Node),
            Self::CreatureKeywordAction(child) => children.push(child as &dyn Node),
            Self::Copy(child) => children.push(child as &dyn Node),
            Self::ChooseNewTargets(child) => children.push(child as &dyn Node),
            Self::BecomeLevel(child) => children.push(child as &dyn Node),
        }
        children
    }

    fn display(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "deed ({}):", F::FORM_NAME)?;
        out.push_final_branch()?;
        match self {
            Self::AddMana(child) => child.display(out)?,
            Self::Attack(child) => child.display(out)?,
            Self::Cast(child) => child.display(out)?,
            Self::CreateToken(child) => child.display(out)?,
            Self::DealDamages(child) => child.display(out)?,
            Self::Destroy(child) => child.display(out)?,
            Self::Discard(child) => child.display(out)?,
            Self::Draw(child) => child.display(out)?,
            Self::Etb(child) => child.display(out)?,
            Self::Ltb(child) => child.display(out)?,
            Self::GainLife(child) => child.display(out)?,
            Self::GetCounters(child) => child.display(out)?,
            Self::MoveCard(child) => child.display(out)?,
            Self::PayLife(child) => child.display(out)?,
            Self::PayMana(child) => child.display(out)?,
            Self::PutCounters(child) => child.display(out)?,
            Self::Sacrifice(child) => child.display(out)?,
            Self::Search(child) => child.display(out)?,
            Self::Tap(child) => child.display(out)?,
            Self::Untap(child) => child.display(out)?,
            Self::OneAmong(child) => child.display(out)?,
            Self::TurnFaceUp(child) => child.display(out)?,
            Self::LoseLife(child) => child.display(out)?,
            Self::Reveal(child) => child.display(out)?,
            Self::LookAt(child) => child.display(out)?,
            Self::Counter(child) => child.display(out)?,
            Self::Mill(child) => child.display(out)?,
            Self::Blocks(child) => child.display(out)?,
            Self::BecomesBlocked(child) => child.display(out)?,
            Self::Scry(child) => child.display(out)?,
            Self::Surveil(child) => child.display(out)?,
            Self::Investigate(child) => child.display(out)?,
            Self::Amass(child) => child.display(out)?,
            Self::Discover(child) => child.display(out)?,
            Self::Recruit(child) => child.display(out)?,
            Self::RemoveCounters(child) => child.display(out)?,
            Self::Shuffle(child) => child.display(out)?,
            Self::Regenerate(child) => child.display(out)?,
            Self::IsDealtDamages(child) => child.display(out)?,
            Self::Choose(child) => child.display(out)?,
            Self::Play(child) => child.display(out)?,
            Self::AtRandom(child) => child.display(out)?,
            Self::ChoosePlayer(child) => child.display(out)?,
            Self::BecomesTheTarget(child) => child.display(out)?,
            Self::Attach(child) => child.display(out)?,
            Self::StandaloneKeywordAction(child) => child.display(out)?,
            Self::FixedPlayerAction(child) => child.display(out)?,
            Self::CreatureKeywordAction(child) => child.display(out)?,
            Self::Copy(child) => child.display(out)?,
            Self::ChooseNewTargets(child) => child.display(out)?,
            Self::BecomeLevel(child) => child.display(out)?,
        }
        out.pop_branch();
        Ok(())
    }

    fn node_tag(&self) -> &'static str {
        "deed"
    }
}

#[cfg(feature = "spanned_tree")]
impl<F> boseiju_span::Spanned for Deed<F>
where
    F: form::DeedForm,
{
    fn span(&self) -> boseiju_span::Span {
        match self {
            Self::AddMana(child) => child.span(),
            Self::Attack(child) => child.span(),
            Self::Cast(child) => child.span(),
            Self::CreateToken(child) => child.span(),
            Self::DealDamages(child) => child.span(),
            Self::Destroy(child) => child.span(),
            Self::Discard(child) => child.span(),
            Self::Draw(child) => child.span(),
            Self::Etb(child) => child.span(),
            Self::Ltb(child) => child.span(),
            Self::GainLife(child) => child.span(),
            Self::GetCounters(child) => child.span(),
            Self::MoveCard(child) => child.span(),
            Self::PayLife(child) => child.span(),
            Self::PayMana(child) => child.span(),
            Self::PutCounters(child) => child.span(),
            Self::Sacrifice(child) => child.span(),
            Self::Search(child) => child.span(),
            Self::Tap(child) => child.span(),
            Self::Untap(child) => child.span(),
            Self::OneAmong(child) => child.span(),
            Self::TurnFaceUp(child) => child.span(),
            Self::LoseLife(child) => child.span(),
            Self::Reveal(child) => child.span(),
            Self::LookAt(child) => child.span(),
            Self::Counter(child) => child.span(),
            Self::Mill(child) => child.span(),
            Self::Blocks(child) => child.span(),
            Self::BecomesBlocked(child) => child.span(),
            Self::Scry(child) => child.span(),
            Self::Surveil(child) => child.span(),
            Self::Investigate(child) => child.span(),
            Self::Amass(child) => child.span(),
            Self::Discover(child) => child.span(),
            Self::Recruit(child) => child.span(),
            Self::RemoveCounters(child) => child.span(),
            Self::Shuffle(child) => child.span(),
            Self::Regenerate(child) => child.span(),
            Self::IsDealtDamages(child) => child.span(),
            Self::Choose(child) => child.span(),
            Self::Play(child) => child.span(),
            Self::AtRandom(child) => child.span(),
            Self::ChoosePlayer(child) => child.span(),
            Self::BecomesTheTarget(child) => child.span(),
            Self::Attach(child) => child.span(),
            Self::StandaloneKeywordAction(child) => child.span(),
            Self::FixedPlayerAction(child) => child.span(),
            Self::CreatureKeywordAction(child) => child.span(),
            Self::Copy(child) => child.span(),
            Self::ChooseNewTargets(child) => child.span(),
            Self::BecomeLevel(child) => child.span(),
        }
    }
}

impl<F> Default for Deed<F>
where
    F: form::DeedForm,
{
    fn default() -> Self {
        Self::Cast(Default::default())
    }
}

pub type ActiveFormDeed = Deed<form::ActiveForm>;
pub type PassiveFormDeed = Deed<form::PassiveForm>;
