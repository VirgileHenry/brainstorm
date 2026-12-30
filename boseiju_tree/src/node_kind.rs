/// This enum lists all the possible nodes of the ability tree.
///
/// The goal of this enum is to distribute an unique identifier to all node kinds.
/// The [`idris_derive::Idris`] implements the [`idris::Idris`] trait for this enum,
/// providing a unique id for each variant, allowing to get that variant through this enum.
///
/// The id is distributed recursively to all variants that are unnamed with a single field.
///
/// Sometimes, it is desired to have an id for an enum node, but we also want to distribute ids
/// to all variants of this node, since its the kind of node that carries enum only.
///
/// To do this, we create two variants, an IdMarker variant to give the node an id, and a variant
/// that use the idris derive to recusrively add the nodes to all child variants.
#[derive(idris_derive::Idris)]
#[derive(idris_derive::ConstVariants)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    /// A special "no node" kind.
    ///
    /// It's sometimes usefull to put "blank spaces" nodes when providing children.
    /// Check the [`crate::AbilityTreeNode::children`] implementation of the
    /// [`crate::tree::object::specified_object::SpecifierOrOfAndList`] for an example.
    ///
    /// The node is placed first so that idris will give him the symbolic id 0.
    _EmptyNode,
    /// The none node is another speical case of node, that does not mean that there is no node,
    /// but rather that there could have been something, but instead the none variant is present.
    _NoneNode,
    Ability,
    AbilityKind,
    AbilityTree,
    AbilityWord(AbilityWordNodeKind),
    AbilityWordAbility,
    ActivatedAbility,
    ActiveQuantifier,
    AddManaImperative,
    AllOf,
    AllPlayers,
    AllySpecifier,
    AnyTarget,
    Artifact,
    ArtifactBasicKind,
    ArtifactKind,
    ArtifactReference,
    ArtifactSpecifier,
    ArtifactSubtypeSpecifier,
    AtomicCost,
    AttachedObject,
    Card,
    CardBasicKind,
    CardCharacteristicSpecifier,
    CardKind,
    CardManaValueSpecifier,
    CardReference,
    CardSpecifier,
    CasterSpecifier,
    ChangeZoneImperative,
    ChooseImperative,
    ColorSpecifier,
    Colors,
    Condition,
    Conditional,
    ConditionalIf,
    ConditionalUnless,
    ConditionCreatureHasState,
    ConditionCreatureMatchSpecifier,
    ConditionEventHappens,
    ConditionEventOccured,
    ConditionPermanentHasState,
    ConditionStackObjectHasState,
    ContinuousEffect,
    ContinuousEffectKind,
    ControlSpecifier,
    Cost,
    CostModification,
    CostModificationCostLess,
    CostModificationCostMore,
    CostModificationCostSet,
    CostModificationEffect,
    CounterKind,
    CounterOnPermanent,
    CounterSpecifier,
    Creature,
    CreatureBasicKind,
    CreatureAction,
    CreatureAttacksAction,
    CreatureBlocksAction,
    CreatureCantDoAction,
    CreatureCharacteristicSpecifier,
    CreatureDealsDamageAction,
    CreatureDiesAction,
    CreatureGainsStateEvent,
    CreatureKind,
    CreaturePerformsActionEvent,
    CreaturePowerSpecifier,
    CreaturePowerToughnessModifier,
    CreatureReference,
    CreatureSpecifier,
    CreatureState(crate::ability_tree::state::CreatureState),
    CreatureStateIdMarker,
    CreatureStateSpecifier,
    CreatureSubtypeSpecifier,
    DamageReceiver,
    DamageReceiverKind,
    DamageReceiverReference,
    DamagesDealt,
    DealsDamageImperative,
    Deed,
    DeedKind(DeedNodeKind),
    DefendingPlayer,
    DelayedTriggerAbility,
    DestroyImperative,
    Enchantment,
    EnchantmentBasicKind,
    EnchantmentKind,
    EnchantmentReference,
    EnchantmentSpecifier,
    EnchantmentSubtypeSpecifier,
    EtbModifier,
    EtbPerformAction,
    EtbReplacementEffect,
    EtbWithCounters,
    EtbWithState,
    Event,
    ExpandedAbilityWord(boseiju_lexer::terminal::StandaloneAbilityWord),
    ExpandedAbilityWordIdMarker,
    ExpandedKeywordAbility(boseiju_lexer::terminal::StandaloneKeywordAbility),
    ExpandedKeywordAbilityIdMarker,
    ExpandedKeywordAction(boseiju_lexer::terminal::StandaloneKeywordAction),
    FlavorWordAbility,
    ForEachImperative,
    GameStateNumber,
    GenerateContinuousEffectImperative,
    GenerateDelayedTriggeredAbilityImperative,
    Imperative,
    ImperativeKind,
    ImperativeList,
    IncomingInstant,
    IncomingNextStepOrPhase,
    IncomingStepInNextTurn,
    Instant,
    KeywordAbility(KeywordAbilityNodeKind),
    KeywordAbilityIdMarker,
    KeywordAbilitySpecifier,
    KeywordAction(KeywordActionNodeKind),
    KeywordActionIdMarker,
    Land,
    LandBasicKind,
    LandKind,
    LandReference,
    LandSpecifier,
    LandSubtypeSpecifier,
    Layout(LayoutNodeKind),
    LoseLifeImperative,
    ManaCost,
    ManaToAdd,
    ManaToAddOfAnyColor,
    ManaToAddSymbols,
    MayAbility,
    ModifyRuleEffect,
    MtgData(MtgDataNodeKind),
    NonSpecifier,
    Number,
    NumberAnyNumber,
    NumberFlatNumber,
    NumberGameStateCountNumber,
    NumberGameStateNumber,
    NumberOfPermanents,
    NumberOrMoreNumber,
    NumberUpToNumber,
    NumberXDefinition,
    NumberXNumber,
    NonPermanentKind,
    ObjectAbilitiesMod,
    ObjectCharacteristicKind(crate::ability_tree::number::game_state_number::ObjectCharacteristicKind),
    ObjectCharacteristicKindIdMarker,
    ObjectCharacteristicModification,
    ObjectCharacteristicValue,
    ObjectGainAbility,
    ObjectGainsStateEvent,
    ObjectModsEffect,
    ObjectSpecifiers,
    OneAmong,
    OpponentSpecifier,
    OtherPlayerSpecifier,
    OwnerSpecifier,
    PassiveQuantifier,
    PayLifeImperative,
    PayManaImperative,
    Permanent,
    PermanentAction,
    PermanentBasicKind,
    PermanentEtbAction,
    PermanentGainsStateEvent,
    PermanentKind,
    PermanentPerformsActionEvent,
    PermanentReference,
    PermanentSpecifier,
    PermanentState,
    PermanentSubtypeSpecifier,
    PermanentTappedState,
    PermanentTargetedState,
    PermanentUntappedState,
    PlaneswalkerBasicKind,
    PlaneswalkerKind,
    PlaneswalkerSpecifier,
    PlaneswalkerSubtypeSpecifier,
    PlayerAction,
    PlayerAttacksAction,
    PlayerCastsSpellAction,
    PlayerControlsPermanent,
    PlayerPerformsActionEvent,
    PlayerReference,
    PlayerReferenceObjectController,
    PlayerReferenceObjectOwner,
    PlayerSpecifier,
    PowerToughness,
    PowerToughnessModifiers,
    PowerToughnessModifiersMinusMinus,
    PowerToughnessModifiersMinusPlus,
    PowerToughnessModifiersPlusMinus,
    PowerToughnessModifiersPlusPlus,
    PowerToughnessModifiersSet,
    PreviouslyMentionned,
    PreviouslyMentionnedCounter,
    PreviouslyMentionnedToken,
    QuantifierAll,
    QuantifierAny,
    QuantifierCount,
    QuantifierTarget,
    RecurrentInstant,
    RemovableCounterKind,
    RemovableCounterOnPermanent,
    RemoveCountersImperative,
    ReplacableImperatives,
    ReplacedTokenKind,
    ReplacementEffect,
    SacrificeImperative,
    SearchImperative,
    SpecifiedArtifact,
    SpecifiedCard,
    SpecifiedCreature,
    SpecifiedEnchantment,
    SpecifiedLand,
    SpecifiedOpponent,
    SpecifiedPermanent,
    SpecifiedPlaneswalker,
    SpecifiedPlayer,
    SpecifiedSpell,
    SpecifierAndList,
    SpecifierOrList,
    SpecifierOrOfAndList,
    Spell,
    SpellAbility,
    SpellBasicKind,
    SpellGainsStateEvent,
    SpellKind,
    SpellReference,
    SpellSpecifier,
    StackObjectState,
    StackObjectStateCountered,
    StackObjectStateKicked,
    StateSpecifier,
    Statement,
    StaticAbility,
    StaticAbilityKind,
    StepOrPhase,
    SupertypeSpecifier,
    TapImperative,
    Terminal(TerminalNodeKind),
    ThisIsYourTurn,
    TokenCreation,
    TopCardsOfLibrary,
    TriggerCondition,
    TriggerConditionKind,
    TriggeredAbility,
    TypeLineIdMarker,
    TypeSpecifier,
    UntapImperative,
    XDefinition,
    XFromCost,
    XFromGameState,
    You,
    ZoneReference,
    ZoneReferenceAnyOwnerZone,
    ZoneReferenceAnywhere,
    ZoneReferenceExile,
    ZoneReferenceOwnedZone,
    ZoneReferenceTheBattlefield,
    ForEachAction,
    NumberOfActivePermanents,
    RevealedObject,
    Them,
    ManaToAddOfAnyOneColor,
    ZoneSpecifier,
    LookedAtObject,
    CounteredSpell,
    NumberForEach,
    NumberOfCounters,
    /* appended last so that no existing node kind id moves */
    ControllerReference,
    LoyaltyCost,
    AddLoyalty,
    RemoveLoyalty,
    SagaChapterAbility,
    SagaChapters,
    PredefinedToken,
    PowerToughnessModifiersSetPower,
    PowerToughnessModifiersSetToughness,
    NumberOfCards,
    ProtectionQuality,
    PlayerGainsAbilitiesEffect,
    MaximumHandSizeEffect,
    MaximumHandSize,
    NoMaximumHandSize,
    DeedCantHappenEffect,
    StackObjectCantBeStateEffect,
    ObjectSetColors,
    CostModificationAdditionalCost,
    ActivationRestriction,
    ActivationTimingRestriction,
    ActivationFrequencyRestriction,
    /* The chosen-characteristic family: the node itself, the leaf markers of its
     * childless variants, and the specifier that reads it back. */
    Characteristic,
    CharacteristicType,
    CharacteristicCardType,
    CharacteristicBasicLandType,
    CharacteristicColor,
    CharacteristicName,
    CharacteristicWord,
    ChosenCharacteristicSpecifier,
    /* The damage-prevention family: the effect itself, the amount it prevents, and the leaf
     * marker of that amount's childless variant. */
    PreventDamageEffect,
    PreventedDamageAmount,
    PreventedDamageAmountAll,
    /* Control change, the other continuous effect that is not a characteristic modification
     * [CR 613.1b, layer 2]. */
    GainControlEffect,
    /* The type-changing object modification, one layer above the colors [CR 613.1d, layer 4]. */
    ObjectSetLandType,
    /* Two more ways a spell can have been cast, beside being kicked: the additional costs
     * bargain and foretell, which the text asks after the same way kicker is asked after. */
    StackObjectStateBargained,
    StackObjectStateForetold,
    /* The indirect complement of the same type- and color-setting sentence: "the chosen color",
     * "the basic land type of your choice". */
    ObjectSetChosenCharacteristic,
    /* A player described by its specifiers alone, with no count of its own, so that it can be
     * an alternative under a shared quantifier: "target player or planeswalker". */
    PlayerKind,
    /* A created token described only by the permanent it copies: "create a token that's a
     * copy of target creature". */
    CopiedPermanentToken,
    /* Granting an ability to an object that is not a permanent: a card in a zone, the
     * card-subject sibling of `ObjectModsEffect`. */
    CardGainsAbilitiesEffect,
    /* The same, for the other object that is not a permanent: a spell on the stack. */
    SpellGainsAbilitiesEffect,
    /* The predicative form of `CounterSpecifier`: "as long as it has a +1/+1 counter on it". */
    ConditionPermanentHasCounters,
    /* The open-bounded sibling of `NumberOrMoreNumber`: "more than one creature". */
    NumberMoreThanNumber,
    /* The card-level sibling of `ConditionCreatureMatchSpecifier`: "if it's a land card". */
    ConditionCardIsOfKind,
    /* What the relative clause "that targets <object>" names: "counter target spell that
     * targets a creature". */
    SpellTargetSpecifier,
    /* The amount an earlier clause of the same ability named: "draw that many cards". */
    NumberThatManyNumber,
    /* The negative sibling of `ObjectGainAbility`: "enchanted creature loses flying". */
    ObjectLoseAbility,
    /* The same with every ability at once: "creatures lose all abilities". */
    ObjectLoseAllAbilities,
    /* An ownable zone written bare, whose owner the clause around it supplies: "cards in hand". */
    ZoneReferenceImplicitOwnerZone,
    /* The two counts a player is said to "have": "if you have no cards in hand" and "as long as
     * an opponent has 10 or less life". */
    ConditionPlayerHasCards,
    ConditionPlayerHasLife,
    /* Who picks the object out: "each player sacrifices a creature of their choice". */
    ChoiceSpecifier,
    /* The existential "there is a mountain on the battlefield". */
    ConditionCardExists,
    /* The anaphor that names an object by the deed just done to it: "the sacrificed creature",
     * "the exiled card". */
    AffectedByDeed,
    /* The requirement twin of `CreatureCantDoAction`: "this creature attacks each combat if
     * able." */
    CreatureMustDoAction,
    /* The requirement twin of `DeedCantHappenEffect`, for the active subjects `CreatureAction`
     * cannot hold: "target creature attacks this turn if able." */
    DeedMustHappenEffect,
    /* An attacker the text names by a type that is not Creature: "whenever this Vehicle
     * attacks". */
    PermanentAttackDeed,
    /* A created token the text says enters tapped: "create a tapped Treasure token". */
    TappedToken,
    /* The creature-subtype sibling of `ObjectSetLandType`: "enchanted creature is a Zombie in
     * addition to its other types". */
    ObjectSetCreatureType,
    /* The card-type sibling of the two above: "target land becomes an artifact in addition to
     * its other types". */
    ObjectSetCardType,
    /* "you may pay {1}. when you do, draw a card." -- a reflexive triggered ability, which is
     * the stack-using sibling of "if you do". */
    ReflexiveTrigger,
    /* "as an additional cost to cast this spell, you may sacrifice any number of creatures." --
     * the offered sibling of `CostModificationAdditionalCost`. */
    CostModificationOptionalAdditionalCost,
    /* "you may play lands from your graveyard." -- the permission twin of
     * `DeedCantHappenEffect`, granting a deed the rules would otherwise forbid. */
    DeedMayHappenEffect,
    /* The "without paying its mana cost" tail of a cast or a play deed. */
    ManaCostWaiver,
    /* "creature without flying" -- the negation of `KeywordAbilitySpecifier`. */
    WithoutKeywordAbilitySpecifier,
    /* The "at random" tail of a player action or of a passive deed. */
    AtRandom,
    /* The player picked out by a `DeedKind::ChoosePlayer` deed, which carries its own
     * quantifier voice because the chooser's and the chosen player's are independent. */
    ChosenPlayer,
    /* "one mana of the chosen color" -- the mana-producing reader of a chosen characteristic,
     * beside `ManaToAddOfAnyColor` and `ManaToAddOfAnyOneColor`. */
    ManaToAddOfChosenCharacteristic,
    /* One end of an ordered zone, said where a zone is said: "put it on the bottom of its
     * owner's library", "exile cards from the top of your library". */
    ZoneReferencePositionInZone,
    ZonePositionKindIdMarker,
    ZonePositionKind(crate::ability_tree::zone::ZonePositionKind),
    /* The other stack object, said where a spell kind is said: "counter target spell or
     * ability". */
    StackAbilityKindIdMarker,
    StackAbilityKind(crate::ability_tree::object::kind::StackAbilityKind),
    /* The actively quantified sibling of `NumberOfCards`: "for each card in your hand". */
    NumberOfActiveCards,
    /* The player sibling of the two counts above: "for each opponent". */
    NumberOfActivePlayers,
    /* "for the first time each turn" on a trigger, and the window its count starts over in. */
    TriggerFrequency,
    OccurrenceWindow,
    /* "you may play an additional land on each of your turns." -- a raised land-play allowance,
     * which is a rule modification in the way `MaximumHandSizeEffect` is. */
    AdditionalLandPlaysEffect,
    /* "draw an additional card", "with an additional +1/+1 counter on it" -- a count said
     * relative to the count that would otherwise apply. */
    NumberAdditionalNumber,
    /* "spend this mana only to cast a creature spell." -- a restriction on what the mana the
     * sentence before just added may pay for, and the one purpose it allows. */
    ManaSpendRestriction,
    ManaSpendPurpose,
    /* "this creature can block only creatures with flying." -- the restriction sibling of
     * `CreatureCantDoAction`, which narrows who may take part in the action rather than
     * forbidding it. */
    CreatureCanOnlyDoAction,
    /* "this creature can block any number of creatures." -- the permission sibling of the same
     * three, raising a limit the rules would otherwise impose. */
    CreatureCanDoAction,
    /* "target land becomes a 3/3 Elemental creature until end of turn." -- the whole type line
     * an animation effect gives the object, which the single-type `ObjectSetCardType` and
     * `ObjectSetCreatureType` cannot carry. */
    ObjectSetTypeLine,
    /* "play with the top card of your library revealed." -- a rule modification keeping an
     * object visible for as long as it lasts, in the way `MaximumHandSizeEffect` changes the
     * rule on how many cards a hand holds. */
    PlayWithRevealedEffect,
    /* "cast this spell only during combat." -- the spell sibling of the "activate only ..."
     * instruction, and the two windows in a turn it names. */
    CastRestriction,
    CastDuringStepOrPhase,
    CastAfterStepOrPhase,
    /* "copy target instant or sorcery spell.", "whenever you copy a spell" -- what the `Copy`
     * deed copies, the sibling of `CounteredSpell`. */
    CopiedSpell,
    /* "you may choose new targets for the copy.", "you may choose new targets for target spell."
     * -- what the `ChooseNewTargets` deed retargets, and the back-reference to the copies the
     * effect before it has just made. */
    RetargetedObject,
    CreatedCopies,
    /* "LEVEL 1-3" and the "4/4" under it -- a Level Up creature's level band, the range of
     * levels it covers and the two shapes that range is written in. */
    LevelBandAbility,
    LevelRange,
    LevelRangeBounded,
    LevelRangeOrMore,
    /* "the next spell you cast this turn has convoke" -- the ordinal quantifier, which picks an
     * object that does not exist yet rather than counting one that does. */
    QuantifierNext,
    /* "you and target opponent each draw a card" -- several players named together and sharing
     * one deed, the conjunctive counterpart of `OneAmong`. */
    SeveralPlayers,
    /* "add two mana in any combination of colors" -- several mana whose color is chosen one by
     * one out of a named set, beside `ManaToAddOfAnyColor` and `ManaToAddOfAnyOneColor`. */
    ManaToAddInAnyCombination,
    /* "if this card is in your graveyard" -- the copular sibling of `ConditionCardExists`,
     * which reads the existential "there is <card>". */
    ConditionCardIsInZone,
    /* "when this creature dies, if it had counters on it" -- the past tense sibling of
     * `ConditionPermanentHasCounters`, read off the permanent's last known information. */
    ConditionPermanentHadCounters,
    /* The kind a counter condition asks about, which oracle text may leave unnamed. */
    ConditionCounterKind,
    /* The unnamed kind itself: the leaf under a `ConditionCounterKind::AnyCounter`. */
    AnyCounter,
    /* "if you had a land enter the battlefield under your control this turn" -- the causative
     * frame beside `ConditionEventOccured`, which asks the same question with no subject. */
    ConditionPlayerHadEventOccur,
    /* "put them back in any order" -- the zone a move took the object out of, named as the one
     * it goes back to. */
    ZoneReferenceOriginZone,
    /* "put the rest on the bottom of your library" -- the anaphor naming what is left of a set
     * the sentence before it introduced, beside `PreviouslyMentionned`, which names all of it. */
    TheRest,
    /* "put one of them into your hand" -- a count of objects taken out of a set another sentence
     * named, which is the complement of `TheRest`. */
    SomeOf,
    /* "put one of them into your hand and the other into your graveyard" -- the anaphor naming the
     * single object left of a two-object set, beside `TheRest`, which names however many are. */
    TheOther,
    /* "you may reveal a creature card from among them" -- an object picked out of a set another
     * clause named, described rather than counted, which is `SomeOf` keyed on a description. */
    FromAmong,
    /* "cards exiled with this artifact" -- the cards a named object's own ability did a deed to,
     * which is `AffectedByDeed` with the doer written out instead of left as "this way". */
    AffectedByDeedWith,
    /* "enchanted permanent is legendary.", "except it isn't legendary." -- the supertype row of
     * the type line, the fifth sibling of `ObjectSetCardType` and `ObjectSetCreatureType`, and
     * the only one of the five that is written negated. */
    ObjectSetSupertype,
    /* "~ gets -X/-X, where X is your life total." -- an ability carrying the definition of the X
     * its own text used, which is a trailing apposition on the whole ability and not a sentence
     * of its own. */
    XDefinedAbility,
    /* "reveal the top x cards of your library, where x is the number of creature cards in your
     * graveyard." -- the statement sibling of `XDefinedAbility`, for the clause written on a
     * sentence the ability does not end on. */
    XDefinedStatement,
    /* "the greatest power among creatures you control" -- one end of the range a numeric
     * characteristic takes over a set of permanents, and which end of it the text asks for. */
    ExtremeCharacteristicAmong,
    ExtremumIdMarker,
    Extremum(crate::ability_tree::number::game_state_number::Extremum),
    /* "your life total", "that player's speed" -- a numeric property read off a single player,
     * the player counterpart of `ObjectCharacteristicValue`. */
    PlayerCharacteristicValue,
    PlayerCharacteristicKindIdMarker,
    PlayerCharacteristicKind(crate::ability_tree::number::game_state_number::PlayerCharacteristicKind),
    /* "destroy target creature blocking it.", "creatures blocked by this creature" -- a block
     * written after the noun it restricts, naming the creature on the other side of it. */
    BlockingSpecifier,
    BlockedBySpecifier,
    /* "this land enters tapped unless you have two or more opponents." -- the third count a player
     * is said to "have", beside `ConditionPlayerHasCards` and `ConditionPlayerHasLife`: the other
     * players the game holds. */
    ConditionPlayerHasPlayers,
    /* "as long as you have the city's blessing", "unless you have max speed" -- a marker a player
     * either has or does not have, and the condition that asks whether they do. */
    PlayerDesignation,
    ConditionPlayerHasDesignation,
    /* "as long as this creature is enchanted, it gets +2/+2." -- having one or more Auras
     * attached, read in the same place as `PermanentTappedState` and its siblings. */
    PermanentEnchantedState,
    /* "destroy target aura attached to a creature.", "destroy all equipment attached to it." --
     * the attachment written after the noun it restricts, naming the host it hangs from
     * (D-249). */
    AttachedToSpecifier,
}

