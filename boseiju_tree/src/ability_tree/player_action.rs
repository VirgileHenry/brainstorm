pub mod for_each;
pub mod generate_continuous_effect;
pub mod generate_delayed_triggered_ability;
pub mod modal;

/// All actions players can take.
///
/// This is a sublist of the deeds in the active form, acting
/// as a barrier to prevent any deed from being a player action.
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "player action", label = "player action:")]
pub enum PlayerAction {
    AddMana(crate::ability_tree::deed::add_mana::AddManaActive),
    CreateToken(crate::ability_tree::deed::create_token::CreateTokenActive),
    DealDamages(crate::ability_tree::deed::deal_damages::DealDamagesActive),
    Destroy(crate::ability_tree::deed::destroy::DestroyActive),
    Discard(crate::ability_tree::deed::discard::DiscardActive),
    Draw(crate::ability_tree::deed::draw::DrawActive),
    GainLife(crate::ability_tree::deed::gain_life::GainLifeActive),
    GetCounters(crate::ability_tree::deed::get_counters::GetCountersActive),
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
    Scry(crate::ability_tree::deed::scry::ScryActive),
    Surveil(crate::ability_tree::deed::surveil::SurveilActive),
    Investigate(crate::ability_tree::deed::investigate::InvestigateActive),
    Amass(crate::ability_tree::deed::amass::AmassActive),
    Discover(crate::ability_tree::deed::discover::DiscoverActive),
    Recruit(crate::ability_tree::deed::recruit::RecruitActive),
    RemoveCounters(crate::ability_tree::deed::remove_counters::RemoveCountersActive),
    GenerateDelayedTriggeredAbility(generate_delayed_triggered_ability::GenerateDelayedTriggeredAbility),
    Shuffle(crate::ability_tree::deed::shuffle::ShuffleActive),
    Regenerate(crate::ability_tree::deed::regenerate::RegenerateActive),
    Choose(crate::ability_tree::deed::choose::ChooseActive),
}

impl Default for PlayerAction {
    fn default() -> Self {
        Self::Destroy(Default::default())
    }
}
