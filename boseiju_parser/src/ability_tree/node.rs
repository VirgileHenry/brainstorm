use boseiju_lexer::terminal::CounterKind;
use boseiju_lexer::terminal::CreatureSubtype;
use boseiju_lexer::terminal::ForwardDuration;
use boseiju_tree::AbilityTree;
use boseiju_tree::ability_tree::ability::ability_word::ExpandedAbilityWord;
use boseiju_tree::ability_tree::ability::activated::ActivationRestriction;
use boseiju_tree::ability_tree::ability::keyword_ability::ProtectionQuality;
use boseiju_tree::ability_tree::ability::level_band::LevelBandAbility;
use boseiju_tree::ability_tree::ability::level_band::LevelRange;
use boseiju_tree::ability_tree::ability::saga_chapter::SagaChapters;
use boseiju_tree::ability_tree::ability::spell::SpellAbility;
use boseiju_tree::ability_tree::ability::statik::cost_modification_effect::CostModification;
use boseiju_tree::ability_tree::ability::statik::cost_modification_effect::CostModificationEffect;
use boseiju_tree::ability_tree::ability::triggered::TriggerCondition;
use boseiju_tree::ability_tree::ability::{Ability, KeywordAbility, WrittenAbility};
use boseiju_tree::ability_tree::action::CreatureAction;
use boseiju_tree::ability_tree::card_mods::CardGainsAbilitiesEffect;
use boseiju_tree::ability_tree::characteristic::Characteristic;
use boseiju_tree::ability_tree::colors::Colors;
use boseiju_tree::ability_tree::conditional::Condition;
use boseiju_tree::ability_tree::continuous_effect::ContinuousEffect;
use boseiju_tree::ability_tree::continuous_effect::ContinuousEffectKind;
use boseiju_tree::ability_tree::continuous_effect::gain_control::GainControlEffect;
use boseiju_tree::ability_tree::continuous_effect::prevent_damage::PreventDamageEffect;
use boseiju_tree::ability_tree::continuous_effect::prevent_damage::PreventedDamageAmount;
use boseiju_tree::ability_tree::cost::AtomicCost;
use boseiju_tree::ability_tree::cost::Cost;
use boseiju_tree::ability_tree::cost::LoyaltyCost;
use boseiju_tree::ability_tree::deed;
use boseiju_tree::ability_tree::event::Event;
use boseiju_tree::ability_tree::imperative::Imperative;
use boseiju_tree::ability_tree::imperative_list::ImperativeList;
use boseiju_tree::ability_tree::mana_cost::ManaCost;
use boseiju_tree::ability_tree::number::{GameStateNumber, Number, XDefinition};
use boseiju_tree::ability_tree::object::kind::*;
use boseiju_tree::ability_tree::object::specified_object::*;
use boseiju_tree::ability_tree::object::*;
use boseiju_tree::ability_tree::object_mods::ObjectModsEffect;
use boseiju_tree::ability_tree::object_mods::object_mod::ObjectSetChosenCharacteristic;
use boseiju_tree::ability_tree::object_mods::object_mod::ObjectSetLandType;
use boseiju_tree::ability_tree::player::ActivePlayerKind;
use boseiju_tree::ability_tree::player::ActivePlayerReference;
use boseiju_tree::ability_tree::player::PassivePlayerReference;
use boseiju_tree::ability_tree::player_action::PlayerAction;
use boseiju_tree::ability_tree::player_mods::PlayerGainsAbilitiesEffect;
use boseiju_tree::ability_tree::power_toughness::PowerToughness;
use boseiju_tree::ability_tree::power_toughness::PowerToughnessModifiers;
use boseiju_tree::ability_tree::quantifier::ActiveQuantifier;
use boseiju_tree::ability_tree::quantifier::PassiveQuantifier;
use boseiju_tree::ability_tree::replacement_effect::ReplacementEffect;
use boseiju_tree::ability_tree::spell_mods::SpellGainsAbilitiesEffect;
use boseiju_tree::ability_tree::statement::Statement;
use boseiju_tree::ability_tree::time::StepOrPhase;
use boseiju_tree::ability_tree::time::{IncomingInstant, RecurrentInstant};
use boseiju_tree::ability_tree::type_line::TypeLine;
use boseiju_tree::ability_tree::zone::ZoneReference;
use boseiju_tree::card::layout::TokenLayout;