#[derive(idris_derive::Idris)]
#[derive(idris_derive::ConstVariants)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeedNodeKind {
    Cast,
    DealDamages,
    Destroy,
    Discard,
    Draw,
    GainLife,
    PayLife,
    PayMana,
    PutCounters,
    Tap,
    Untap,
    /* appended last so that no existing deed node kind id moves */
    TurnFaceUp,
    LoseLife,
    Sacrifice,
    Reveal,
    LookAt,
    Counter,
    Mill,
    Blocks,
    BecomesBlocked,
    Scry,
    Surveil,
    Investigate,
    Amass,
    Discover,
    Recruit,
    RemoveCounters,
    GetCounters,
    Shuffle,
    Regenerate,
    IsDealtDamages,
    Choose,
    LeavesTheBattlefield,
    Play,
    ChoosePlayer,
    BecomesTheTarget,
    Attach,
    StandaloneKeywordAction,
    /* "you become the monarch.", "the ring tempts you." -- a fixed sentence naming every
     * participant itself. */
    FixedPlayerAction,
    /* "it explores.", "target creature you control connives." -- a keyword action whose only
     * participant is the creature performing it. */
    CreatureKeywordAction,
    /* "copy target instant or sorcery spell.", "whenever you copy a spell" -- the stack sibling
     * of `Counter`. */
    Copy,
    /* "you may choose new targets for the copy." -- the deed that retargets something already on
     * the stack. */
    ChooseNewTargets,
    /* "{1}{R}: Level 2", "when this Class becomes level 2" -- a Class permanent reaching one of
     * its levels [CR 717]. */
    BecomeLevel,
    /* "{T}, pay {E}: scry 1.", "equip--pay {E}{E}.", "unearth--pay eight {E}" -- spending the
     * counters a player has, the payment twin of `GetCounters` (D-251). */
    PayCounters,
}

