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
    /* Appended last so that no already-exported node kind id moves.
     *
     * "you may pay {3}. if you do, proliferate twice." (Ezuri, Stalker of Spheres),
     * "as ~ enters, you may pay 3 life." Paying is normally what a *cost* is made of, and
     * `rules/cost/` builds it there; these two variants are the other place Oracle text puts it,
     * as an instruction the effect gives the player. The deed nodes are the very same
     * [`crate::ability_tree::deed::pay_mana::PayMana`] and
     * [`crate::ability_tree::deed::pay_life::PayLife`] the cost position builds, because neither
     * is parameterised by the deed form: a payment names its payer with a bare noun phrase in
     * both positions, and in the imperative it names none at all. */
    PayMana(crate::ability_tree::deed::pay_mana::PayMana),
    PayLife(crate::ability_tree::deed::pay_life::PayLife),
    /// Any one of the actions above, with its choice made by chance: "discard a card at
    /// random", "choose an opponent at random".
    AtRandom(crate::ability_tree::at_random::AtRandom<Self>),
    ChoosePlayer(crate::ability_tree::deed::choose_player::ChoosePlayerActive),
    /// "attach target Equipment to target creature" -- appended last so that no already-exported
    /// node kind id moves.
    Attach(crate::ability_tree::deed::attach::AttachActive),
    /// "proliferate.", "populate.", "venture into the dungeon." -- a keyword action that takes no
    /// argument at all. Appended last so that no already-exported node kind id moves.
    StandaloneKeywordAction(crate::ability_tree::deed::standalone_keyword_action::StandaloneKeywordActionActive),
    /// "you become the monarch.", "the ring tempts you." -- a fixed sentence naming every
    /// participant itself. Appended last so that no already-exported node kind id moves.
    FixedPlayerAction(crate::ability_tree::deed::fixed_player_action::FixedPlayerAction),
    /// "it explores.", "target creature you control connives." -- a keyword action performed by a
    /// creature rather than by a player. It sits here, among the player actions, for the same
    /// reason [`Self::DealDamages`] does: the sentence is an instruction the effect gives, and the
    /// subject it names happens to be an object rather than the player reading it. Appended last
    /// so that no already-exported node kind id moves.
    CreatureKeywordAction(crate::ability_tree::deed::creature_keyword_action::CreatureKeywordActionActive),
    /// "copy target instant or sorcery spell.", "when you cast this spell, copy it." -- the stack
    /// sibling of [`Self::Counter`], sitting beside it for the same reason. Appended last so that
    /// no already-exported node kind id moves.
    Copy(crate::ability_tree::deed::copy::CopyActive),
    /// "you may choose new targets for the copy.", "• you may choose new targets for target
    /// spell." -- the instruction that retargets something already on the stack. It sits here
    /// rather than being a statement of its own because the sentence names a subject and an
    /// object like any other instruction, so the "`<player>` may `<imperative list>`" shape reads
    /// it without a rule of its own. Appended last so that no already-exported node kind id
    /// moves.
    ChooseNewTargets(crate::ability_tree::deed::choose_new_targets::ChooseNewTargetsActive),
    /// "{1}{R}: Level 2" -- the effect of a Class's level-up activated ability [CR 717.2]. It is
    /// a player action, rather than only a deed, because that is the one route an active deed has
    /// to a statement; it sits here beside [`Self::Regenerate`], which is likewise a thing that
    /// happens to a permanent rather than something a player does. Appended last so that no
    /// already-exported node kind id moves.
    BecomeLevel(crate::ability_tree::deed::become_level::BecomeLevelActive),
    /// "you may pay {E}{E}{E}." -- the counter payment said as an instruction rather than as a
    /// cost, the sibling of [`Self::PayMana`] and [`Self::PayLife`] and for the same reason.
    /// Appended last so that no already-exported node kind id moves.
    PayCounters(crate::ability_tree::deed::pay_counters::PayCounters),
    /// "you may tap or untap target creature." -- one instruction among several, with the object
    /// they share written once after the lot.
    ///
    /// The instruction sibling of `Deed::OneAmong`, which is the same choice on the event side
    /// ("whenever ~ enters or attacks"), and recursive through this enum exactly as
    /// [`Self::AtRandom`] is. Appended last so that no already-exported node kind id moves.
    OneAmong(crate::ability_tree::object::OneAmong<Self>),
}

impl Default for PlayerAction {
    fn default() -> Self {
        Self::Destroy(Default::default())
    }
}