/// Since this can carry entire ability trees, we need to box the biggest variants.
/// Otherwise, this can easily blow up the stack when attempting to store multiple of them.
/// Current size is 112 bytes, let's try to keep it around here ?
#[derive(idris_derive::Idris)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParserNode {
    Ability {
        ability: Ability,
    },
    AbilityTree {
        tree: AbilityTree,
    },
    AbilityWord {
        ability_word: ExpandedAbilityWord,
    },
    ActivationRestriction {
        restriction: ActivationRestriction,
    },
    /// One "only ..." clause of an activation instruction, without the "activate" that
    /// introduces the sentence: the "only as a sorcery" of "activate only as a sorcery." and
    /// the "only once each turn" of "activate only during your turn and only once each turn."
    ///
    /// Kept apart from [`Self::ActivationRestriction`], which is the whole sentence, because
    /// the second and later clauses of a conjunction are written without the verb. Reading a
    /// clause on its own means every clause wording combines with every other for free, and
    /// means a new wording is one rule here rather than one per position it can take.
    ActivationRestrictionClause {
        restriction: ActivationRestriction,
    },
    AffectedThisWaySpecifier {
        specifier: boseiju_tree::ability_tree::object::AffectedByDeed,
    },
    AnotherSpecifier {
        specifier: AnotherObjectSpecifier,
    },
    /// The type line an animation effect gives an object: the "Golem artifact creature" of
    /// "{2}: this artifact becomes a 3/6 Golem artifact creature until end of turn."
    ///
    /// The sibling of [`Self::CreatureTokenTypeLine`], which is the same phrase with the word
    /// "token" at the end of it. The two are kept apart because that word is what says the
    /// object described is brought into existence rather than an object already on the
    /// battlefield being changed, and because the token wording is a `TokenLayout` while this
    /// one is one modification of an [`ObjectModsEffect`].
    AnimatedTypeLine {
        type_line: TypeLine,
    },
    /// The whole complement of an animation: the "3/6 Golem artifact creature with trample" of
    /// "{2}: this artifact becomes a 3/6 Golem artifact creature with trample."
    ///
    /// It is already the list of modifications the effect applies -- a set power and toughness,
    /// the type line, the colors when the phrase names any, the abilities when it ends in
    /// "with" -- so the rules that read the subject and the verb only have to hand it over.
    /// Written as its own node rather than as an [`Self::ObjectModClauses`] because that node
    /// reaches the subject rule without a verb, and "target land a 3/3 creature" is not a
    /// sentence.
    ObjectAnimation {
        modifications: boseiju_tree::HeapArrayVec<
            boseiju_tree::ability_tree::object_mods::object_mod::ObjectMod,
            { boseiju_tree::ability_tree::object_mods::MAX_OBJECT_MODIFICATIONS },
        >,
    },
    ArtifactActive {
        artifact: ActiveArtifact,
    },
    ArtifactKind {
        artifact: ArtifactKind,
    },
    ArtifactPassive {
        artifact: PassiveArtifact,
    },
    ArtifactSpecifier {
        specifier: ArtifactSpecifier,
    },
    ArtifactSpecifiers {
        specifiers: Specifiers<ArtifactSpecifier>,
    },
    AtomicCost {
        cost: AtomicCost,
    },
    /// The "attached to a creature" of "destroy target Aura attached to a creature": the
    /// attachment written after the noun it restricts, before it is lifted into the specifier
    /// enum of whichever family the noun belongs to.
    AttachedToSpecifier {
        specifier: AttachedToSpecifier,
    },
    CardActive {
        card: ActiveCard,
    },
    CardGainsAbilitiesEffect {
        effect: CardGainsAbilitiesEffect,
    },
    CardKind {
        card: CardKind,
    },
    CardPassive {
        card: PassiveCard,
    },
    CardSpecifier {
        specifier: CardSpecifier,
    },
    CardSpecifiers {
        specifiers: Specifiers<CardSpecifier>,
    },
    Characteristic {
        characteristic: Characteristic,
    },
    ChosenCharacteristicSpecifier {
        specifier: ChosenCharacteristicSpecifier,
    },
    ChoiceSpecifier {
        specifier: ChoiceSpecifier,
    },
    Colors {
        colors: Colors,
    },
    ColorSpecifier {
        specifier: ColorSpecifier,
    },
    Condition {
        condition: Condition,
    },
    ContinuousEffect {
        effect: ContinuousEffect,
    },
    ContinuousEffectKind {
        kind: ContinuousEffectKind,
    },
    ControlSpecifier {
        specifier: ControlSpecifier,
    },
    ControllerReference {
        controller: ControllerReference,
    },
    Cost {
        cost: Cost,
    },
    CostModification {
        cost_modification: CostModification,
    },
    CostModificationEffect {
        cost_modification: CostModificationEffect,
    },
    CopiedSpell {
        spell: deed::copy::CopiedSpell,
    },
    CounteredSpell {
        spell: deed::counter::CounteredSpell,
    },
    /// "`<number>` `<counter>`", the amount and kind of counters a permanent is given: "a finality
    /// counter", "two +1/+1 counters". Every clause that puts counters on something spells this
    /// phrase, so it is a node rather than a run of tokens each of those rules has to generate
    /// over all 504 counter kinds itself.
    CounterOnPermanent {
        counters: deed::put_counters::CounterOnPermanent,
    },
    CounterSpecifier {
        specifier: CounterSpecifier,
    },
    CreatedTokenKind {
        kind: deed::create_token::CreatedTokenKind,
    },
    CreatureAction {
        action: CreatureAction,
    },
    CreatureActive {
        creature: ActiveCreature,
    },
    CreatureKind {
        creature: CreatureKind,
    },
    CreaturePassive {
        creature: PassiveCreature,
    },
    CreatureSpecifier {
        specifier: CreatureSpecifier,
    },
    CreatureSpecifiers {
        specifiers: Specifiers<CreatureSpecifier>,
    },
    CreatureStateSpecifier {
        specifier: CreatureStateSpecifier,
    },
    CreatureSubtype {
        subtype: CreatureSubtype,
    },
    CreatureTokenTypeLine {
        type_line: TypeLine,
    },
    DamageReceiver {
        receiver: DamageReceiver,
    },
    DamageReceiverKind {
        receiver: DamageReceiverKind,
    },
    DeedActiveForm {
        deed: deed::ActiveFormDeed,
    },
    /// An active deed whose subject is not written next to its verb, because it is
    /// shared with the deed it is enumerated with: the bare "block" of "this
    /// creature can't attack or block". Its own subject is the anaphoric
    /// "previously mentionned" reference, and the only rule that consumes it is the
    /// "<forbidden deed> or <shared subject deed>" one among, so that a bare verb
    /// can never stand as a deed on its own. It is the active-form twin of
    /// [`Self::DeedPassiveFormSharedSubject`].
    DeedActiveFormSharedSubject {
        deed: deed::ActiveFormDeed,
    },
    /// The deed a "can't" clause forbids, as in "this creature can't block".
    ///
    /// It sits between the "<subject> can't <verb>" rules that build it and the
    /// [`boseiju_tree::ability_tree::continuous_effect::modify_rules::DeedCantHappenEffect`]
    /// that wraps it. Naming the clause is what lets the enumeration
    /// "<subject> can't <verb> or <verb>" be a single rule over every verb instead
    /// of one rule per pair of verbs.
    DeedCantHappen {
        deed: deed::ActiveFormDeed,
    },
    DeedAddManaActive {
        deed: deed::add_mana::AddManaActive,
    },
    DeedAddManaPassive {
        deed: deed::add_mana::AddManaPassive,
    },
    DeedAttackActive {
        deed: deed::attack::AttackActive,
    },
    DeedAttackPassive {
        deed: deed::attack::AttackPassive,
    },
    DeedAttachActive {
        deed: deed::attach::AttachActive,
    },
    DeedBecomeLevelActive {
        deed: deed::become_level::BecomeLevelActive,
    },
    DeedBecomeLevelPassive {
        deed: deed::become_level::BecomeLevelPassive,
    },
    DeedBecomesBlockedActive {
        deed: deed::becomes_blocked::BecomesBlockedActive,
    },
    DeedBecomesBlockedPassive {
        deed: deed::becomes_blocked::BecomesBlockedPassive,
    },
    DeedBecomesTheTargetActive {
        deed: deed::becomes_the_target::BecomesTheTargetActive,
    },
    DeedBecomesTheTargetPassive {
        deed: deed::becomes_the_target::BecomesTheTargetPassive,
    },
    DeedBlocksActive {
        deed: deed::blocks::BlocksActive,
    },
    DeedBlocksPassive {
        deed: deed::blocks::BlocksPassive,
    },
    DeedCastActive {
        deed: deed::cast::CastActive,
    },
    DeedCastPassive {
        deed: deed::cast::CastPassive,
    },
    DeedChooseActive {
        deed: deed::choose::ChooseActive,
    },
    DeedChoosePassive {
        deed: deed::choose::ChoosePassive,
    },
    /// "choose an opponent", "each player chooses a player": the deed that picks a
    /// *player*, as opposed to [`Self::DeedChooseActive`], which picks a characteristic.
    DeedChoosePlayerActive {
        deed: deed::choose_player::ChoosePlayerActive,
    },
    DeedChoosePlayerPassive {
        deed: deed::choose_player::ChoosePlayerPassive,
    },
    DeedCounterActive {
        deed: deed::counter::CounterActive,
    },
    DeedCounterPassive {
        deed: deed::counter::CounterPassive,
    },
    DeedCopyActive {
        deed: deed::copy::CopyActive,
    },
    /// "choose new targets for the copy", "choose new targets for target spell" -- the deed that
    /// retargets something already on the stack.
    DeedChooseNewTargetsActive {
        deed: deed::choose_new_targets::ChooseNewTargetsActive,
    },
    /// "the copy", "the copies", "that copy", "those copies", "target spell" -- what a
    /// `DeedChooseNewTargetsActive` retargets.
    RetargetedObject {
        retargeted: deed::choose_new_targets::RetargetedObject,
    },
    DeedCopyPassive {
        deed: deed::copy::CopyPassive,
    },
    DeedPassiveForm {
        deed: deed::PassiveFormDeed,
    },
    /// A passive deed whose subject is not written next to its verb, because it is
    /// shared with the deed it is enumerated with: the bare "attacks" of
    /// "whenever ~ enters or attacks". Its own subject is the anaphoric
    /// "previously mentionned" reference, and the only rule that consumes it is the
    /// "<passive deed> or <shared subject deed>" one among, so that a bare verb can
    /// never stand as a deed on its own.
    DeedPassiveFormSharedSubject {
        deed: deed::PassiveFormDeed,
    },
    DeedDealDamagesActive {
        deed: deed::deal_damages::DealDamagesActive,
    },
    DeedDealDamagesPassive {
        deed: deed::deal_damages::DealDamagesPassive,
    },
    /// "<permanent> is dealt damage", the other voice of the deed above. It has no
    /// active twin: the corpus only ever writes it as a trigger condition.
    DeedIsDealtDamagesPassive {
        deed: deed::deal_damages::IsDealtDamagesPassive,
    },
    DeedDestroyActive {
        deed: deed::destroy::DestroyActive,
    },
    DeedDestroyPassive {
        deed: deed::destroy::DestroyPassive,
    },
    DeedDiscardActive {
        deed: deed::discard::DiscardActive,
    },
    DeedDiscardPassive {
        deed: deed::discard::DiscardPassive,
    },
    DeedDrawActive {
        deed: deed::draw::DrawActive,
    },
    DeedDrawPassive {
        deed: deed::draw::DrawPassive,
    },
    DeedCreateTokenActive {
        deed: deed::create_token::CreateTokenActive,
    },
    DeedCreateTokenPassive {
        deed: deed::create_token::CreateTokenPassive,
    },
    DeedEtb {
        deed: deed::etb::EntersTheBattlefield,
    },
    DeedGainLifeActive {
        deed: deed::gain_life::GainLifeActive,
    },
    DeedGainLifePassive {
        deed: deed::gain_life::GainLifePassive,
    },
    DeedGetCountersActive {
        deed: deed::get_counters::GetCountersActive,
    },
    DeedGetCountersPassive {
        deed: deed::get_counters::GetCountersPassive,
    },
    DeedLookAtActive {
        deed: deed::look_at::LookAtActive,
    },
    DeedLookAtPassive {
        deed: deed::look_at::LookAtPassive,
    },
    DeedLoseLifeActive {
        deed: deed::lose_life::LoseLifeActive,
    },
    DeedLoseLifePassive {
        deed: deed::lose_life::LoseLifePassive,
    },
    DeedLtb {
        deed: deed::ltb::LeavesTheBattlefield,
    },
    DeedMillActive {
        deed: deed::mill::MillActive,
    },
    DeedMillPassive {
        deed: deed::mill::MillPassive,
    },
    DeedMoveCardActive {
        deed: deed::move_card::MoveCardActive,
    },
    DeedMoveCardPassive {
        deed: deed::move_card::MoveCardPassive,
    },
    /// "you may pay {E}{E}." said as an instruction rather than as a cost: the imperative twin of
    /// [`Self::PayCounters`], which is the same deed read in cost position.
    DeedPayCountersActive {
        deed: deed::pay_counters::PayCounters,
    },
    /// "pay 3 life" said as an instruction rather than as a cost: the imperative twin of
    /// [`Self::PayLife`], which is the same deed read in cost position.
    DeedPayLifeActive {
        deed: deed::pay_life::PayLife,
    },
    /// "pay {3}" said as an instruction rather than as a cost, the imperative twin of
    /// [`Self::PayMana`]. A node of its own rather than a lift of `PayMana`, because that one
    /// is also built from a bare mana cost with no verb at all -- the "{2}{W}" of an activation
    /// cost -- and a bare mana cost is not an instruction to anyone.
    DeedPayManaActive {
        deed: deed::pay_mana::PayMana,
    },
    DeedPayManaPassive {
        deed: deed::pay_mana::PayMana,
    },
    DeedPlayActive {
        deed: deed::play::PlayActive,
    },
    DeedPlayPassive {
        deed: deed::play::PlayPassive,
    },
    DeedPutCountersActive {
        deed: deed::put_counters::PutCountersActive,
    },
    DeedPutCountersPassive {
        deed: deed::put_counters::PutCountersPassive,
    },
    DeedRevealActive {
        deed: deed::reveal::RevealActive,
    },
    DeedRevealPassive {
        deed: deed::reveal::RevealPassive,
    },
    DeedSacrificeActive {
        deed: deed::sacrifice::SacrificeActive,
    },
    DeedSacrificePassive {
        deed: deed::sacrifice::SacrificePassive,
    },
    DeedInvestigateActive {
        deed: deed::investigate::InvestigateActive,
    },
    DeedInvestigatePassive {
        deed: deed::investigate::InvestigatePassive,
    },
    DeedShuffleActive {
        deed: deed::shuffle::ShuffleActive,
    },
    DeedShufflePassive {
        deed: deed::shuffle::ShufflePassive,
    },
    DeedStandaloneKeywordActionActive {
        deed: deed::standalone_keyword_action::StandaloneKeywordActionActive,
    },
    DeedStandaloneKeywordActionPassive {
        deed: deed::standalone_keyword_action::StandaloneKeywordActionPassive,
    },
    /// "it explores.", "target creature you control connives." -- a keyword action whose only
    /// participant is the creature performing it.
    DeedCreatureKeywordActionActive {
        deed: deed::creature_keyword_action::CreatureKeywordActionActive,
    },
    /// "whenever a creature you control explores", "whenever a creature you control connives".
    DeedCreatureKeywordActionPassive {
        deed: deed::creature_keyword_action::CreatureKeywordActionPassive,
    },
    /// "you become the monarch.", "the ring tempts you." -- one node for both forms, because the
    /// sentence names its own participants and so reads the same whichever side of the grammar
    /// asks for it, exactly as [`Self::DeedPayManaActive`]'s node does.
    DeedFixedPlayerAction {
        deed: deed::fixed_player_action::FixedPlayerAction,
    },
    DeedAmassActive {
        deed: deed::amass::AmassActive,
    },
    DeedAmassPassive {
        deed: deed::amass::AmassPassive,
    },
    DeedDiscoverActive {
        deed: deed::discover::DiscoverActive,
    },
    DeedDiscoverPassive {
        deed: deed::discover::DiscoverPassive,
    },
    DeedRecruitActive {
        deed: deed::recruit::RecruitActive,
    },
    DeedRecruitPassive {
        deed: deed::recruit::RecruitPassive,
    },
    DeedRegenerateActive {
        deed: deed::regenerate::RegenerateActive,
    },
    DeedRemoveCountersActive {
        deed: deed::remove_counters::RemoveCountersActive,
    },
    DeedRemoveCountersPassive {
        deed: deed::remove_counters::RemoveCountersPassive,
    },
    DeedScryActive {
        deed: deed::scry::ScryActive,
    },
    DeedScryPassive {
        deed: deed::scry::ScryPassive,
    },
    DeedSearchActive {
        deed: deed::search::SearchActive,
    },
    DeedSearchPassive {
        deed: deed::search::SearchPassive,
    },
    DeedSurveilActive {
        deed: deed::surveil::SurveilActive,
    },
    DeedSurveilPassive {
        deed: deed::surveil::SurveilPassive,
    },
    DeedTurnFaceUpPassive {
        deed: deed::turn_face_up::TurnFaceUpPassive,
    },
    EnchantmentActive {
        enchantment: ActiveEnchantment,
    },
    EnchantmentKind {
        enchantment: EnchantmentKind,
    },
    EnchantmentPassive {
        enchantment: PassiveEnchantment,
    },
    EnchantmentSpecifier {
        specifier: EnchantmentSpecifier,
    },
    EnchantmentSpecifiers {
        specifiers: Specifiers<EnchantmentSpecifier>,
    },
    Event {
        event: Event,
    },
    ForwardDuration {
        duration: ForwardDuration,
    },
    GainControlEffect {
        effect: GainControlEffect,
    },
    GameStateNumber {
        number: GameStateNumber,
    },
    Imperative {
        imperative: Imperative,
    },
    ImperativeList {
        imperatives: ImperativeList,
    },
    IncomingInstant {
        instant: IncomingInstant,
    },
    KeywordAbility {
        keyword_ability: KeywordAbility,
    },
    LandActive {
        land: ActiveLand,
    },
    LandKind {
        land: LandKind,
    },
    LandPassive {
        land: PassiveLand,
    },
    LandSpecifier {
        specifier: LandSpecifier,
    },
    LandSpecifiers {
        specifiers: Specifiers<LandSpecifier>,
    },
    /// A Level Up creature's level band, read across the newline that separates its range from
    /// its power and toughness. It is its own grammar symbol rather than a
    /// [`ParserNode::Ability`] because a band carries no closing period, so it reaches an
    /// ability tree by a rule of its own. See `D-207`.
    LevelBand {
        band: LevelBandAbility,
    },
    LevelRange {
        range: LevelRange,
    },
    LexerToken(boseiju_lexer::Token),
    LookedAtObject {
        looked_at: deed::look_at::LookedAtObject,
    },
    LoyaltyCost {
        cost: LoyaltyCost,
    },
    ManaCost {
        mana_cost: ManaCost,
    },
    /// The "without paying its mana cost" tail of a cast or a play deed.
    ManaCostWaiver {
        waiver: deed::mana_cost_waiver::ManaCostWaiver,
    },
    ManaToAdd {
        mana: deed::add_mana::ManaToAdd,
    },
    MultipleKeywordAbilities {
        abilities: MultipleKeywordAbilities,
    },
    NonSpecifier {
        specifier: NonSpecifier,
    },
    Number {
        number: Number,
    },
    /// One subject-less modification clause: the "gets +3/-1", "is black" or "loses
    /// flying" of a sentence whose subject is spelled out once and then shared.
    ///
    /// Every family under `rules/object_mods/` can also read its clause with the subject
    /// attached, which is what the single-clause wordings keep doing; this node exists so
    /// that a *second* conjunct has something to be, since "enchanted creature gets +3/-1
    /// and is black." names two modifications of one effect and the direct rules have
    /// nowhere to put the second.
    ObjectModClause {
        modification: boseiju_tree::ability_tree::object_mods::object_mod::ObjectMod,
    },
    /// Two or more [`Self::ObjectModClause`]s joined by "and", waiting for the subject
    /// they all modify.
    ///
    /// Deliberately never built from a single clause: the one-clause sentence already has
    /// a derivation through the direct rules of each family, and keeping this node to the
    /// conjoined readings keeps the two from competing over the same span.
    ObjectModClauses {
        modifications: boseiju_tree::HeapArrayVec<
            boseiju_tree::ability_tree::object_mods::object_mod::ObjectMod,
            { boseiju_tree::ability_tree::object_mods::MAX_OBJECT_MODIFICATIONS },
        >,
    },
    ObjectModsEffect {
        effect: ObjectModsEffect,
    },
    /// The complement of "<permanent> becomes an artifact in addition to its other types",
    /// the card-type sibling of [`Self::ObjectSetLandType`] and [`Self::ObjectSetCreatureType`].
    ObjectSetCardType {
        modification: boseiju_tree::ability_tree::object_mods::object_mod::ObjectSetCardType,
    },
    ObjectSetChosenCharacteristic {
        modification: ObjectSetChosenCharacteristic,
    },
    ObjectSetCreatureType {
        modification: boseiju_tree::ability_tree::object_mods::object_mod::ObjectSetCreatureType,
    },
    ObjectSetLandType {
        modification: ObjectSetLandType,
    },
    /// The complement of "<permanent> is legendary" and of "<permanent> is not legendary",
    /// the supertype sibling of [`Self::ObjectSetCardType`].
    ///
    /// The polarity lives in the node because one of the two ways the text writes it is part of
    /// the complement -- "is **not** legendary" -- where the other is part of the verb --
    /// "**isn't** legendary". The second is applied by the sentence rule with
    /// [`boseiju_tree::ability_tree::object_mods::object_mod::ObjectSetSupertype::negated`].
    ObjectSetSupertype {
        modification: boseiju_tree::ability_tree::object_mods::object_mod::ObjectSetSupertype,
    },
    /// "pay {E}", "pay {E}{E}{E}", "pay six {E}" -- spending the counters a player has, read in
    /// cost position. The imperative twin is [`Self::DeedPayCountersActive`].
    PayCounters {
        deed: deed::pay_counters::PayCounters,
    },
    PayLife {
        deed: deed::pay_life::PayLife,
    },
    PayMana {
        deed: deed::pay_mana::PayMana,
    },
    PermanentActive {
        permanent: ActivePermanent,
    },
    PermanentKind {
        permanent: PermanentKind,
    },
    PermanentPassive {
        permanent: PassivePermanent,
    },
    PermanentSpecifier {
        specifier: PermanentSpecifier,
    },
    PermanentSpecifiers {
        specifiers: Specifiers<PermanentSpecifier>,
    },
    PlaneswalkerKind {
        planeswalker: PlaneswalkerKind,
    },
    PlaneswalkerSpecifiers {
        specifiers: Specifiers<PlaneswalkerSpecifier>,
    },
    PlayerAction {
        action: PlayerAction,
    },
    PlayerActionInModal {
        mode: SpellAbility,
    },
    PlayerActionsInModal {
        modes: PlayerActionsInModal,
    },
    /// An active quantifier the text wrote an "other" into: "another target creature",
    /// "two other target creatures".
    ///
    /// The word contributes a count and an [`AnotherObjectSpecifier`] at once, and the
    /// two land in different places -- the count on the reference, the specifier on the
    /// noun inside it -- so this node carries them together from the quantifier rules,
    /// which know the wording, to the object rules, which know the noun.
    QuantifierActiveOther {
        count: OtherActiveQuantifier,
    },
    PlayerActive {
        player: ActivePlayerReference,
    },
    /// A marker a player either has or does not have, named by the text as a bare noun
    /// phrase: "the city's blessing", "max speed", "the monarch".
    PlayerDesignation {
        designation: boseiju_tree::ability_tree::player::PlayerDesignation,
    },
    /// The sentence that allows a modal action's modes to be chosen more than once,
    /// which the modal action records as a flag rather than as a child of its own.
    SameModeAllowance {
        allowance: SameModeAllowance,
    },
    PlayerGainsAbilitiesEffect {
        effect: PlayerGainsAbilitiesEffect,
    },
    /// A player named by its specifiers alone, with no count of its own: the bare
    /// "player" or "opponent" of "target player or planeswalker", where the single
    /// "target" governs both alternatives. Only the damage receiver kind one among
    /// consumes it, so a bare "player" can never stand as a player reference on its
    /// own -- the counted wordings keep going through [`Self::PlayerActive`].
    PlayerKind {
        kind: ActivePlayerKind,
    },
    PlayerPassive {
        player: PassivePlayerReference,
    },
    PowerToughness {
        power_toughness: PowerToughness,
    },
    PowerToughnessModifiers {
        modifiers: PowerToughnessModifiers,
    },
    PreventDamageEffect {
        effect: PreventDamageEffect,
    },
    PreventedDamageAmount {
        amount: PreventedDamageAmount,
    },
    ProtectionQuality {
        quality: ProtectionQuality,
    },
    PutCounterKind {
        kind: CounterKind,
    },
    ReplacementEffect {
        effect: ReplacementEffect,
    },
    QuantifierActive {
        count: ActiveQuantifier,
    },
    QuantifierPassive {
        count: PassiveQuantifier,
    },
    RecurrentInstant {
        instant: RecurrentInstant,
    },
    RevealedObject {
        revealed: deed::reveal::RevealedObject,
    },
    SpecifiedArtifact {
        artifact: SpecifiedArtifact,
    },
    SpecifiedCard {
        card: SpecifiedCard,
    },
    SpecifiedCreature {
        creature: SpecifiedCreature,
    },
    SpecifiedEnchantment {
        enchantment: SpecifiedEnchantment,
    },
    SpecifiedLand {
        land: SpecifiedLand,
    },
    SpecifiedPermanent {
        permanent: SpecifiedPermanent,
    },
    SpecifiedPlaneswalker {
        planeswalker: SpecifiedPlaneswalker,
    },
    SpecifiedSpell {
        spell: SpecifiedSpell,
    },
    SagaChapters {
        chapters: SagaChapters,
    },
    SpellAbility {
        ability: SpellAbility,
    },
    SpellActive {
        spell: ActiveSpell,
    },
    SpellGainsAbilitiesEffect {
        effect: SpellGainsAbilitiesEffect,
    },
    SpellPassive {
        spell: PassiveSpell,
    },
    SpellKind {
        spell: SpellKind,
    },
    SpellSpecifier {
        specifier: SpellSpecifier,
    },
    SpellSpecifiers {
        specifiers: Specifiers<SpellSpecifier>,
    },
    StateSpecifier {
        specifier: StateSpecifier,
    },
    Statement {
        statement: Statement,
    },
    /// One discrete slice of a turn, whichever of the two token families wrote it:
    /// the "upkeep" of "at the beginning of your upkeep" and the "first main phase"
    /// of "at the beginning of your first main phase" are the same thing to every
    /// rule that reads an instant, but one is a `Token::Step` and the other a
    /// `Token::Phase`. Naming the slice is what lets those rules be written once
    /// over both families instead of generated once per step.
    StepOrPhase {
        step_or_phase: StepOrPhase,
    },
    TapActive {
        deed: deed::tap::TapActive,
    },
    TapPassive {
        deed: deed::tap::TapPassive,
    },
    TokenDefinition {
        token: TokenLayout,
    },
    SupertypeSpecifier {
        specifier: SupertypeSpecifier,
    },
    TypeLine {
        type_line: TypeLine,
    },
    TriggerCondition {
        condition: TriggerCondition,
    },
    /// "this ability triggers only once each turn." -- a frequency limit written as its own
    /// sentence after the ability it qualifies, rather than inside the trigger condition the way
    /// "for the first time each turn" is.
    TriggerFrequency {
        frequency: boseiju_tree::ability_tree::ability::triggered::TriggerFrequency,
    },
    TypeSpecifier {
        specifier: TypeSpecifier,
    },
    UntapActive {
        deed: deed::untap::UntapActive,
    },
    UntapPassive {
        deed: deed::untap::UntapPassive,
    },
    WrittenAbility {
        ability: WrittenAbility,
    },
    XDefinition {
        definition: XDefinition,
    },
    ZoneReference {
        zone: ZoneReference,
    },
    ZoneSpecifier {
        specifier: ZoneSpecifier,
    },
}