#[derive(idris_derive::Idris)]
#[derive(idris_derive::ConstVariants)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MtgDataNodeKind {
    AbilityWord(mtg_data::AbilityWord),
    AbilityWordIdMarker,
    ArtifactSubtypeIdMarker,
    ArtifactSubtype(mtg_data::ArtifactType),
    BattleSubtypeIdMarker,
    BattleSubtype(mtg_data::BattleType),
    CardTypeIdMarker,
    CardType(mtg_data::CardType),
    Color,
    CreatureSubtypeIdMarker,
    CreatureSubtype(mtg_data::CreatureType),
    EnchantmentSubtypeIdMarker,
    EnchantmentSubtype(mtg_data::EnchantmentType),
    FlavorWordIdMarker,
    FlavorWord(mtg_data::FlavorWord),
    InstantSorcerySubtypeIdMarker,
    InstantSorcerySubtype(mtg_data::SpellType),
    LandSubtypeIdMarker,
    LandSubtype(mtg_data::LandType),
    ManaSymbolIdMarker,
    ManaSymbol(mtg_data::ManaSymbol),
    PlaneswalkerSubtypeIdMarker,
    PlaneswalkerSubtype(mtg_data::PlaneswalkerType),
    SupertypeIdMarker,
    Supertype(mtg_data::Supertype),
}

#[derive(idris_derive::Idris)]
#[derive(idris_derive::ConstVariants)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeywordAbilityNodeKind {
    Affinity,
    Afterlife,
    Annihilator,
    Backup,
    Bestow,
    Blitz,
    Bloodthirst,
    Bushido,
    Cleave,
    Crew,
    CumulativeUpkeep,
    Cycling,
    Dash,
    Disguise,
    Echo,
    Enchant,
    Equip,
    Fabricate,
    Flashback,
    Freerunning,
    Kicker,
    Megamorph,
    Morph,
    Ninjutsu,
    Outlast,
    Prototype,
    Rampage,
    Reconfigure,
    Reinforce,
    Renown,
    Ripple,
    Surge,
    Suspend,
    Vanishing,
    Ward,
    Warp,
    /* Appended last so that no already-exported node kind id moves. */
    Numeric,
    Cost,
    Protection,
    EnchantPlayer,
    NumericCost,
}

#[derive(idris_derive::Idris)]
#[derive(idris_derive::ConstVariants)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeywordActionNodeKind {
    Activate,
    Adapt,
    Airbend,
    Amass,
    Assemble,
    Attach,
    Behold,
    Blight,
    Bolster,
    Cast,
    Clash,
    Cloak,
    CollectEvidence,
    Conjure,
    Connive,
    Convert,
    Counter,
    Create,
    Destroy,
    Detain,
    Discard,
    Discover,
    Double,
    Earthbend,
    Endure,
    Exchange,
    Exert,
    Exile,
    Explore,
    Fateseal,
    Fight,
    Goad,
    Heist,
    Incubate,
    Manifest,
    Meld,
    Mill,
    Monstrosity,
    Play,
    Plot,
    Prepared,
    Regenerate,
    Reveal,
    Roletoken,
    Sacrifice,
    Scry,
    Search,
    Seek,
    Support,
    Surveil,
    Suspect,
    Tap,
    Transform,
    Untap,
    Vote,
    Waterbend,
}