impl From<boseiju_lexer::Token> for ParserNode {
    fn from(token: boseiju_lexer::Token) -> Self {
        ParserNode::LexerToken(token)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
pub struct MultipleKeywordAbilities {
    pub abilities: boseiju_tree::HeapArrayVec<KeywordAbility, 12 /* Fixme */>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

/// The clause stating that a modal action's modes may be reused, as in "you may choose
/// the same mode more than once".
///
/// It carries nothing but its span: what it says is a single flag on the
/// [`boseiju_tree::ability_tree::player_action::modal::ModalAction`] it introduces, so
/// it has no place of its own in the tree and exists only to keep the rule that reads
/// the modal frame down to the pieces that frame is made of.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SameModeAllowance {
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

/// An active quantifier together with the "other" the text wrote into it.
///
/// "another target creature" and "two other target creatures" both say two things with one
/// phrase: how many objects the sentence acts on, and that the source of the ability is not
/// one of them. The count belongs on the reference and the `Another` specifier belongs on the
/// noun the reference wraps, so neither the quantifier rules nor the object rules can record
/// both on their own; this node is what carries them from the first to the second. It is not a
/// tree node for the same reason [`SameModeAllowance`] is not: both halves already have their
/// place in the tree, and this is only the pair on its way there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OtherActiveQuantifier {
    pub count: ActiveQuantifier,
    pub another: AnotherObjectSpecifier,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}

impl Default for OtherActiveQuantifier {
    fn default() -> Self {
        Self {
            count: Default::default(),
            another: AnotherObjectSpecifier {
                #[cfg(feature = "spanned_tree")]
                span: Default::default(),
            },
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }
    }
}

/// The modes of a modal action, accumulated as the parser reads one bulleted mode
/// after another.
///
/// A modal action holds any number of modes up to what a node can carry, so the mode
/// list is built left recursively the way a spell ability chains its sentences, and
/// this node is the partial list. It carries the same capacity as the
/// [`boseiju_tree::ability_tree::player_action::modal::ModalAction`] it ends up in, so
/// appending can report an over long list as a rule that does not apply rather than
/// panicking.
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Default)]
pub struct PlayerActionsInModal {
    pub modes: boseiju_tree::HeapArrayVec<SpellAbility, { boseiju_tree::ability_tree::player_action::modal::MAX_CHOICES }>,
    #[cfg(feature = "spanned_tree")]
    pub span: boseiju_span::Span,
}