#[derive(idris_derive::Idris)]
#[derive(idris_derive::ConstVariants)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbilityWordNodeKind {
    Descend,
}

#[derive(idris_derive::Idris)]
#[derive(idris_derive::ConstVariants)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalNodeKind {
    AnotherObjectSpecifier,
    BackwardDurationIdMarker,
    BackwardDuration(boseiju_lexer::terminal::BackwardDuration),
    CounterIdMarker,
    Counter(boseiju_lexer::terminal::CounterKind),
    DamageKindIdMarker,
    DamageKind(boseiju_lexer::terminal::DamageKind),
    ForwardDurationIdMarker,
    ForwardDuration(boseiju_lexer::terminal::ForwardDuration),
    NamedCardIdMarker,
    NamedCard(boseiju_lexer::terminal::NamedCard),
    NamedChoiceIdMarker,
    NamedChoice(boseiju_lexer::terminal::NamedChoice),
    NamedDungeonIdMarker,
    NamedDungeon(boseiju_lexer::terminal::NamedDungeon),
    NamedExpansionIdMarker,
    NamedExpansion(boseiju_lexer::terminal::NamedExpansion),
    NamedMeldIdMarker,
    NamedMeld(boseiju_lexer::terminal::NamedMeld),
    NamedPartnerIdMarker,
    NamedPartner(boseiju_lexer::terminal::NamedPartner),
    NamedTokenIdMarker,
    NamedToken(boseiju_lexer::terminal::NamedToken),
    NamedTransformationIdMarker,
    NamedTransformation(boseiju_lexer::terminal::NamedTransformation),
    NamedVoteIdMarker,
    NamedVote(boseiju_lexer::terminal::NamedVote),
    NonKindIdMarker,
    NonKind(boseiju_lexer::intermediate::NonKind),
    OrderIdMarker,
    Order(boseiju_lexer::terminal::Order),
    OwnableZoneIdMarker,
    OwnableZone(boseiju_lexer::terminal::OwnableZone),
    OwnerSpecifierIdMarker,
    OwnerSpecifier(boseiju_lexer::terminal::OwnerSpecifier),
    PhaseIdMarker,
    Phase(boseiju_lexer::terminal::Phase),
    SagaChapterNumber,
    SelfReferencing,
    StepIdMarker,
    Step(boseiju_lexer::terminal::Step),
}

#[derive(idris_derive::Idris)]
#[derive(idris_derive::ConstVariants)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutNodeKind {
    Normal,
    Split,
    Flip,
    Transform,
    ModalDfc,
    Meld,
    Leveler,
    Class,
    Case,
    Adventure,
    Mutate,
    Prototype,
    Battle,
    Planar,
    Scheme,
    Vanguard,
    Token,
    DoubleFaced,
    Emblem,
    /* appended last so that no existing layout kind id moves */
    Saga,
}
