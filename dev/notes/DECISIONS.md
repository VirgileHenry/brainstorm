# Design decisions

Read before changing a design. Add an entry for every new design decision.
The user seeds this with the decisions already made.

```
## D-<nnn> · <decision in one line>
- Why: …
- Evidence: <error kinds, cards>
- Iteration: <n>
```

---

## D-001 · the `Search` deed node carries the searched zone as a child
- Why: the node was `Search { player, card }`, which cannot distinguish
  "search **your library** for a card" from "search **target opponent's
  graveyard** for a card" — both reduce to the same tree, silently losing the
  zone. Oracle text searches libraries, graveyards and hands, and often several
  at once ("Search its controller's graveyard, hand, and library for …"), so
  the zone is real information and belongs in the tree, not in the rule that
  happened to match. `ZoneReference` already exists and already handles every
  wording the search rules need, so this is one extra child, not new plumbing.
- Evidence: error group `Search` (662 cards). "Search your library for a card."
  and "Search target opponent's graveyard for a creature card." now produce
  distinct trees; with the old shape they would not have.
- Iteration: 3

## D-002 · a controlled permanent in a "player controls <object>" condition is a *passive* permanent
- Why: `ConditionPlayerControlsPermanent` declared `permanent: ActivePermanent`,
  but nothing in "you control a Dragon" is being acted upon — the permanent is
  only described, which is exactly what the active/passive split in
  `object.rs` (`ActivePermanent` = targeted or "all", `PassivePermanent` =
  counted/described) is there to distinguish. With the active type the rule
  could only consume the forms an *active* quantifier produces (`target …`,
  `all …`, or a bare noun through the implicit-"all" rule), so every real
  wording — "a", "an", "three", "another" — had no parse: the article reduces
  to `QuantifierPassive`, and `<quantifier passive> <specified permanent>`
  only ever yields `PermanentPassive`.
- Evidence: error group `AsLongAs` (553 cards). In the corpus, "as long as you
  control …" is 234 occurrences and "as long as defending player …" 202; of the
  ~430 "if you control <word>" occurrences, all but 3 are followed by an
  article or a number, i.e. by a passive quantifier. The 3 bare-noun ones
  ("if you control artifacts named Crown of Empires and …") do not parse for
  unrelated reasons, so nothing that parsed before relies on the active form.
  "This creature has flying as long as you control an artifact." and
  "If you control an artifact, draw a card." both parse end to end after the
  change and neither did before.
- Note: this is a *type* change on an existing child, which normally belongs in
  PROPOSALS. It is logged here instead because it removes, renames and reorders
  nothing — the child is still "the permanent the player controls" — and
  `rules/conditional/player_control_permanent.rs` is the only rule in the
  grammar that constructs the node, updated in the same commit. Revert both
  halves together if the user judges otherwise.
- Iteration: 5

## D-004 · `Deed` and `PlayerAction` gain the tap/untap deeds, and `DeedNodeKind` gains `Untap`
- Why: `boseiju_tree::ability_tree::deed::tap::Tap` and `…::untap::Untap` both
  already existed, and so did `ParserNode::{Tap,Untap}{Active,Passive}` — but
  nothing could reach them: `Deed` had a `Tap` variant and no `Untap` one, and
  `PlayerAction` (the "barrier" enum that says which deeds a player may be
  instructed to perform) had neither. A tap rule can only produce a node that
  some rule can consume, so implementing "tap <permanent>" needed:
  - a `Deed::Untap` variant, so the untap deed can be an event like every other
    deed (`Deed::Tap` was already there),
  - `PlayerAction::Tap` and `PlayerAction::Untap`, so both can be imperatives,
  - a `DeedNodeKind::Untap`, because `Untap::node_id` was returning
    `DeedNodeKind::Tap` — a copy-paste from `tap.rs` that made an untap deed
    claim to be a tap deed in the urza exports. Nothing produced an `Untap`
    node before this iteration, so no exported tree can change meaning;
    `Untap` is appended last in `DeedNodeKind` so no existing `Idris` id moves.
  All four are additive: a new enum variant, a new `NodeKind`, nothing removed,
  renamed or reordered.
- Evidence: error group `Tap` (527 cards), e.g. "{1}{W}, {T}: Tap target
  creature. Activate only if you control a creature with flying.",
  "{T}: Tap target creature with toughness 2 or less.", "Untap all attacking
  creatures.". "{1}{W}, {T}: Tap target creature.", "Untap all creatures you
  control." and "{T}: Tap target artifact. Untap target land." all parse end to
  end after the change and none did before.
- Iteration: 6

## D-003 · `PlayerReference` gains a `DefendingPlayer` variant
- Why: `PlayerSpecifier::DefendingPlayer` lexed fine but had no parser rule at
  all, because there was no tree node it could reduce to: `PlayerReference` had
  only `You`, `ObjectController`, `ObjectOwner` and `SpecifiedPlayer`, and
  "defending player" is none of those — it is the player (or the controller of
  the planeswalker or battle) a creature is attacking, so it is a reference in
  its own right, not a specifier over "player". Adding the variant is additive:
  a new leaf node, a new `NodeKind` and a new enum variant, with nothing
  removed, renamed or reordered.
- Evidence: 515 cards mention "defending player", 202 of them as
  "as long as defending player controls …", which is the second-biggest
  condition wording in the corpus after "as long as you control …".
  "This creature can't be blocked as long as defending player controls an
  Island." parses end to end after the change and did not before.
- Iteration: 5

## D-005 · `Condition` gains "<permanent> is <state>" and "<creature> is <state>" variants
- Why: `Condition` could say that a *spell* has a state
  (`ConditionStackObjectHasState`, "if it is countered") but nothing could say
  that a permanent or a creature has one, so every "as long as it's attacking"
  / "as long as it's untapped" wording was unparsable at the state token. The
  pieces already existed on the event side — `state::PermanentState`
  (Tapped/Untapped/Targeted), `state::CreatureState`
  (Attacking/Blocking/Equipped) and the `PermanentGainsStateEvent` /
  `CreatureGainsStateEvent` pair that consumes them — so the missing half was
  only the condition node. Two nodes rather than one, mirroring that event
  split, because the two state enums are distinct types: a permanent cannot be
  "blocking" and a state node has to name which family it belongs to.
  Both carry `has_state: bool` exactly like `ConditionStackObjectHasState`, so
  the negated wording ("as long as it isn't tapped") is a rule away rather than
  another node. Additive: two new node types, two new `NodeKind` variants, two
  new variants on the `Condition` enum, nothing removed, renamed or reordered.
  The objects are *passive* per D-002: in "as long as it's attacking" the
  creature is only described, not acted upon.
- Evidence: error groups `Attacking` and `Untapped` inside the `as long as`
  family — "as long as it's attacking" (20 cards), "it's untapped" (9),
  "it's blocking" (4). "This creature gets +1/+0 as long as it's attacking.",
  "… as long as it's untapped.", "… as long as it's blocking." and
  "As long as it's untapped, this creature has flying." all parse end to end
  after the change and none did before. The same rules fire in every other
  `Condition` context (`if …,`, `unless`, triggered conditions, `may`).
- Iteration: 7

## D-006 · `Deed`, `PlayerAction` and `DeedNodeKind` gain the lose-life deed
- Why: `GainLife { player, amount }` existed as a deed, a player action and a
  parser rule pair, but its mirror image did not: nothing in the tree could say
  that a player *loses* life. The only lose-life node in the tree is
  `imperative::ImperativeKind::LoseLife`, which (a) carries an amount and no
  player, so it can only mean "you", and (b) is unreachable — every module
  under `boseiju_parser/src/ability_tree/rules/imperative/` is commented out of
  `rules/imperative.rs`, the live system being `rules/deed/`. So the fix was a
  new deed node `deed::lose_life::LoseLife<Q> { player, amount }` copied from
  `gain_life`, plus the three wirings every deed needs: a `Deed::LoseLife`
  variant (so it can be an event), a `PlayerAction::LoseLife` variant (so it
  can be an imperative), and a `DeedNodeKind::LoseLife`. All four are additive:
  new node type, new `NodeKind`, two new enum variants, nothing removed,
  renamed or reordered. `DeedNodeKind::LoseLife` is appended *last*, after
  `Untap` and out of alphabetical order, for the same reason D-004 gave: no
  existing deed id may move, since the urza exports carry those numbers.
- Evidence: error group `Lose` (354 cards), e.g. "When this land enters, target
  player loses 1 life.", "Target player draws two cards and loses 2 life.",
  "Each player loses 1 life.", "Devoid … At the beginning of your upkeep, you
  lose 1 life unless you control another colorless creature.".
  "Target player loses 2 life.", "You lose 2 life.", "Each opponent loses 1
  life.", "Each player loses 1 life." and the whole card "When Obzedat enters,
  target opponent loses 2 life and you gain 2 life." all parse end to end after
  the change and none did before.
- Iteration: 8

## D-007 · "<n> or less" reuses `Number::UpTo`, and `OrMoreNumber` exposes its child
- Why: the tree already has exactly one upper-bounded number, `UpToNumber
  { maximum }`, and exactly one lower-bounded one, `OrMoreNumber { minimum }`.
  "power 3 or less" and "up to three" state the same bound, so the first
  reduces to `Number::UpTo` rather than to a new `OrLessNumber`: a new node
  would be a second spelling of a meaning the tree already carries, and the
  two forms would then have to be unified by every consumer. The *role* of the
  bound is supplied by the surrounding node, not by the number: the same
  `Number::UpTo` reads as a filter under a creature power specifier
  ("creature with power 3 or less") and as a chosen count under a quantifier
  ("destroy up to three creatures"). Nothing was added to the tree for this.
  One repair came with it: `OrMoreNumber::children()` returned an empty list
  while the struct holds `minimum`, so the bound was invisible to every
  `Node`-trait consumer — the urza exports would have serialised "or more"
  with no number under it. Pushing the child is additive (a child a node
  already owns, now reported), and both bounded nodes also gained the
  `push_final_branch`/`pop_branch` pair their `display` was missing.
- Evidence: error groups `UpTo` (476 cards) and `OrMore` (389 cards), plus
  "or less"/"or fewer" which did not even reach the parser (891 occurrences in
  the corpus, lexed as `Or` + `Less`). "Destroy up to one target artifact.",
  "Whenever one or more creatures you control die, draw a card.",
  "This creature has flying as long as you control three or more artifacts.",
  "Destroy target creature with power 3 or greater." and
  "Destroy target creature with power 3 or less." all parse end to end after
  the change and none did before.
- Iteration: 9

## D-008 · `DamageReceiver` gains a player variant per quantifier family
- Why: P-004 showed that no player could be a damage receiver at all.
  `DamageReceiver::Reference(DamageReceiverReference { quantifier, kind })`
  puts an `ActiveQuantifier` in front of a `DamageReceiverKind`, and
  `DamageReceiverKind::Player` holds a `PlayerReference`, which already carries
  its own count — so "to target player" would need "target target player" and
  had no parse. A player reference is a complete reference on its own, so it
  belongs directly under `DamageReceiver`, not under the quantifier+kind pair.
  P-004 is still open and still proposes the real fix (parameterise
  `DamageReceiver` over the quantifier, or drop the quantifier from
  `DamageReceiverReference`); this is its stated additive workaround.
  **Two variants, not one**, because both quantifier families genuinely occur
  in this slot and the tree cannot yet say "either": the imperative wordings
  are active ("~ deals 2 damage to target player", "to each opponent") and the
  trigger-condition wordings are passive ("whenever ~ deals combat damage to a
  player") — only `PassiveQuantifier` accepts the bare article, and only
  `ActiveQuantifier` accepts "target" and "each". `Player(ActivePlayerReference)`
  and `PlayerPassive(PassivePlayerReference)` are appended last, after
  `Reference`, so no existing variant moves. Both are additive: no new
  `NodeKind` is needed (`DamageReceiver` already has one), nothing is removed,
  renamed or reordered, and `DamageReceiverKind::Player` is left in place —
  it stays reachable in principle, just unused by any real wording.
  Two one-element rules in `rules/object/damage_receiver.rs` build them,
  `<player active>` and `<player passive>`. "you" and "defending player" reduce
  to *both* player families, so they have two derivations of the same receiver;
  the Earley table resolves that silently (ambiguity is only fatal at the start
  symbol) and both spell the same tree, so it is harmless until P-004 lands.
  One repair came with it: `PassiveQuantifier::display` and its `node_tag` both
  said "active quantifier", a copy-paste from `ActiveQuantifier` — so every
  passive count in every tree printed and exported under the wrong label. They
  now say "passive quantifier". Nothing structural: only the two strings.
- Evidence: error group `To` (537 cards, the largest), e.g. "Whenever Jackdaw
  deals combat damage to a player, you may discard your hand.", "Whenever this
  creature deals combat damage to a player, you may cast a spell from your hand
  without paying its mana cost." Together with the missing amount-less rule in
  the same session, "~ deals 2 damage to target player.", "~ deals 2 damage to
  each opponent.", "~ deals 2 damage to you.", "whenever ~ deals combat damage
  to defending player, draw a card.", "whenever ~ deals combat damage to a
  player, draw a card." and the whole card "Flying / Whenever Thieving Magpie
  deals combat damage to a player, draw a card." all parse end to end after the
  change and none did before. "~ deals 2 damage to any target." and
  "~ deals 2 damage to target creature." still parse.
- Iteration: 12

## D-009 · `Deed` gains a `OneAmong` variant, and the elided subject of a shared-subject disjunction is `PreviouslyMentionned`

- Why: "whenever ~ enters or attacks" writes the subject once and lets the two
  verbs share it. The grammar builds bottom-up, so by the time "or" is read the
  left `Event` has already absorbed "~" into its deed
  (`Deed::Etb(EntersTheBattlefield { permanent })`), and the right-hand
  "attacks" has no subject left to reduce with. Two things were needed.
  **First, somewhere to put the disjunction.** `Event` is a struct with a
  single `deed` child, and every one of the eight `TriggerCondition` rules
  consumes a `ParserNode::Event`, so putting the one-among *above* the event
  (`TriggerConditionKind::OneAmong(OneAmong<Event>)`) would have meant an "or"
  twin of each of those eight rules. Putting it *inside* the deed instead —
  `Deed::OneAmong(OneAmong<Self>)`, appended last so no existing variant moves
  — leaves `Event`, `TriggerCondition` and all eight rules untouched, and is
  reusable: the variant exists on the active form too, which is where
  "can't attack or block" and "destroy or exile" will eventually need it. It is
  additive (a new variant on an existing node enum) and needs no new
  `NodeKind`: `Deed::node_id()` is `NodeKind::Deed` for every variant.
  `Creature::OneAmong(OneAmong<Self>)` is the precedent for the self-recursion,
  and `HeapArrayVec` keeps the node a fixed size.
  **Second, a subject for the bare verb.** It is *not* an elision of "~": on
  "whenever a creature you control enters or attacks" an implicit self
  reference would be plainly wrong, and an empty-span implicit "you" would be
  worse. It is an anaphora — the subject of the second verb is the object the
  first one just named — so it is spelled
  `Creature::PreviouslyMentionned` / `Permanent::PreviouslyMentionned`, with an
  empty span at the start of the verb. That is the node's existing meaning
  ("that creature"), and nothing is lost: the referent sits in the sibling deed
  of the same `OneAmong`, so a consumer resolving the anaphora has it in hand.
  Copying the real subject across instead was considered and rejected: it needs
  a `Permanent -> Creature` conversion (the reverse of the existing
  `Creature::to_permanent`) that is only partial, so it would have to fail or
  fall back on exactly the cards it is meant to fix.
  **Third, the bare verb is fenced in.** A bare "attacks" must not be a deed
  anywhere else, or "whenever attacks, draw a card." would parse. So the two
  bare-verb rules produce a *parser-only* non-terminal,
  `ParserNode::DeedPassiveFormSharedSubject` (same payload type as
  `DeedPassiveForm`, distinct rule id), and the only rule that consumes it is
  `<passive deed> "or" <shared subject deed>`. That is a parser-crate change
  only — no tree node is involved. The join rule is binary and splices a
  left-nested one-among instead of nesting it, exactly like
  `rules/object/creature/one_among.rs`.
  Only "enters" and "attacks" have bare-verb rules, because they are the only
  two verbs in this family that `Deed` can already express. "blocks",
  "becomes blocked" and "dies" have no `Deed` variant at all, so they need a
  new deed node first; see NOTES.
- Evidence: error group `Or` (558 cards, the largest). "enters or attacks"
  alone is 179 cards of the corpus, plus 2 of "enters the battlefield or
  attacks" and 1 of "attacks or enters attacking". After the change,
  "whenever ~ enters or attacks, draw a card.",
  "whenever ~ attacks or enters, draw a card.",
  "whenever ~ enters the battlefield or attacks, draw a card." and
  "whenever a creature you control enters or attacks, draw a card." all parse
  end to end and none did before; "whenever ~ enters, draw a card." and
  "whenever ~ attacks, draw a card." still do.
- Iteration: 15

## D-010 · `Deed` gains a `TurnFaceUp` node, and "is turned face up" joins the shared-subject family

- Why: "whenever ~ is turned face up" lexes cleanly — `EnglishVerb(Be, third
  person)` then a single `CardActions::TurnedFaceUp` token — and then has
  nowhere to go: no deed in `boseiju_tree::ability_tree::deed` expresses a
  permanent being turned face up, so the trigger condition died on the verb.
  The wording is a plain one-object event, so it takes the same shape as
  `deed::destroy::Destroy`: a new node `deed::turn_face_up::TurnFaceUp<Q>
  { object: Permanent<Q> }`, generic over the quantifier like every other deed,
  with both type aliases. Three wirings come with it, all appended last so that
  no existing id moves: a `Deed::TurnFaceUp` variant (after `OneAmong`), a
  `DeedNodeKind::TurnFaceUp` (after `Untap`, for the reason D-004 gives — the
  urza exports carry those numbers), and a parser-only
  `ParserNode::DeedTurnFaceUpPassive`. All four are additive: a new node type,
  a new `NodeKind` variant, a new enum variant, nothing removed, renamed or
  reordered.
  Only the **passive** form has a rule, because only the passive form occurs:
  the corpus writes "<permanent> is turned face up" as an event, while the
  active form of the same action is the keyword "turn ~ face up", which the
  lexer has no token for (`card_actions.rs` matches only the past participle
  "turned face up"). `TurnFaceUpActive` therefore exists as a type alias and
  has no rule yet, exactly like several other deeds' unused halves.
  The second half of the entry is that the bare "is turned face up" also gets a
  **shared-subject** rule, under D-009's `DeedPassiveFormSharedSubject`
  non-terminal, so "whenever ~ enters or is turned face up" joins. The subject
  is `Permanent::PreviouslyMentionned` with an empty span at the start of "is",
  for exactly the reason D-009 argues: the subject is not elided, it is shared,
  and its referent is the sibling deed of the same one among. That makes
  "is turned face up" the third verb in the shared-subject family, after
  "enters" and "attacks", and it is the whole reason the family is worth
  having: the rule that joins them was written once and now covers a verb it
  was not written for.
- Evidence: error group `Or` (558 cards, the largest) and the `Be` group
  (321 cards). "is turned face up" is 131 cards of the corpus, 11 of them in
  the "or is turned face up" form. After the change,
  "whenever ~ is turned face up, draw a card.",
  "whenever a creature you control is turned face up, draw a card." and
  "whenever ~ enters or is turned face up, draw a card." all parse end to end
  and none did before; "whenever is turned face up, draw a card." still does
  not, because the bare verb is fenced into the one-among rule;
  "whenever ~ is destroyed, draw a card." still parses.
- Iteration: 16

## D-006, update: re-implemented in iteration 17, unchanged in design

- No new D-number: iteration 8 already made and logged this exact decision, its
  code was reverted with the iteration, and the entry survived. Iteration 17
  re-implemented it from the entry. Everything D-006 says still holds — new node
  `deed::lose_life::LoseLife<Q> { player, amount }` copied from `gain_life`,
  plus `Deed::LoseLife`, `PlayerAction::LoseLife` and `DeedNodeKind::LoseLife`.
  Four differences from iteration 8's account, all of them smaller rather than
  larger:
  - `DeedNodeKind::LoseLife` is appended after `TurnFaceUp` rather than after
    `Untap`, because D-010 has since put `TurnFaceUp` last. Same reason, same
    rule: no existing deed id may move, since the urza exports carry those
    numbers. `Deed::LoseLife` and `PlayerAction::LoseLife` are likewise last in
    their enums.
  - `imperative::ImperativeKind::LoseLife`, which D-006 describes as the
    unreachable older spelling, is **left exactly as it is**. It is reachable
    only through `rules/imperative/`, which is commented out of
    `rules/imperative.rs`, so it costs nothing; removing it would be
    subtractive and would need the user.
  - Both quantifier forms get a rule, because both wordings occur: the active
    one is the imperative ("each opponent loses 1 life", "target player loses 1
    life") and the passive one is the trigger condition ("whenever a player
    loses 1 life"). That is the same pair `rules/deed/gain_life.rs` has, and the
    three lifting rules (`active_deeds.rs`, `passive_deeds.rs`,
    `player_action.rs`) sit beside their gain-life twins.
  - No implicit-subject rule, deliberately: a sentence-initial "Lose 2 life."
    has 0 occurrences in the corpus, so the subject is always written and
    inventing an elided "you" would be wrong. `gain_life.rs` has no such rule
    either.
  Losing life is a separate deed from gaining it rather than a signed amount on
  `GainLife`: the two are distinct game events, and `Number` carries no sign.
- Evidence, iteration 17: error group `Lose` (384 cards), e.g.
  "Flying\n{T}: Target player loses 1 life.", "{W}{B}, Pay 1 life: Each opponent
  loses 1 life.", "At the beginning of your upkeep, each player loses 1 life."
  The corpus writes "lose(s) <n> life" 1110 times. After the change,
  "each opponent loses 1 life.", "target player loses 1 life.",
  "you lose 2 life.", "whenever a player loses 1 life, draw a card." and the
  whole card "Flying\n{T}: Target player loses 1 life." all parse end to end and
  none did before; "each opponent gains 1 life." still does.
- Iteration: 8, re-implemented in 17

## D-011 · `PlayerAction` gains a `ForEach` wrapper, and "for each <permanent>" attaches to the whole action

- Why: "for each <object>" is written once per sentence but modifies whatever
  action precedes it — "add {G} **for each** Elf you control", "draw a card
  **for each** Ally you control", "put a +1/+1 counter on target creature
  **for each** Elf you control", "target creature gets +1/+1 until end of turn
  **for each** Elf you control". Attaching it to the *amount* inside each deed
  would mean a new child and a new rule on `AddMana`, `Draw`, `PutCounters`,
  `DealDamages`, `CreateToken` and `GenerateContinuousEffect` separately —
  six structural changes for one English phrase, and still nothing for the
  seventh deed. Attaching it to the action instead is one node and one rule
  that covers all fourteen `PlayerAction` variants at once, present and
  future. It is also the faithful reading: rule 701-style "do X for each Y"
  *is* "do X once per Y", and the tree already has the same shape for other
  action-level modifiers (`Modal`, `GenerateContinuousEffect`).
  So: a new node `player_action::for_each::ForEachAction
  { action: Box<PlayerAction>, counted: ActivePermanent }` and a
  `PlayerAction::ForEach` variant appended last so no existing player action id
  moves. The `Box` is for the self-recursion, the same need `Deed::OneAmong`
  answers with `HeapArrayVec`; a one-element vec would be a worse way to say
  "exactly one inner action".
  **The attachment point is `PlayerAction`, not `DeedActiveForm`.** The generic
  active-deed non-terminal looks like the natural place, but it is dead: every
  rule in `rules/deed/active_deeds.rs` produces `DeedActiveForm` and *nothing
  anywhere consumes it*. The live imperative chain is
  `Deed<Kind>Active -> PlayerAction -> Imperative -> ImperativeList ->
  Statement`, so `PlayerAction` is the first node on that chain that every
  active deed passes through.
  **`counted` is an `ActivePermanent`, not a `GameStateNumber`.** The legacy
  `GameStateNumber::NumberOfPermanents` would be the more extensible carrier,
  but it holds a `PassivePermanent`, and "each Elf you control" cannot be one:
  "each" lexes as `CountSpecifier::All`, which `rules/quantifier.rs` turns into
  an `ActiveQuantifier::All` only — `PassiveQuantifier` has no `All`. Routing
  through it would need an active-to-passive conversion that does not exist, so
  the reference is stored as what the grammar actually produces, with the "each"
  of "for each" sitting in its own quantifier. Widening `NumberOfPermanents` is
  not mine to do, and would be the wrong order anyway: the node to reuse should
  follow the quantifier work, not precede it.
  **No new `NodeKind`.** `NodeKind::ForEachImperative` already exists and is
  unused: it belonged to `imperative/for_each_imperative.rs`, a file from the
  abandoned imperative design that is in no `mod` list and so is not even
  compiled. `ForEachAction` takes that id, exactly as `player_action::modal::
  ModalAction` takes `NodeKind::ChooseImperative` from the same dead family.
  Minting a second id for one concept would be worse than reusing the first.
  Only the permanent form of the counted object has a rule. "for each player",
  "for each card in your graveyard" and "for each color" are the same phrase
  over a different noun and want the same treatment, but each needs its own
  reference node in the rule; see NOTES.
- Evidence: error group `For` (532 cards, the largest), e.g.
  "{T}: Add {G} for each Elf you control.", "{T}: Draw a card for each Ally you
  control.", "Equipped creature gets +1/+1 for each creature you control with
  base power or toughness 1." After the change,
  "{T}: Add {G} for each Elf you control.",
  "{T}: Draw a card for each Ally you control.",
  "Put a +1/+1 counter on target creature for each Elf you control." and
  "Target creature gets +1/+1 until end of turn for each Elf you control."
  all parse end to end and none did before; "Add {G}.",
  "Tap each Elf you control.", "Search your library for a creature card." and
  "Flying\nWhenever Thieving Magpie deals combat damage to a player, draw a
  card." still parse, and the search rule still wins over the new one on the
  "search <zone> **for** <card>" wording.
- Iteration: 18

## D-012 · `Deed`, `PlayerAction` and `DeedNodeKind` gain the counter deed, holding a *spell*
- Why: "counter target spell" had no node at all. The legacy
  `imperative::counter::CounterKeywordAction` exists, but it is only reachable
  through `rules/keyword_action/`, which is commented out of `rules.rs`, so it
  is not compiled into the grammar and cannot be used; and its rule matches
  `Token::KeywordAction(KeywordAction::Counter)`, which the lexer never
  produces, because "counter"/"counters" lexes as
  `AmbiguousToken::Counter` (the same word is the noun of "+1/+1 counter").
  So the deed is new work in the live `deed -> player_action -> imperative`
  chain, shaped exactly like `deed::destroy::Destroy`: a new node
  `deed::counter::Counter<Q> { spell }`, a `Deed::Counter` variant, a
  `PlayerAction::Counter` variant and a `DeedNodeKind::Counter`, each appended
  **last** in its enum so that no existing id moves — the urza exports carry
  those numbers.
  **The child is a `Spell<Q>`, not a `Permanent<Q>`.** Countering only ever
  happens on the stack, and the whole spell object family
  (`SpellKind -> SpecifiedSpell -> SpellReference -> Spell`) already exists in
  the tree *and* already has live rules under `rules/object/spell.rs` and
  `rules/object_kind/spell_kind.rs`, including "<spell kind> spell",
  "<specified permanent>" as a spell kind and "<spell kind> or <spell kind>".
  Reusing it means "counter target spell", "counter target creature spell" and
  "counter target instant or sorcery spell" are all one rule.
  **Only the active form has a rule.** The passive "whenever a spell is
  countered" is already spelled as a card state —
  `CardState::Countered` exists in the lexer — so it belongs to the
  `object_gains_state` event family, not to a second deed; inventing a
  `CounterPassive` rule now would give that wording two derivations. The
  `CounterPassive` type alias exists for symmetry with every other deed, and is
  unused for the moment.
  **Disambiguating "counter" is the rule's job, not the lexer's.** The rule
  fires only when a spell reference follows, which is what tells the verb from
  the noun; "+1/+1 counter" lexes as a distinct `Token::Counter` terminal and is
  untouched.
- Evidence: error group `Counter` (329 cards), e.g. "Counter target spell.",
  "Counter target spell unless its controller pays {1}. Scry 1.",
  "Counter target spell that's the second spell cast this turn.",
  "Choose one —\n• Counter target spell with mana value 2 or less." Before the
  change the group died on the *first* token of the card: "counter target
  spell." → `Unexpected token at position 0: "Counter"`. After it,
  "Counter target spell." (Counterspell, the whole card) and
  "Counter target creature spell." parse end to end, and
  "Put a +1/+1 counter on target creature.", "{T}: Add {G}." and
  "Whenever ~ enters or attacks, draw a card." still do.
- Iteration: 21

## D-013 · `Deed`, `PlayerAction` and `DeedNodeKind` gain the lose life deed, the mirror of gain life
- Why: "<player> loses <n> life" had no node and no rule, while
  "<player> gains <n> life" has both and parses end to end. The two clauses are
  the same shape over the same children — a player reference and a number — and
  the lexer already treats them symmetrically: "lose"/"loses"/"lost"/"losing"
  all give `AmbiguousToken::Lose`, exactly as the gain forms give
  `AmbiguousToken::Gain`, with no tense attached. So the fix is the gain life
  family duplicated for the other direction: a new node
  `deed::lose_life::LoseLife<Q> { player, amount }`, a `Deed::LoseLife`
  variant, a `PlayerAction::LoseLife` variant and a `DeedNodeKind::LoseLife`,
  each appended **last** in its enum so that no existing id moves.
  **A separate node, not a signed amount on `GainLife`.** Reusing `GainLife`
  with a negated or flagged amount would make every consumer re-read a sign to
  know which way life moved, and `Number` has no negative form to carry it.
  Two deeds is what the rest of the tree does for opposite verbs already —
  `Tap`/`Untap` are two nodes, not one with a direction.
  **Not `PayLife`.** `pay_life::PayLife` exists, but paying life is a *cost*
  ("as an additional cost, pay 2 life"), which the player chooses to pay and
  which can be unpayable; losing life is an effect that simply happens. They
  are different game actions, and `PayLife` is not generic over the quantifier
  (it has no player child at all), so it cannot express "each opponent loses 2
  life".
  **Both quantifier forms get a rule**, active and passive, exactly as
  `gain_life.rs` does: the active one for the imperative "target player loses 4
  life" and the passive one for the event "a player loses 2 life", so that a
  future trigger over the event has a deed to listen to.
- Evidence: error group `Lose` (384 cards), e.g. "Target player loses 4 life.",
  "When this creature enters, target player draws a card and loses 1 life.",
  "Each opponent loses X life. You gain life equal to the life lost this way."
  1064 cards in the corpus contain a "loses <n> life"/"lose <n> life" clause.
  Before the change the group died on the verb: "target player loses 4 life."
  → `Unexpected token at position 14: "Lose"`, with `DeedGainLifeActive,
  requiring "Gain"` among the expectations — the parser wanted the other
  direction. After it, "Target player loses 4 life.", "Each opponent loses 2
  life.", "You lose 1 life.", "Each opponent loses X life." and
  "When this creature enters, each opponent loses 1 life." all parse end to
  end, and "Target player gains 4 life." and "{G}: Destroy this creature."
  still do.
- Iteration: 22

## D-011, update: re-implemented in iteration 23, with two changes that make the diff strictly additive

- No new D-number: iteration 18 already made and logged this decision, its code
  was reverted with the iteration, and the entry survived. The core of D-011 is
  re-taken unchanged, because its argument still holds: "for each <object>" is
  written once per sentence and modifies whatever action precedes it, so it
  belongs on `PlayerAction` — the first node every active deed passes through on
  the live `Deed<Kind>Active -> PlayerAction -> Imperative -> ImperativeList ->
  Statement` chain — as a new node
  `player_action::for_each::ForEachAction` plus a `PlayerAction::ForEach`
  variant appended last. Attaching it to the amount inside each deed instead
  would be one structural change per deed for one English phrase.
  Two things differ from iteration 18's account, both so that nothing existing
  is repurposed:
  - **A new `NodeKind::ForEachAction`, not the dead `ForEachImperative` id.**
    D-011 reused `NodeKind::ForEachImperative`, which belongs to the abandoned
    imperative design and is compiled but unreachable. Handing an existing
    variant's id to a different node is a rename of an existing node in all but
    spelling, and renames are the user's call; minting a variant at the end of
    `NodeKind` moves no existing id and costs nothing, since the id is only ever
    read through `Idris`. `ForEachImperative` is left exactly where it is, still
    unused.
  - **`count` is a `GameStateNumber`, not a bare `ActivePermanent`.** D-011
    rejected the `GameStateNumber` carrier because its only variant,
    `NumberOfPermanents`, holds a `PassivePermanent` while "each Elf you
    control" is actively quantified — "each" lexes as `CountSpecifier::All`,
    which `rules/quantifier.rs` turns into an `ActiveQuantifier::All` only.
    The observation is right and the conversion really does not exist, but the
    conclusion does not follow: a *new*
    `GameStateNumber::NumberOfActivePermanents` variant, holding the
    `ActivePermanent` the grammar actually produces, is additive and keeps the
    extensible carrier. That matters because "for each card in your graveyard",
    "for each color of mana spent to cast it" and "for each +1/+1 counter on it"
    are the same phrase over a different noun: with a `GameStateNumber` child
    each of them is one more variant on `GameStateNumber` and no change at all
    to `ForEachAction`, whereas with an `ActivePermanent` child each of them
    would have to change `ForEachAction`'s own child type — a structural change
    needing the user, once per noun. It also makes "for each <object>" and
    "where X is the number of <object>" count through the same node, which is
    what the rules say they do.
    The cost is that `GameStateNumber` now spells one concept twice, once per
    quantifier family, exactly as `DamageReceiver` does since D-008. See P-005:
    the two should collapse into a single `NumberOfPermanents<Q>`, which is not
    an additive change.
  Only the permanent form of the counted noun has a rule; the nouns listed above
  are the obvious next ones, and each needs its own reference node in the rule.
- Evidence: error group `For` (543 cards, the largest), e.g.
  "You gain 1 life for each creature you control.",
  "{T}: Add {G} for each creature with power 4 or greater you control.",
  "This creature enters with a +1/+1 counter on it for each creature card in
  your graveyard." Before the change the group died on the preposition:
  "you gain 1 life for each creature you control." →
  `Unexpected token at position 16: "For"`, with only `AbilityTree`,
  `ImperativeList` and `Statement` requiring a `Dot` among the expectations —
  i.e. the parser had a finished sentence and no way to continue it. After it,
  "You gain 1 life for each creature you control.",
  "{T}: Add {G} for each Elf you control.",
  "Target creature gets +1/+1 until end of turn for each Elf you control." and
  the whole card "Put a +1/+1 counter on each creature you control. You gain 1
  life for each creature you control." all parse end to end, and
  "Search your library for a creature card.",
  "Search your library for an artifact card.",
  "Put a +1/+1 counter on each creature you control." and
  "Whenever this creature enters or attacks, draw a card." still do — in
  particular the search rule still wins over the new one on the
  "search <zone> **for** <card>" wording, because that card reference is
  passively quantified and the new rule only takes an active one.
- Iteration: 23

## D-012, update: re-implemented in iteration 24, unchanged in design
- No new D-number: iteration 21 already made and logged this decision, its code
  was reverted with the iteration (the gate reported a build failure), and the
  entry survived. Everything D-012 argues still holds and was re-checked this
  session against the current tree:
  - "counter" still lexes as `AmbiguousToken::Counter`, never as
    `KeywordAction::Counter`, so the legacy
    `imperative::counter::CounterKeywordAction` — reachable only through
    `rules/keyword_action/`, which is still commented out of `rules.rs` — is
    still unreachable and still matches a token the lexer never produces.
  - the spell object family is still live and complete for this rule:
    `GameTerm::Spell -> SpellKind -> SpecifiedSpell -> SpellActive` all have
    rules, and `SpellKind` already covers "<specified permanent> spell" and
    "<spell kind> or <spell kind>".
  So the node is `deed::counter::Counter<Q> { spell: Spell<Q> }`, with a
  `Deed::Counter` variant, a `PlayerAction::Counter` variant and a
  `DeedNodeKind::Counter`, each appended **last** in its enum so that no
  existing exported id moves. `PlayerAction::Counter` goes after
  `ForEach`, which iteration 23 had appended in the meantime.
  Two deliberate narrowings of D-012 as written, both to avoid dead code:
  - **no `ParserNode::DeedCounterPassive`.** D-012 already decided that the
    passive "whenever a spell is countered" belongs to the
    `object_gains_state` family, because `CardState::Countered` exists in the
    lexer; a parser node with no rule producing it and no rule consuming it is
    dead weight, so only the active one exists. The `CounterPassive` type alias
    is kept, for symmetry with every other deed node.
  - the single rule takes a **`SpellActive`**, not a passive spell: countering
    is always an imperative over a targeted or "all" spell, and the passive
    quantifier only shows up in the event wording that this deed deliberately
    does not cover.
- Evidence: error group `Counter` (330 cards), e.g. "Counter target spell.",
  "Counter target spell unless its controller pays {1}. Scry 1.",
  "Counter target spell that's the second spell cast this turn.",
  "Choose one —\n• Counter target spell with mana value 2 or less." Before the
  change the group died on the *first* token of the card: "counter target
  spell." → `Unexpected token at position 0: "Counter"`. After it,
  "Counter target spell." (Counterspell, the whole card) and
  "Counter target creature spell." parse end to end, and
  "Put a +1/+1 counter on target creature.", "Target player loses 4 life.",
  "Destroy target creature.", "{T}: Add {G}." and
  "Whenever ~ enters or attacks, draw a card." still do — the noun reading of
  "counter" is untouched, because the rule only fires when an *active spell
  reference* follows the word.
- Iteration: 24

## D-014 · `PlayerAction` gains the sacrifice deed, and `DeedNodeKind` gains `Sacrifice`
- Why: the sacrifice deed node, its two quantifier families and all three of its
  rules already existed — what was missing is that nothing turned a finished
  *active* sacrifice deed into a `PlayerAction`, so "sacrifice a creature." had
  no imperative reading and died on the final dot with a complete deed on the
  stack. `PlayerAction` is documented as "a sublist of the deeds in the active
  form", so the new variant holds `SacrificeActive`, exactly as `Draw`,
  `Destroy` and `LoseLife` hold their active deeds, and the rule that builds it
  is the usual one-element `<active sacrifice deed>` → `PlayerAction` in
  `rules/player_action.rs`.
  Two smaller decisions fall out of it:
  - **the bare "sacrifice <permanent>" wording keeps both readings.** The
    existing implicit-"you" rule produces `DeedSacrificePassive`, and
    `rules/cost/atomic_cost.rs` consumes exactly that to build the cost half of
    "{2}, Sacrifice an artifact: …". `AtomicCost::Sacrifice` holds a
    `SacrificePassive`, and retyping it would be a structural change to an
    existing node, which needs the user. So instead of moving the rule I added
    an active sibling over the same two symbols, and let the Earley context
    choose: only the passive deed reduces to an `AtomicCost`, only the active
    one to a `PlayerAction`, and `parse_ability_tree` only reports
    `AmbiguousCandidates` when two *whole ability trees* complete, which these
    two readings never do — one needs a following colon, the other a dot.
    Verified on both wordings and on the two together.
  - **`DeedNodeKind` gains `Sacrifice`,** appended last so no existing deed node
    kind id moves. `Sacrifice::node_id` was returning
    `DeedNodeKind::PayLife` — a copy-paste slip that made every sacrifice deed
    report itself as a pay-life deed to every `Node`-trait consumer (the
    webdemo, the urza exports). Its `children()` also omitted the `player`
    child that its own `display()` prints; `draw.rs` and `lose_life.rs` both
    push `player` first, so it now does too.
- Evidence: error group `Sacrifice` (318 cards), e.g. "When this creature
  enters, sacrifice it unless you discard a creature card.", "Target player
  sacrifices a creature of their choice.", "Whenever you discard a card, you may
  sacrifice this creature." Before the change "sacrifice a creature." →
  `Unexpected token at position 20: "Dot"` with `PlayerAction` nowhere in the
  expectations — the deed was built and then had nowhere to go. After it,
  "Sacrifice a creature.", "Sacrifice a creature. Draw a card.",
  "Target player sacrifices a creature." and the whole card "When this creature
  enters, sacrifice a creature." all parse end to end, and
  "{2}, Sacrifice an artifact: Draw a card.",
  "Sacrifice a creature: Draw a card." and
  "{T}, Sacrifice this creature: Draw a card." still parse as costs.
- Iteration: 25

## D-015 · a cost modification effect is a kind of continuous effect
- Why: the whole cost-modification family already existed and was completely
  unreachable, in three stacked layers. `boseiju_tree` has
  `ability/statik/cost_modification_effect.rs` with
  `CostModificationEffect { applies_to: PassiveSpell, modification }` and
  `CostModification::{More, Less, Set}`, and `NodeKind` has all five matching
  variants — but **no `pub mod` declared the file**, so the types were not
  part of the crate at all. `boseiju_parser` has `rules/cost_modifications.rs`
  with the four rules the wording needs ("<mana cost> less/more to cast",
  "<mana cost> to cast", "<spell passive> cost <cost modification>") — but it
  was commented out of `rules.rs`, and still spelled the preposition token
  `EnglishPreprosition`, which the lexer renamed to `EnglishPreposition` at
  some point, so it could not have compiled. And even revived, the effect it
  builds had nowhere to go: the only consumer of `CostModificationEffect` is
  `rules/statik/statik_ability_kind.rs`, which is *also* unregistered and
  cannot be revived, because it is written against a `StaticAbilityKind` type
  that does not exist in `boseiju_tree` (only the `NodeKind` variant of that
  name survives) — it is the leftover of an abandoned design in which a static
  ability was a wrapper over a *kind*, while today's `StaticAbility` holds a
  `ContinuousEffect` directly.
  So the missing link is one variant:
  `ContinuousEffectKind::CostModification(CostModificationEffect)`, appended
  last. A cost modification *is* a continuous effect — it modifies the rules of
  the game for an indefinite period, which is what the node's own doc comment
  describes — and with that variant the existing chain
  `ContinuousEffectKind -> ContinuousEffect -> StaticAbility -> WrittenAbility`
  carries it the rest of the way, including the optional condition slot that
  "… as long as <condition>" already fills. The alternative, reviving
  `StaticAbilityKind`, would mean re-adding a node type the tree no longer has
  and then re-pointing `StaticAbility` at it, which changes an existing node's
  child — the user's call, not mine.
  Two consequences worth writing down:
  - `ParserNode` gains `CostModification` and `CostModificationEffect`, the
    two non-terminals those rules reduce through. `ParserNode` ids are
    parser-internal (the Earley table only ever reads them through `Idris`),
    so they are inserted in the enum's alphabetical order like every other
    variant, not appended.
  - `rules/statik/statik_ability_kind.rs` and
    `rules/continuous_effect_kind/event_cant_happen.rs` stay dead on purpose:
    both are written against node types that no longer exist
    (`StaticAbilityKind`, `ParserNode::ObjectReference`). A grep hit in either
    is not a live rule.
- Evidence: error group `Spell` (527 cards, the largest), e.g. "This spell
  costs {1} less to cast if it targets an attacking nontoken creature.",
  "This spell costs {2} less to cast if a creature died this turn.",
  "Spells your opponents cast cost {2} more to cast." Before the change
  "this spell costs {1} less to cast." → `Unexpected token at position 11:
  "Cost"`-ward failure with no cost-modification rule in the expectations at
  all. After it, "This spell costs {1} less to cast." and
  "This spell costs {2} more to cast." parse end to end as a static ability
  over a self-referencing spell, and "{T}: Add {G}." and
  "Whenever this creature enters or attacks, draw a card." still do.
- Iteration: 29

## D-015, update: re-implemented in iteration 30, with two naming changes
- Iteration 29 was rejected on a build failure and its code reverted, so the
  design above was never actually in the tree. Iteration 30 re-implements it
  exactly as reasoned, with two cosmetic differences:
  - the new variant is `ContinuousEffectKind::CostModificationEffect(
    CostModificationEffect)`, not `::CostModification(...)`, so that it is
    named after the node it holds like its three siblings (`ModifyRule`,
    `ObjectModEffect`, `ReplacementEffect`) and is not confused with the
    sibling *type* `CostModification` that lives in the same tree module.
  - it is inserted first rather than appended last, because the enum's existing
    three variants are in alphabetical order and all four `node_id()` arms
    return the same `NodeKind::ContinuousEffectKind`, so variant position
    carries no id and no serialised form.
- Also needed, and worth naming because it is easy to miss: reviving the tree
  types takes `pub mod cost_modification_effect;` in
  `boseiju_tree/src/ability_tree/ability/statik.rs`. Without it the file is not
  part of the crate and the new variant does not resolve — that is the first
  error a re-implementation hits.
- Verified both feature configurations build and
  "This spell costs {2} less to cast." parses end to end as
  static ability -> continuous effect -> cost modification effect over a
  self-referencing spell.
- Iteration: 30

## D-016 · one `NumericKeywordAbility` node for every "<keyword> <number>" keyword
- Why: error group `NumberLiteral` (493 cards) has two halves. One is
  "add one mana of any color", fixed without any tree change (the
  `ManaToAddOfAnyColor` node already existed and simply had no live rule). The
  other is the keyword abilities whose whole parameter is a number — "modular
  2", "dredge 3", "toxic 1", "soulshift 3", "fading 3", "graft 2", "devour 2",
  "afflict 2", "amplify 2", "poisonous 1", "casualty 2", "absorb 1",
  "frenzy 2", "tribute 2", "hideaway 5", "saddle 3". None of them had a rule,
  so each died on the number, exactly as "rampage 1" would have before its own
  module existed.
  The tree's established shape for such a keyword is *one node type per
  keyword*: `RampageKeywordAbility`, `AnnihilatorKeywordAbility`,
  `VanishingKeywordAbility`, … each a struct holding nothing but
  `amount: Number` and a span, each with its own `KeywordAbilityNodeKind`
  variant and its own rule module. Sixteen more of those would be sixteen
  identical ~75-line node files and sixteen identical ~60-line rule modules —
  about 2 000 lines of boilerplate that says nothing the keyword's own name
  does not already say. So instead there is **one** node,
  `keyword_ability::NumericKeywordAbility { keyword_ability, amount }`, holding
  the keyword as a `boseiju_lexer::terminal::StandaloneKeywordAbility` next to
  the number, plus `ExpandedKeywordAbility::Numeric` and
  `KeywordAbilityNodeKind::Numeric`.
  That is not a new idea in this tree: `ExpandedKeywordAbility::Standalone`
  already does exactly this for the *parameterless* keywords — one node holding
  the lexer's keyword enum, rather than one node per keyword — and the new node
  is written against the same `TreeNodeDummyTerminal` trick for its keyword
  child, so a `Node`-trait consumer sees the same thing it already sees under
  `Standalone`, with the amount as a second child.
  Three consequences worth naming:
  - **the existing per-keyword nodes are left exactly as they are.** Folding
    them into the new node would be subtractive (removing `RampageKeywordAbility`
    and friends), which is the user's call, not mine. The two shapes therefore
    coexist, and `rules/keyword_ability/numeric.rs` documents in a comment that
    the keywords owning a module of their own are deliberately absent from its
    list.
  - **the list of numeric keywords lives in the parser, as a `const`.**
    `mtg_data::KeywordAbility` carries no "takes a number" metadata, and
    `mtg_data` is read-only (P-002), so the set has to be written down
    somewhere. It is vocabulary, like `StandaloneKeywordAbility::all()` two
    rules above it, not card knowledge: no card name appears, and the rule
    generalises over every card carrying each keyword.
  - **one rule per keyword, not one rule for all of them.** The Earley table
    keys a terminal on `Idris::id()`, and `intermediate::KeywordAbility`'s id is
    its `mtg_data::KeywordAbility`'s id, so "modular" and "dredge" are two
    different terminals and need two rules. They share a single `reduction`,
    which reads the keyword back out of the token it just consumed and maps it
    through the existing `standalone::keyword_to_abilities`, so the
    `mtg_data` → `terminal` keyword mapping is not duplicated.
  Both new variants are appended **last** in their enum, so no existing
  exported id moves.
- Evidence: before the change "modular 2" →
  `Unexpected token at position 8: "NumberLiteral"`, expecting only
  `MultipleKeywordAbilities requiring "Comma"` and
  `AbilityTree requiring "NewLine", "Dot"`. After it, "Modular 1",
  "Dredge 3", "Soulshift 3" and "Flying, toxic 2" all parse end to end — and
  for the reminder-text-only cards among them that is the whole card. The
  keywords that already had a numeric rule are untouched and unambiguous:
  "Rampage 1" and "Crew 2" still parse to their own nodes.
- Iteration: 31, re-applied in 33 (iteration 31 was rejected for an unrelated
  reason and its code reverted; this entry is now in the tree as
  `boseiju_tree/.../keyword_ability/numeric.rs` plus
  `boseiju_parser/.../rules/keyword_ability/numeric.rs`). Verified in 33: all
  sixteen keywords of the list parse with their amount, and
  "Rampage 1 / Crew 2 / Annihilator 2 / Vanishing 3 / Afterlife 1 /
  Bloodthirst 2 / Bushido 1 / Renown 1 / Ripple 4" still parses
  unambiguously. ("Reinforce 2" does not parse, before or after — it wants a
  cost too, so it never reached the numeric rule.)

## D-017 · one `CostKeywordAbility` node for every "<keyword> <cost>" keyword
- Why: error group
  `` `boseiju_lexer::token::terminal::mtg_data_as_token::mana_symbol::ManaSymbol` ``
  (441 cards) is, for its five listed examples and most of the group, one
  shape: a keyword ability whose whole parameter is a cost written right after
  it — "madness {1}{b}", "squad {3}", "overload {1}{r}", "multikicker {w/u}",
  "level up {u}". The keyword reduced to a `KeywordAbility` on its own and the
  cost had nowhere to attach, which is exactly the failure "modular 2" had
  before **D-016**.
  This is the same argument as D-016, one step over from numbers to costs, and
  the same answer: **one** node,
  `keyword_ability::CostKeywordAbility { keyword_ability, cost }`, holding the
  keyword as a `boseiju_lexer::terminal::StandaloneKeywordAbility` next to a
  `cost::Cost`, plus `ExpandedKeywordAbility::Cost` and
  `KeywordAbilityNodeKind::Cost`. Twenty-four clones of
  `KickerKeywordAbility` — a struct whose only field is a `Cost` — would be
  about 2 500 lines of boilerplate saying nothing the keyword's own name does
  not already say. The precedent inside the tree is
  `ExpandedKeywordAbility::Standalone`, which likewise holds the lexer's
  keyword enum rather than having one node per parameterless keyword; the new
  node reuses the same `TreeNodeDummyTerminal` trick for its keyword child, so
  a `Node`-trait consumer sees what it already sees under `Standalone`, with
  the cost as a second child.
  Four consequences, mirroring D-016's:
  - **the child is a `Cost`, not a `ManaCost`.** Every existing cost-taking
    keyword module (kicker, equip, flashback, ward, …) takes
    `ParserNode::Cost`, and `rules/cost/cost_grouping.rs` already derives it
    from a bare mana cost as well as from "pay 2 life" and from
    comma-separated composites. Taking `Cost` follows the house pattern and
    costs nothing.
  - **the existing per-keyword cost nodes are left exactly as they are.**
    Folding `KickerKeywordAbility` and friends into the new node is
    subtractive, so it is the user's call. The two shapes coexist, and
    `rules/keyword_ability/cost.rs` documents in its doc comment that the
    twenty keywords owning a module of their own (bestow, blitz, cleave,
    cycling, dash, disguise, echo, equip, flashback, freerunning, kicker,
    megamorph, morph, ninjutsu, outlast, prototype, reconfigure, surge, ward,
    warp) are deliberately absent from its list — a second rule over
    `<that keyword> <cost>` would give those cards two complete parses and
    turn passing cards into `AmbiguousCandidates`.
  - **the list of cost keywords lives in the parser, as a `const`.**
    `mtg_data::KeywordAbility` carries no "takes a cost" metadata and
    `mtg_data` is read-only (P-002), so the set has to be written down
    somewhere. It is vocabulary, like `StandaloneKeywordAbility::all()`: no
    card name appears, and each rule applies to every card carrying its
    keyword.
  - **one rule per keyword, not one rule for all of them**, for the Earley
    reason spelled out in D-016: `intermediate::KeywordAbility` reports its
    `mtg_data::KeywordAbility`'s `Idris::id()`, so each keyword is a distinct
    terminal. The twenty-four rules share one `reduction`, which reads the
    keyword back out of the token it consumed and maps it through the existing
    `standalone::keyword_to_abilities`, so the `mtg_data` -> `terminal`
    mapping is not duplicated.
  The em-dash wordings of the same keywords — "evoke—exile a creature",
  "buyback—sacrifice a land", "eternalize—{2}{w}{w}, exile two cards" — are a
  different shape and deliberately out of scope; they are a minority (about 25
  printings) and need the em dash handled first.
  Both new variants are appended **last** in their enum, so no existing
  exported id moves.
- Evidence: before the change "Madness {1}{R}" ->
  `Unexpected token at position 8: "…::ManaSymbol"`, expecting only
  `MultipleKeywordAbilities requiring "Comma"` and
  `AbilityTree requiring "Dot", "NewLine"`. After it, all twenty-four keywords
  parse with their cost — checked in two debug runs of twelve keyword lines
  each, both `Parsing successefull: true` — and the real card **Dregscape
  Zombie** ("Unearth {B} (…)"), whose whole oracle text is that one line, now
  parses end to end. The keywords that already had a cost rule are untouched
  and unambiguous: a twelve-line card of "Ward {3} / Equip {2} / Kicker {1}{R}
  / Flashback {4}{G}{G}{G} / Cycling {2} / Morph {2}{U}{U} / Bestow {5}{W} /
  Dash {1}{R} / Surge {2}{R} / Ninjutsu {1}{B} / Echo {2}{W} / Outlast {1}{W}"
  still parses, each to its own node.
- Iteration: 32 (written), 34 (landed). Iterations 32 and 33 were both
  rejected for unrelated reasons and took this change with them, so the entry
  above described a tree that did not have it. The node and the rule module are
  in the tree as of iteration 34, verified by `ls` on both `mod` lists and by
  re-running the probes in "Evidence" above. **Before trusting any D-entry's
  past tense, `ls` the `mod` list.**

## D-018 · "<number> mana of any (one) color" is two nodes, not one
- Why: error group `NumberLiteral` (493 cards, the largest) has a second half
  besides the keyword abilities of D-016: "add one mana of any color" and its
  relatives. 625 printings say "add <n> mana of any color" and 91 say
  "add <n> mana of any **one** color"; neither had a live rule, so both died
  on the number right after "add". `ManaToAdd` could only be a list of mana
  symbols, which is why "{T}: Add {G}." parsed and "{T}: Add one mana of any
  color." did not.
  `deed::add_mana::ManaToAddOfAnyColor { amount }` and
  `NodeKind::ManaToAddOfAnyColor` already existed, unreachable: the only rule
  that ever built them sits in the dead `rules/imperative/add_mana_rules.rs`,
  written against the pre-rename `boseiju_tree::ability_tree::imperative::*`
  types and the misspelled `EnglishPreprosition` token, so it cannot even
  compile. The fix is to port it into `rules/deed/add_mana.rs`, which owns
  `ManaToAdd` today — no tree change needed for that half.
  The "any one color" half does need one, and the point of this entry is why it
  is a **second node** rather than the same one:
  - the restriction is real and is the whole reason the wording differs. "Add
    three mana of any one color" gives three mana of a single color; the
    colorless-filter and Cavern-of-Souls-style cards that say it would be
    misread as free-choice-per-mana if both wordings collapsed into
    `ManaToAddOfAnyColor`. Squeezing the second meaning into the first node
    would lose that silently, which is exactly what the guide warns against.
  - so: a new node `deed::add_mana::ManaToAddOfAnyOneColor { amount }`, a new
    `ManaToAdd::AnyOneColor` variant and a new `NodeKind::ManaToAddOfAnyOneColor`,
    all three appended **last** in their enum so no already exported id moves.
    The node is a twin of `ManaToAddOfAnyColor` — same single `amount` child,
    same `node_tag` — which is the cheapest shape that keeps the distinction.
  - the two rules can never both match: "one" lexes as
    `Number(NumberLiteral { num: 1 })`, the same terminal as the amount, so the
    second rule is the first with an extra `Number` between "any" and "color".
    An input matching one cannot match the other, so no card gains a second
    parse.
- Evidence: before the change "{T}: Add one mana of any color." ->
  `Unexpected token at position 9: "NumberLiteral"`, expecting only
  `ManaToAdd requiring "…::ManaSymbol"`. After it, both
  "{T}: Add one mana of any color." and "{T}: Add three mana of any one color."
  parse end to end, to `mana of any color: amount: 1` and
  `mana of any one color: amount: 3` respectively, and so does the whole of
  **Birds of Paradise** ("Flying\n{T}: Add one mana of any color."). The
  symbol forms are unaffected and unambiguous: "{T}: Add {G}." and
  "{T}: Add {W} or {B}." still parse. The X form,
  "{T}: Add X mana of any one color, where X is …", now reaches the `Where`
  token instead of dying on the number — the next blocker for those cards is
  the "where X is <definition>" clause, not this rule.
- Iteration: 32 (written), 37 (landed).
- Update, iteration 37: iteration 32's entry was never landed — it was written
  and lost with its iteration, and every later handover repeated the claim that
  "the two tree nodes already exist". Only half of that was true. The repo had
  `ManaToAddOfAnyColor`, `ManaToAdd::AnyColor` and `NodeKind::ManaToAddOfAnyColor`;
  it had **no** `ManaToAddOfAnyOneColor`, no `ManaToAdd::AnyOneColor` and no
  `NodeKind::ManaToAddOfAnyOneColor`. Iteration 37 added those three, exactly as
  specified above (one `amount` child, `node_tag` "mana to add kind", the
  variant and the node kind appended last in their enums so no existing id
  moves — `NodeKind` already carries such a tail from D-020's `Them`), and
  wrote the two rules in `rules/deed/add_mana.rs`.
  One detail the entry left open: what the inner "one" of "any one color" is in
  the rule. It lexes as `Number(NumberLiteral { num: 1 })`, so the rule matches
  it as a **raw token**, scaffolding like "of" and "any", not as a
  `ParserNode::Number` child — "any one" is a determiner, and the amount the
  node carries is the outer one. A reduction cannot reject a wrong value
  (`Err` from a reduction is a hard `ParserError::FailedToApplyRule`, not a
  "rule does not apply"), so the rule accepts any literal in that slot; no
  corpus wording other than "one" appears there. The two rules still cannot
  both match the same input, since one needs two number literals and the other
  one.
  Every probe in "Evidence" above was re-verified. Birds of Paradise parses end
  to end, "{T}: Add three mana of any one color." gives
  `mana of any one color: amount: 3`, and "{T}: Add {G}.",
  "{T}: Add {W} or {B}." and "{T}: Add two mana of any color." all parse with no
  ambiguity. Both feature configurations build.
- Update, iteration 38: iteration 37 was rejected, so its code went with it and
  the repo was back to the half-landed state the update above describes — the
  `AnyColor` side present, the `AnyOneColor` side and both rules absent.
  Iteration 38 re-landed exactly what that update specifies and re-verified
  every probe. Two notes for anyone who has to do this a third time:
  `boseiju_tree/src/node_kind.rs` holds **nine** enums, not one; `NodeKind`
  itself ends around line 278 and the `Step(…)` variant near the bottom of the
  file belongs to `TerminalNodeKind`, so "append last in the file" is the wrong
  instruction and the compiler's error for it is a confusing
  "no variant … found for enum `NodeKind`" pointing at the right enum. And the
  pre-existing failure of "{T}: Add {U}, {R}, or {W}." is **not** this group:
  it dies on the comma before "or", because the three-possibility rules here
  expect "<mana>, <mana> or <mana>" with no comma before the conjunction.

## D-019 · the `Reveal` deed, with the revealed object as its own three-way node
- Why: error group `` `Reveal` `` (426 cards) had no rule at all — `reveal`
  lexed as `KeywordAction { keyword_action: Reveal }` and died there, in both
  tenses. The deed itself is modelled exactly like `deed::search`
  (`Reveal<Q> { player, revealed }`, implicit "you" for the imperative form,
  explicit player for the "<player> reveals …" form), so the only real design
  question is what the revealed object is.
  The corpus writes it three ways, and which one it is does **not** follow from
  who reveals:
  - a definite card, which reduces to `CardActive`: "reveal the top three
    cards of your library" (202 printings, already a
    `object::Card::TopCardsOfLibrary`), "reveal that card" (34), "reveal it"
    (21), "reveal those cards" (15).
  - an indefinite card, which reduces to `CardPassive`: "reveal a creature
    card" (95), "reveal a card" (30), "reveal a land card" (21), "reveal a
    nonland card" (18), …
  - a whole zone, which reduces to `ZoneReference`: "reveals their hand" (153),
    "reveal your hand" (5).
  So `revealed` cannot be `object::Card<Q>` the way `MoveCard<Q>` has it: `Q`
  there is the *deed's* form (who does it), and tying the object's definiteness
  to the subject's would make "reveal a creature card" inexpressible in an
  active deed, or "reveal the top card of your library" inexpressible in a
  passive one. Hence a new node
  `deed::reveal::RevealedObject { ActiveCard | PassiveCard | Zone }`, one child
  per variant, plus `NodeKind::RevealedObject` appended last and
  `DeedNodeKind::Reveal` appended last.
  Spelling the card twice (active and passive) is the same compromise D-008
  took for `DamageReceiver`, and for the same reason: the quantifier lives
  inside the reference, so there is no countless card node to collapse them
  into. The alternative — one rule per (player form × object form), twelve
  rules with no shared node — hides the same three-way choice in the rule table
  instead of the tree, so this is the honest shape.
  No card gains a second parse from the two card variants: `QuantifierActive`
  only comes from "target", "<number> target" and "all", never from a bare
  number, so the quantifier-led forms are disjoint; and where they are not
  (the "this <spec>" forms reduce to both), the two `RevealedObject` items feed
  the *same* reveal rule at the same span, which the Earley table dedups into
  one item rather than two completed candidates.
- Evidence: all three object forms and both player forms now parse end to end,
  each to one unambiguous tree — "Reveal the top three cards of your library."
  (`revealed: top cards of player's library: 3`), "Reveal a creature card."
  (`revealed: card reference: … specified creature`), "Reveal your hand."
  (`revealed: owned zone: hand, owner: you`), "Reveal it.",
  "Target opponent reveals a card.", and the passive form inside a trigger,
  "Whenever an opponent reveals a card, draw a card." ->
  `trigger condition … deed (passive form): reveal`. "Reveal three cards.",
  the input both card variants can derive, parses without
  `AmbiguousCandidates`. Both feature configurations build.
  Still blocked, and not by this rule: "target opponent reveals **their**
  hand", the single most common wording, dies on `EnglishPossessive(Their)`
  because `rules/zone.rs` has an owner rule for "your <zone>" and
  "<player>'s <zone>" but none for "their <zone>" — the `Zone` variant is
  already waiting for it.
- Iteration: 35 (written), 36 (landed). Iteration 35 was rejected for a build
  failure in an unrelated, half-finished `player::Them` node and took this
  change with it; iteration 36 re-implemented the entry as written and
  re-verified every probe in "Evidence" above.

## D-020 · "their" is one anaphoric player node, not a specifier
- Why: with D-019 in, the single most common reveal wording — "target opponent
  reveals **their** hand" (153 printings), "reveals the top card of **their**
  library" — still died on `EnglishPossessive(Their)`. `rules/zone.rs` owns an
  owner rule for "your <zone>" (the `AmbiguousToken::Your` + `OwnableZone`
  pair) and one for "<active player>'s <zone>", and nothing for "their
  <zone>", so every zone written with the anaphoric possessive was
  unreachable. The same hole sat in
  `rules/object/card/top_cards_of_library.rs`, which carried a
  **commented-out** "the top cards of their library" rule marked
  `/* Fixme: need context to properly parse this */`, written against the
  pre-rename API (`EnglishPreprosition`, `ParserNode::Card`) and against a
  `PlayerReference::PerviouslyMentionnedPlayer` variant that does not exist.
  That Fixme names the design question: what player is "their"?
  - it is not a specifier. "Their" describes nothing — it is an anaphor,
    resolved against whichever player the surrounding ability named before it
    ("target opponent reveals their hand" is the opponent's hand, "that player
    puts it on top of their library" is that player's). Putting it under
    `SpecifiedPlayer` would need a `PlayerSpecifier` that matches every player
    and distinguishes nothing, and would then let "their" stand alone as a
    subject, which it never does.
  - it is not `You` either, obviously, and collapsing it there would make
    "target opponent reveals their hand" read as the controller's hand — a
    silent wrong answer, the failure mode the guide warns about.
  - so: a new node `player::Them`, a leaf exactly like `player::You` (no
    children, its own `idris::Idris` impl with `COUNT = 1`), a new
    `PlayerReference::Them` variant appended **last** so no existing player
    reference id moves, and `NodeKind::Them` appended last. It is the
    player-side counterpart of `object::PreviouslyMentionned`, and a sibling of
    `You` rather than of `SpecifiedPlayer`, because "their" fills exactly the
    slot "your" fills and carries its count the same way.
  The rules are deliberately in `zone.rs` and not in the reveal module: "their
  <zone>" is zone grammar, and writing it there fixes it for every deed that
  takes a zone at once, not just reveal. The three live rules are the "their
  <ownable zone>" owner rule (one per ownable zone, in the same `.map` as the
  "your" one) and the two ported top-cards rules, "the top card of their
  library" and "the top <number> cards of their library", which replace the
  stale commented-out block rather than sitting next to it.
  No card gains a second parse: `Their` is a distinct terminal from `Your` and
  from the `PlayerActive`-led possessive, so an input matching one of the three
  owner rules cannot match another.
- Evidence: "Target opponent reveals their hand." now parses end to end, to
  `revealed: owned zone: zone: hand, owner: player reference: them`, and so do
  "Target player reveals the top card of their library." and "Target opponent
  reveals the top three cards of their library." The rule generalises past
  reveal as intended: "Target opponent searches their graveyard for a card."
  parses too, through the search deed that already existed. No regression and
  no `AmbiguousCandidates` on the "your" forms — "Reveal the top card of your
  library.", "Search your library for a creature card." and "{T}: Add {G}."
  all still parse. Both feature configurations build.
- Iteration: 36

## D-021 · "from/in <zone>" is one zone specifier on the object, not a deed argument
- Why: the `` `From` `` group (448 cards, the fourth largest) is dominated by one
  shape — a card picked out by the zone it sits in. In the corpus,
  "from your graveyard" occurs 2505 times, "from your hand" 919, "from a
  graveyard" 268, "from their hand" 127, "from their graveyard" 79; the whole
  "card from <some> graveyard" family is 2013 printings on its own. Every one of
  them died on `EnglishPreposition(From)`, because no rule anywhere consumed
  that token after an object.
  Two places could own it. The *deed* could take a source zone — "exile
  <object> from <zone>", "return <object> from <zone> to <zone>" — or the
  *object* could carry the zone as a specifier. The object wins:
  - the restriction is on which objects the reference may pick, and it survives
    the deed. "Target creature card in your graveyard" and "target creature card
    from your graveyard" denote the same set of cards; only the second is about
    to move. Writing it on the deed would need the same zone child on exile,
    return, cast, play, put, reveal and discard, and would still not reach the
    wordings where no deed is in sight ("as long as a creature card in your
    graveyard …").
  - it is where the sibling restrictions already live: `CardSpecifier` already
    carries `Color`, `Owner`, `Another` and `WithCharacteristic`, and
    `rules/object_specifiers/card_specifiers.rs` already builds the "with mana
    value <n>" and "with <keyword ability>" ones.
  So: a new common specifier node `ZoneSpecifier { zone: ZoneReference }` next to
  `OwnerSpecifier` and `ControlSpecifier`, a `NodeKind::ZoneSpecifier` appended
  last, and a `CardSpecifier::Zone(ZoneSpecifier)` variant appended last so no
  existing card-specifier id moves. The parser gets `ParserNode::ZoneSpecifier`
  and three rules: "from <zone>" / "in <zone>" → `ZoneSpecifier` (in
  `common_specifiers.rs`, so every object family can reuse it), "<zone
  specifier>" → `CardSpecifier`, and the two attachment rules the card family was
  missing entirely.
  **"from" and "in" reduce to the same specifier.** They name the same
  restriction from two sides — where the object is now versus where it is leaving
  from — and no rule in the tree distinguishes them. Keeping the preposition as
  data would be recording English, not game state.
  The attachment rules are the second half of this entry, and they were the real
  hole: `ParserNode::CardSpecifiers` was **produced and never consumed**. Nothing
  in the whole rule set attached card specifiers to a `SpecifiedCard`, so
  "card with mana value 3" was as unreachable as "card from your graveyard".
  Two rules fix it, both with the specifiers **after** the kind:
  "<card kind> <card specifiers>" for the kinds written with their own noun
  ("card from your graveyard", "creature from your graveyard") and
  "<card kind> card <card specifiers>" for the ones that spell the marker
  ("creature card from your graveyard"). The pre-kind form
  ("<card specifiers> <card kind> card") is deliberately **not** written: it
  would make "white creature card" ambiguous, because the colour could attach
  either to the creature inside the kind or to the card around it, and the
  corpus gains nothing by it that the creature family does not already parse.
- Evidence: "Reveal a card from your hand." parses end to end, to
  `specified card { kind: card, specifier(s): zone specifier: owned zone: hand,
  owner: you }`, and so do "Reveal a creature card from your hand.", "Reveal a
  card in your graveyard." (the "in" half), "Reveal a card with mana value 3
  from your hand." (two specifiers, which exercises the and-list) and "Target
  opponent reveals a card from their hand." (the D-020 zone owner). No
  regression: "Search your library for an artifact card.", "Reveal the top card
  of your library.", "Target opponent reveals their hand." and "{T}: Add one
  mana of any color." all still parse, and no probe turned up an
  `AmbiguousCandidates`. Both feature configurations build.
  Still out of reach, and both for reasons outside this entry: "from **a**
  graveyard" (268 printings), because `OwnedZone.owner` is a `PlayerReference`
  with no owner-unspecified form, and "from **an opponent's** graveyard" (46),
  because "an opponent" is a passive player and `rules/zone.rs` asks for an
  active one — the same active/passive asymmetry as P-003 and P-004.
- Iteration: 40

## D-021, update: re-implemented in iteration 41, unchanged in design
- Why: iteration 40 wrote this entry and the code, then broke the build on an
  unrelated half-finished supertype-specifier rule — a doc comment containing
  `rules/token/**`, whose `/*` opens a nested block comment in Rust and ate the
  rest of the file (`dev/state/build_error.txt`). The gate reverted the whole
  iteration, so D-021's code went with it while the entry survived. Iteration 41
  re-implemented it from the entry, with no design change: the tree gets
  `ZoneSpecifier { zone: ZoneReference }` under
  `object/specified_object/specifiers/common_specifier/`, `NodeKind::ZoneSpecifier`
  appended last and `CardSpecifier::Zone(ZoneSpecifier)` appended last; the parser
  gets `ParserNode::ZoneSpecifier`, the two "from <zone>" / "in <zone>" rules in
  `rules/object_specifiers/common_specifiers.rs` (one `map` over the two
  prepositions, since they reduce identically), the "<zone specifier>" ->
  `CardSpecifier` lift in `card_specifiers.rs`, and the two attachment rules in
  `rules/specified_object/specified_card.rs`.
- Evidence: re-verified with the debug binary, each probe alone. Parses now:
  "Reveal a card from your hand." (to `specified card { kind: card,
  specifier(s): zone specifier: owned zone: hand, owner: you }`), "Reveal a
  creature card from your hand.", "Reveal a card in your graveyard.", "Reveal a
  card with mana value 3 from your hand." (the and-list of two specifiers) and
  "Target opponent reveals a card from their hand." (the D-020 owner). No
  regression and no `AmbiguousCandidates`: "Search your library for an artifact
  card.", "Reveal the top card of your library.", "Discard a card.",
  "{T}: Add one mana of any color." and — the one derivation worth checking,
  because `rules/deed/move_card.rs` is the only other consumer of
  `EnglishPreposition(From)` — "Return target creature card from your graveyard
  to your hand." all still parse. `EnglishPreposition(In)` has no other consumer
  in the parser at all. Both feature configurations build.
- Iteration: 41

## D-022 · "becomes tapped" is the passive form of the tap deed, not a state-change event
- Why: error group `` `Become` `` (498 cards) is two unrelated grammars under one
  token name. This entry settles the smaller, cleaner half: the ~240 printings
  that say "whenever <permanent> becomes tapped / untapped" (36 "whenever this
  creature becomes tapped", 21 "… becomes untapped", plus the enchanted-land,
  enchanted-artifact and "this land" variants, and the base-form "if it would
  become untapped" of the stun-counter replacement effect).
  There were two candidate models, and the repo already contained a dead
  implementation of the one I did **not** take:
  - **a state-change event.** `boseiju_tree::ability_tree::event` still exports
    `ObjectGainsStateEvent` / `PermanentGainsStateEvent`, and
    `rules/event/object_gains_state.rs` builds them. That file is dead twice
    over: `rules/event.rs` declares no `mod` at all, so nothing under
    `rules/event/` is ever consulted, and the file is written against an
    `Event` enum that no longer exists (today `Event` is a struct whose single
    child is a `PassiveFormDeed`). Reviving it would mean reintroducing an
    `Event` variant — a structural change to an existing node, so a proposal,
    not a decision — and would split "becomes tapped" away from "tap it" even
    though the comprehensive rules make them the same event.
  - **the passive form of the existing tap deed**, which is what I did.
    `deed::tap::TapPassive` and `deed::untap::UntapPassive` (and their
    `ParserNode` variants) already existed, reachable from nothing: `tap.rs`
    built only the active forms and `passive_deeds.rs` had no entry for either.
    So the whole fix is parser-side and purely additive — two
    `<node>Passive -> DeedPassiveForm` entries in `passive_deeds.rs`, and four
    rules in `rules/deed/tap.rs` (two wordings × two tenses, because `Tensed`
    folds the tense into the token id).
  The note at the top of `rules/deed/tap.rs` claiming the passive forms live in
  `rules/event/object_gains_state.rs` is now corrected: it was pointing at the
  dead module, which is very likely why nobody added them.
  Why passive-of-tap is also the *right* model and not just the cheap one:
  "becomes tapped" and "is tapped for mana" are the same game event seen from
  the permanent's side, and `Event { deed: PassiveFormDeed }` is exactly the
  node that says "this deed, observed rather than performed". Keeping the state
  vocabulary for *conditions* ("as long as ~ is tapped", which
  `rules/conditional/permanent_has_state.rs` already builds from
  `intermediate::CardState`) and the deed vocabulary for *events* draws the line
  where the grammar already draws it: `CardState` after a copula is a condition,
  `CardState` after "become" is an event.
  Checked: "Whenever this creature becomes tapped, draw a card." and
  "Whenever equipped creature becomes tapped, it deals 1 damage to each
  opponent." are now whole parsed cards, and "When this creature becomes
  untapped, draw a card." reduces to a passive untap deed. No regression:
  "Untap target creature.", "Tap target creature." and "{T}: Add {G}." still
  parse. Both feature configurations build.
  Not covered, and deliberately: the three other `Become` wordings. "becomes
  blocked" (246 printings) and "becomes the target of a spell or ability" (229)
  are the rest of the event half and each needs a deed that does not exist yet;
  "becomes a 4/4 Juggernaut artifact creature until end of turn" (~400) is the
  deed half and needs a whole type-changing grammar.
- Iteration: 42

## D-023 · the `Counter` deed, with the countered spell as its own two-way node
- Why: error group `` `Counter` `` (337 cards) is two grammars under one token
  name, because "counter" and "counters" both lex to the single untensed
  `intermediate::AmbiguousToken::Counter` — the same token the noun of "put a
  +1/+1 counter on it" would use if it were not already covered by
  `terminal::Counter`. The noun half of the group ("creatures you control with
  counters on them") is a specifier problem; this entry settles the verb half,
  which had no rule at all and no node to build: `Deed` had no `Counter`
  variant and `boseiju_tree::ability_tree::deed` had no `counter` module.
  Built the whole chain on the `Reveal` model of D-019, since that is the
  closest deed in shape (a player, an object, both wordings):
  - new tree node `deed::counter::Counter<Q> { player, spell }` with the
    `CounterActive` / `CounterPassive` aliases, `Deed::Counter`,
    `PlayerAction::Counter` and `DeedNodeKind::Counter` (appended last, so no
    existing deed node kind id moves);
  - new `ParserNode::DeedCounterActive` / `DeedCounterPassive`, their lifting
    rules in `deed/active_deeds.rs`, `deed/passive_deeds.rs` and
    `player_action.rs`, and three deed rules in `rules/deed/counter.rs`.
  Because the token carries no tense, the imperative and the third person are
  told apart by the shape of the rule alone — a leading player reference or the
  lack of one — so the deed needs three rules where a tensed keyword action
  needs four.
  What is countered is its own two-way node `CounteredSpell { ActiveSpell |
  PassiveSpell }` with `NodeKind::CounteredSpell`, for exactly the reason
  `RevealedObject` is one: the quantifier family of the countered spell does not
  follow from the form of the deed. The imperative always targets ("counter
  target spell", 283 printings; "counter target creature spell", 28), while the
  trigger condition always takes a bare one ("whenever a player counters a
  spell"). Fixing the field to `ActiveSpell` would have made the passive rule
  unreachable; fixing it to `PassiveSpell` would have lost every counterspell in
  the corpus.
- Evidence: 467 cards in the corpus contain "counter target"; "Counter target
  spell." (Counterspell) and "Counter target creature spell." are now whole
  parsed cards, as is "Whenever a player counters a spell, draw a card." No
  regression on the noun: "Put a +1/+1 counter on target creature." and
  "Put a +1/+1 counter on this creature.\nSacrifice a creature: Draw a card."
  still parse, and nothing became `AmbiguousCandidates`. Both feature
  configurations build.
  Not covered, and deliberately: "counter target **noncreature** spell" (31
  printings) dies on `NonCreature`, because the whole `Token::NonKind` family is
  consumed by **no rule anywhere in the parser**; and "counter target
  **instant or sorcery** spell" (14) dies on `Instant`, because `SpellKind`
  comes only from the bare "spell" or from a `SpecifiedPermanent`, and instants
  and sorceries are not permanents. Both are gaps in the object grammar, not in
  the deed.
- Iteration: 43

## D-024 · the `LookAt` deed, built as the twin of `Reveal`
- Why: error group `` `LookAt` `` (383 cards) had nothing behind it at all.
  `intermediate::PlayerAction::LookAt` lexes ("look at" in the base form,
  "looks at" in the third person singular) and **no rule anywhere consumed it**,
  so every card containing "look at" died on its first token. There was no
  `deed::look_at` module, no `Deed::LookAt` variant and no `DeedNodeKind` for
  it either, so the whole chain had to be built.
  Looking and revealing differ only in who gets the information, and the corpus
  writes them with the same grammar, so the new node is a twin of
  `deed::reveal::Reveal` rather than a new shape:
  - new tree node `deed::look_at::LookAt<Q> { player, looked_at }` with the
    `LookAtActive` / `LookAtPassive` aliases, `Deed::LookAt`,
    `PlayerAction::LookAt` and `DeedNodeKind::LookAt` (appended last, so no
    existing deed node kind id moves);
  - new `ParserNode::DeedLookAtActive` / `DeedLookAtPassive` /
    `LookedAtObject`, their lifting rules in `deed/active_deeds.rs`,
    `deed/passive_deeds.rs` and `player_action.rs`, and six rules in
    `rules/deed/look_at.rs`.
  What is looked at is its own three-way node `LookedAtObject { ActiveCard |
  PassiveCard | Zone }` with `NodeKind::LookedAtObject`, for exactly the reason
  `RevealedObject` is one (D-019): the quantifier family of the looked-at
  object does not follow from the form of the deed. The imperative takes a
  definite card ("look at the top four cards of your library", 230 printings
  for the one-card form alone) or a zone ("look at target opponent's hand", 9,
  plus 9 more for the "target player's hand" variant),
  while a trigger condition over the same deed takes the passive family.
  Three deed rules, not four: "look at <object>" with an implicit "you",
  "<active player> looks at <object>", and "<passive player> looks at
  <object>". The base-form plural ("whenever players look at …") that
  `rules/deed/reveal.rs` carries has **no** counterpart here —
  `grep -c "players look at"` over the corpus returns 0 — so that rule was
  deliberately left out rather than copied for symmetry.
- Evidence: "Look at the top card of your library.",
  "Look at the top four cards of your library.",
  "Look at target opponent's hand.", "{1}: Look at the top card of your
  library.", "Target player looks at the top two cards of their library." and
  "Whenever a player looks at the top card of their library, draw a card." all
  parse end to end, the last two with the explicit player and the D-020 "them"
  as the library's owner. "Flying\nWhen this creature enters, look at target
  opponent's hand." is a whole parsed card. No regression and no new ambiguity
  on the deed this one copies: "Reveal the top card of your library." still
  parses, unchanged. Both feature configurations build.
  Not covered, and deliberately: what follows the look-at clause on most of
  those cards. 461 printings continue with ". You may …", which dies on `May`
  — see the iteration 44 note, it is a statement-joining gap and not specific to
  this deed — and 117 continue with ". Put one of them …", which dies on the
  partitive "of them".
- Iteration: 44

## D-025 · a sentence boundary joins statements, at the spell ability level
- Why: `SpellAbility` was built from exactly one `Statement`, and the only place a
  dot could be crossed was `rules/imperative_list.rs`, which had three dot rules
  ("<imp>. <imp>", "<imp>. then <imp>", "<imp>. <imp>. <imp>"). An imperative list
  can only hold imperatives, so a sentence could only be followed by another
  *imperative* sentence: the moment the next sentence was of a different statement
  kind — a may ability ("... . you may reveal a creature card from among them"),
  a conditional ("... . if you control a creature, draw a card") — the parse died
  on its first token. That is the `May` failure of 461 look-at printings and of
  every "<effect>. You may <effect>." card in the corpus.
  The fix is to move the dot one level up: two left recursive rules in
  `rules/spell_ability.rs`, "<spell ability>. <statement>" and
  "<spell ability>. then <statement>", with an `append_statement` helper that is
  the exact analogue of `imperative_list::append_imperative`. `SpellAbility.effects`
  is already a `HeapArrayVec<Statement, 12>`, so nothing in the tree changed;
  this is purely a parser side restructure.
  The three dot rules were **removed from `imperative_list.rs` in the same
  commit**, and that is not optional. Keeping them would make "Draw a card. Draw a
  card." derivable twice — one statement of two imperatives, or two statements of
  one — and this parser reports a second derivation as `AmbiguousCandidates`, i.e.
  as a failure, so every dot joined card in the corpus would have been *lost*.
  With the dot joiner living in exactly one place, a sentence boundary has exactly
  one derivation. The comma joiners stay where they were: a comma joins clauses
  *inside* one sentence, a dot ends one, and `imperative_list.rs` now carries a
  comment saying so, so the rules are not put back.
  Consequence for the tree, and why it needs no proposal: a dot joined card used
  to come out as one `SpellAbility` holding one `Statement::Imperatives` of N
  imperatives, and now comes out as one `SpellAbility` holding N statements of one
  imperative each. No node type, variant, child order or child meaning changed —
  only which existing list the clauses land in, and the new shape is the one that
  matches the English: ". " is a sentence break, not a clause break.
  Joining at the spell ability level also reaches every context that embeds one:
  `triggered_ability.rs`, `activated_ability.rs`, `player_action/modal.rs`,
  `replacement_effect/etb_replacement.rs` and the three `imperative/*_rules.rs`
  modules all take a `SpellAbility`, so "When ~ enters, draw a card. Draw a card."
  and "{T}: Draw a card. Discard a card." keep working through the new rule
  instead of the old one.
- Evidence: "Draw a card. You may draw a card." and
  "Look at the top two cards of your library. You may reveal a creature card."
  parse end to end and did not before. No regression and no new ambiguity on what
  the old rules covered: "Draw a card. Draw a card.",
  "Draw a card. Draw a card. Draw a card.",
  "Draw a card. Draw a card. Draw a card. Draw a card. Draw a card.",
  "Draw a card. Then draw a card.", "You gain 3 life. Draw a card.",
  "Create a 1/1 white Soldier creature token. Draw a card. You gain 2 life.",
  "When this creature enters, draw a card. Draw a card.",
  "{T}: Draw a card. Discard a card." and
  "Flying\nWhen this creature enters, draw a card. Draw a card." all still parse,
  each as a single derivation. The statement kinds that swallow a dot themselves
  did not become ambiguous either: "You may draw a card. If you do, draw a card.",
  "You may draw a card. If you don't, discard a card." and
  "Draw a card. If you control a creature, draw two cards instead." all parse.
  Both feature configurations build.
  Not covered, and deliberately: a bulleted mode still cannot end in a dot —
  `player_action/modal.rs` has no `Dot` anywhere, so "Choose one —\n• Draw a
  card.\n• Draw two cards." fails, before this change on the dot and after it on
  the newline that follows the dot. Same gap, one token later.
- Iteration: 45

## D-026 · an and joined ability list grants as one gain ability modification
- Why: "creatures you control have deathtouch and lifelink", "this creature has
  hexproof and indestructible" and "creatures you control get +1/+1 and have
  flying and vigilance" all name several abilities in one clause. The rules in
  `rules/object_mods/` took exactly one `Ability` each, so the conjunction died on
  its "and" (error group `` `And` ``, 485 cards). The question a fix has to answer
  is whether two abilities granted by one clause are one modification or two.
  They are **one**: `ObjectGainAbility.ability` is an `AbilityTree`, which already
  holds a list, and a card that grants two abilities at once grants them as a
  single effect, so the whole list goes into one
  `ObjectMod::GainAbility` rather than one modification per ability. That keeps the
  modification list meaning "the distinct things this effect does to the object" —
  a power and toughness change plus an ability grant stay two modifications, as
  `creature_get_p_t_and_has_ab.rs` already built them. The shared builder is
  `rules/object_mods::gained_ability_tree`.
  Nothing in the tree changed: no node, variant, child or child order. This is the
  same shape `continuous_effect_kind/object_gains_abilities_rules/object_have_ab.rs`
  already used for its own two and three ability rules, so the two parallel
  grammars agree on it.
  Arity is written out rather than left recursive, like the comma rules in
  `rules/keyword_ability/multiple_keyword_abilities.rs`: one rule for "A and B" and
  one for "A, B, and C". A left recursive list would make "A and B" derivable both
  as a two element list and as a one element list extended once, and this parser
  reports a second derivation as `AmbiguousCandidates`, that is as a failure.
  The same reasoning covers the verb slot. "have"/"has"/"gains" and the
  "get ... and have" / "gets ... and has" agreement pairs are generated from one
  table each (`ability_gaining_verbs`, `agreeing_verb_pairs`) instead of being
  copied per tense, and the mixed agreements are deliberately absent: no card says
  "gets +1/+1 and have vigilance".
- Evidence: "This creature has hexproof and indestructible.",
  "Creatures you control have deathtouch and lifelink.",
  "Creatures you control have flying, vigilance, and haste.",
  "Target creature gains flying and haste until end of turn.",
  "Creatures you control get +1/+1 and have vigilance.",
  "Creatures you control get +1/+0 and gain trample until end of turn." and
  "Creatures you control get +1/+1 and have flying and vigilance." all parse and
  did not before. Two whole cards from the error list now parse end to end:
  "First strike\nOther Knight creatures you control get +1/+1 and have
  indestructible." and "As long as you control a Human, this creature has hexproof
  and indestructible.". No regression and no new ambiguity on the single ability
  wordings: "Creatures you control have deathtouch.",
  "Equipped creature gets +1/+1 and has reach.",
  "Target creature gains flying until end of turn.",
  "Target creature gets +2/+2 and gains trample until end of turn.",
  "Equipped creature gets +2/+1.\nEquip {2}" and
  "Whenever this creature attacks, creatures you control get +1/+1 and gain trample
  until end of turn." all still parse, each as a single derivation. Both feature
  configurations build.
  Not covered, and deliberately: a three ability list *after* a power and toughness
  change ("get +1/+1 and have flying, vigilance, and haste") still fails, on the
  comma — 95 printings have two abilities there, almost none have three. Bare
  "A and B and C" without commas is 4 printings in the whole corpus and was left
  out for the same reason.
- Iteration: 47

## D-027 · the `Mill` deed, built as the twin of `Draw`
- Why: "mill <n> cards" had no rule anywhere, so every card containing it died on
  its first mill token (error group `` `Mill` ``, 276 cards). `Mill` already lexes
  as `Token::KeywordAction(Tensed { token: KeywordAction { keyword_action:
  mtg_data::KeywordAction::Mill, .. }, .. })`, in both `BaseForm` ("mill four
  cards", "whenever you mill a card") and `ThirdPersonSingularPresent` ("target
  player mills four cards"), so this was a missing-rule group, not a vocabulary
  gap, and `rules/deed/mill.rs` did not exist at all.
  The design question is which existing deed milling is shaped like. It is
  **`Draw`**, exactly: a player and a number of cards, nothing else. The library
  that is milled and the graveyard the cards land in are always the milling
  player's own, so neither is a child — the same reason `Draw` does not name the
  library it draws from. `Reveal`/`LookAt` were the wrong model: they carry an
  object, because what is revealed varies (a card, a hand, a zone), while what is
  milled is only ever a count of cards off the top.
  So `deed::mill::Mill<Q> { player, amount }` is a copy of `deed::draw::Draw<Q>`,
  with `MillActive`/`MillPassive` aliases, and the four rules in
  `rules/deed/mill.rs` mirror `rules/deed/draw.rs` one for one: the implicit-"you"
  form ("mill three cards"), the active explicit-player third person ("target
  player mills four cards"), and the passive explicit-player form in both the
  third person ("a player mills a card") and the base form ("whenever you mill a
  card"). The mixed combinations are deliberately absent, as in `draw.rs`: an
  active subject never takes the base form, because the imperative has no subject.
  Additive tree changes only, all appended last so that no existing id moves:
  `Deed::Mill`, `DeedNodeKind::Mill`, `PlayerAction::Mill`, plus the parser's
  `ParserNode::DeedMillActive`/`DeedMillPassive` and the three lifting rules in
  `deed/active_deeds.rs`, `deed/passive_deeds.rs` and `player_action.rs`.
  No node, variant, child or child order changed.
- Evidence: "Mill three cards.", "Target player mills ten cards.",
  "Each opponent mills a card.", "Target player mills X cards and you gain X
  life." and "Whenever you mill a card, draw a card." all parse and did not
  before, each as a single derivation; the last three are whole cards from the
  error list end to end. "Draw two cards." still parses unchanged. Both feature
  configurations build.
  Not covered, and deliberately: "mill cards equal to ..." and "mill that many
  cards" need the non-literal amount grammar, which is a `Number` question and not
  a mill one; "each player mills their library" is a zone, not a count, and has no
  printing that reaches a rule yet.
- Iteration: 48

## D-028 · "~" reduces to a self referencing creature in both forms
- Why: "~ has first strike.", "~ gets +1/+1." and "~ gets +1/+0 and has haste."
  all died on the verb, while the same sentences with "this creature" as the
  subject parsed. The cause is an asymmetry, not a missing grammar:
  `rules/object/creature/self_referencing.rs` gives "this creature" **two** rules,
  one per form, but gives "<card own name>" only the **passive** one. Every
  modification rule in `rules/object_mods/` asks for a `CreatureActive`, so a card
  that names itself as the subject of a static ability had no derivation at all.
  The fix is the missing twin: "<card own name>" → `CreatureActive`, a copy of the
  passive rule next to it. No tree change, no new node, one rule.
  The question this had to answer is whether two forms of the same word introduce
  an ambiguity. They do not: `CreatureActive` and `CreaturePassive` are distinct
  node ids, so a rule slot admits exactly one of them, and a sentence gets a second
  derivation only if two rules with the *same* merged node accept it. The active
  and passive deed families lift into `DeedActiveForm` and `DeedPassiveForm`
  respectively, which are also distinct, and triggers only ever consume the
  passive one while imperatives only ever consume the active one. Probed, and all
  single derivations.
  This is the same shape as the permanent side, where "<card own name>" has an
  *active* rule in `rules/object/permanent.rs` and no passive one; that gap is not
  filled here because no wording was found to need it, and filling it blind would
  be the kind of symmetric-looking change that is only testable against the corpus.
- Evidence: "~ has first strike.", "~ gets +1/+1." and "~ gets +1/+0 and has
  haste." all parse and did not before, each as a single derivation. No regression
  and no new ambiguity on the wordings where "~" was already consumed, in either
  form or as an object: "Whenever ~ attacks, draw a card.",
  "When ~ enters, draw a card.", "~ deals 3 damage to any target.",
  "~ can't block.", "~ enters tapped.", "Sacrifice ~: Draw a card." and
  "Whenever ~ or another creature you control enters, draw a card." all still
  parse. Both feature configurations build.
- Iteration: 48

## D-029 · "this card" reduces to an active card, written against the bare noun
- Why: `` `Card` `` was the largest error group, 471 cards, and almost every
  example in it is the same noun phrase: "return **this card** from your graveyard
  to the battlefield", "you may cast **this card** from your graveyard", "exile
  **this card** from your hand". Probing it gives the same shape D-028 found on
  creatures, one family over: `rules/object/card.rs` gives
  "this <specified card>" only the **passive** rule and gives "<card own name>"
  only the **active** one, so a card that refers to itself as "this card" had no
  derivation in any imperative. Proof is the pair
  "Return ~ from your graveyard to your hand." (parses) against
  "Return this card from your graveyard to your hand." (dies on `Card`, with the
  expectation set asking for a creature or an enchantment, i.e. for the permanent
  path). "Exile ~." against "Exile this card." fails the same way, so it is not
  one deed's slot but `CardActive` itself that was unreachable.
  The decision inside the fix is what the rule consumes. The symmetric move is to
  mirror the passive rule exactly, `This` + `SpecifiedCard`, but that is wrong
  here: `SpecifiedCard` also covers the kinds that carry a noun of their own, and
  those already reach `CardActive` through the permanent path ("this creature" is
  a `CreatureActive`, which lifts to `PermanentActive`, which lifts to
  `CardActive` by `to_card()`). A mirrored rule would give those a *second*
  derivation of the same node over the same span. That is not caught as an
  ambiguity — `EarleyItem`'s `PartialEq` ignores backpointers, so only the top
  level `AbilityTree` completion is checked for ambiguity and an interior one
  silently keeps whichever derivation was inserted first. The two derivations are
  not equivalent: `Card::SelfReferencing` throws the kind away, while
  `permanent.to_card()` keeps it, so the mirrored rule would have been a coin flip
  on whether "this creature" loses its creature-ness, invisible to the corpus
  count. Writing the rule against the bare `GameTerm::Card` token instead leaves
  every other noun on its existing, richer path and adds a derivation only where
  there was none. "this <kind> card" in the active voice is not covered and does
  not need to be: no printing writes it.
  The passive rule next door has the same shadowing latent in it and is left
  alone — it is pre-existing, no wording was found that exercises it, and
  narrowing it would be a subtractive change.
- Evidence: "Return this card from your graveyard to your hand.",
  "Return this card from your graveyard to the battlefield." and
  "{1}{W}: Return this card from your graveyard to the battlefield." all parse and
  did not before, the last being a whole card from the error list end to end.
  "Exile this card." now dies on `Dot` instead of on `Card`, i.e. the card is
  consumed and only the zoneless exile deed is missing. No regression on the
  wordings the permanent path owns or on the self referencing ones:
  "Return this creature from your graveyard to your hand.",
  "Sacrifice this creature.", "Return ~ from your graveyard to your hand.",
  "Exile ~.", "~ has first strike.", "Whenever ~ attacks, draw a card." and
  "Draw two cards." all still parse. Both feature configurations build.
- Iteration: 49

## D-030 · the `Blocks` deed, built as the mirror of `Attack`
- Why: `` `Blocks` `` was 279 cards and every one of them died on its first
  `CardActions::Blocks` token in a trigger: "whenever this creature blocks",
  "whenever a creature blocks a black or red creature", "when this creature attacks
  or blocks". The token has always lexed; what was missing is a deed.
  The trap on the way in is that `rules/event/creature_performs_action/creature_blocks_action.rs`
  already contains a "<passive creature> blocks" rule, and it even fills a
  `blocked_creature` field. It is **dead code**: `rules/event.rs` declares no
  `mod creature_performs_action;`, and the `event::Event` it builds
  (`Event::CreaturePerformsAction`) is a variant of an enum that no longer exists —
  `Event` is now a struct with a single `deed` child. So the whole `rules/event/`
  subtree is the same trap as `rules/keyword_action/**` and
  `rules/continuous_effect_kind/object_gains_abilities_rules/`: the only live route
  from a verb to a trigger is `<deed> → DeedPassiveForm → Event`.
  Built on the `Attack` model, which is blocking's near twin:
  - new tree node `deed::blocks::Blocks<Q> { creature, blocked_creature }`, with
    its `Deed::Blocks` and `DeedNodeKind::Blocks` entries appended last;
  - four rules in `rules/deed/blocks.rs`, the intransitive "<creature> blocks" and
    the transitive "<creature> blocks <passive creature>", each in both forms, plus
    the two lifting rules in `deed/active_deeds.rs` and `deed/passive_deeds.rs`;
  - a bare "blocks" rule in `deed/shared_subject.rs`, so that the second verb of
    "when this creature attacks or blocks" gets the anaphoric subject the same way
    the bare "attacks" of "whenever ~ enters or attacks" already does.
  Two shape decisions. `Blocks` is a plain struct, not an enum like `Attack`: only
  a creature ever blocks, so there is no player branch to mirror, and the thing
  `Attack` splits on does not exist here. And `blocked_creature` is a
  `PassiveCreature` regardless of the form of the blocker, because the attacker
  that is blocked is only ever described, never acted upon — the same reason
  `PlayerAttack::attack_with` is passive in both forms.
  The active form has no wording in the corpus that reaches it — "blocks" is never
  an imperative — but it is declared anyway, because a deed generic over the
  quantifier needs both instantiations and every other deed family declares both.
  It costs nothing: probed, it introduces no ambiguity, since "this creature"
  reduces to both forms but only the passive one can feed a trigger.
- Evidence: "Whenever this creature blocks, draw a card.",
  "Whenever this creature blocks a creature, draw a card.",
  "When this creature attacks or blocks, draw a card.",
  "Whenever ~ attacks or blocks, draw a card." and
  "Whenever a creature blocks a black or red creature, draw a card." all parse and
  did not before, each as a single derivation. No regression on the wordings that
  already consumed the same token through other grammars: "This creature can't
  block.", "~ can't block." and "This creature can't be blocked." all still parse,
  as do "Whenever this creature attacks, draw a card.",
  "Whenever ~ enters or attacks, draw a card." and "Draw two cards.".
  Both feature configurations build.
  Not covered, and deliberately: the passive voice "becomes blocked (by <object>)"
  still dies on `Become`, which is a `Become`-grammar question and not a blocking
  one.
- Iteration: 49

## D-031 · `BecomesBlocked`, the passive voice of blocking, as a node of its own
- Why: `` `Become` `` (286 cards) and the tail of `` `Blocks` `` are the same
  wording: "whenever ~ becomes blocked", "whenever ~ becomes blocked by a
  creature", "whenever ~ blocks or becomes blocked (by …)". D-030 built the
  active voice (`deed::blocks::Blocks { creature, blocked_creature }`, where
  `creature` is the *blocker*) and deliberately left the passive one.
  Iteration 49's handover expected the passive voice to be two more rules
  building `Blocks`, with the "by <creature>" object filling `creature` and the
  subject filling `blocked_creature`. That cannot be done, and the corpus says
  why: `grep -o "becomes blocked[^,.]*"` gives **168 printings of the bare
  "becomes blocked"** against 61 that go on to name a blocker with "by". In the
  bare form the blocker is unsaid, so it cannot be the node's required child —
  and in `Blocks` it is exactly that (`blocked_creature` is the `Option`, so
  `creature` is mandatory). Making `Blocks::creature` optional would change the
  meaning of an existing child, which is subtractive and needs the user.
  So the passive voice is its own node, `deed::becomes_blocked::BecomesBlocked<Q>
  { creature, blocking_creature }`, the exact mirror of `Blocks`: `creature` is
  the creature that becomes blocked — the one the text names first, always
  present — and `blocking_creature: Option<PassiveCreature>` is the blocker,
  present only when the text writes "by <creature>". Each voice makes a
  different participant mandatory, which is the whole reason the two nodes are
  two. Both read backwards from each other on purpose, and both say so in a doc
  comment, because `Blocks { creature }` and `BecomesBlocked { creature }` name
  opposite roles.
  Appended, so no existing id moves: `Deed::BecomesBlocked` and
  `DeedNodeKind::BecomesBlocked` last in their enums, `DeedBecomesBlocked{Active,
  Passive}` in `ParserNode` next to `DeedBlocks*`.
  Three rule sites, all off the `Become` token, because "blocked" is tenseless
  (D-030): `rules/deed/becomes_blocked.rs` has the subject-bearing forms, with
  and without "by <passive creature>", each in both quantifier forms and each in
  both the tenses the corpus writes ("becomes" on a trigger, "become" under a
  modal), exactly as `deed/tap.rs` does for "becomes tapped"; `deed/active_deeds.rs`
  and `deed/passive_deeds.rs` lift them; and `deed/shared_subject.rs` gets the
  subjectless "becomes blocked (by <creature>)" for the second alternative of
  "whenever ~ blocks or becomes blocked", which is 85 printings on its own. Note
  that there the shared subject plays a *different role* in each alternative —
  blocker in "blocks", blocked in "becomes blocked" — which is what the wording
  means, and is handled by each alternative putting the anaphoric
  `PreviouslyMentionned` in its own node's own slot.
  The active form has no wording in the corpus, as for `Blocks`: it is declared
  because a deed generic over the quantifier needs both instantiations and every
  other deed family declares both, and probing shows it introduces no ambiguity,
  since "this creature" reduces to both forms but only the passive one feeds a
  trigger.
- Evidence: "Whenever this creature becomes blocked, draw a card.",
  "Whenever this creature becomes blocked by a creature, draw a card.",
  "Whenever enchanted creature becomes blocked, draw a card.",
  "Whenever ~ becomes blocked, ~ gets +1/+1 until end of turn.",
  "Whenever this creature blocks or becomes blocked, draw a card." and
  "Whenever this creature blocks or becomes blocked by one or more blue
  creatures, draw a card." all parse and did not before, the last two as a single
  derivation with the shared subject spelled "previously mentionned" in the
  second alternative. No regression on the active voice or on the other
  consumers of the same tokens: "Whenever this creature blocks, draw a card.",
  "Whenever this creature blocks a creature, draw a card.",
  "Whenever a creature blocks a black or red creature, draw a card.",
  "When this creature attacks or blocks, draw a card.",
  "Whenever ~ attacks or blocks, draw a card.", "This creature can't be blocked."
  and "Whenever ~ becomes tapped, draw a card." all still parse. Both feature
  configurations build.
- Iteration: 50

## D-032 · "that player" is an anaphoric player reference, not a counted one
- Why: `` `Player` `` (351 cards) and a large slice of every group downstream of
  it are one noun phrase the parser had no derivation for at all:
  `grep -c "that player" mtg_cardbase/data/cards.jsonl` is **1432 printings**,
  and `grep -o "damage to that [a-z]*"` makes "that player" the single most
  common damage receiver after the counted ones (161, ahead of "that creature"
  at 95). `That player draws a card.` died on the `Player` token itself, with
  the expectation set asking only for `CreatureActive`/`CreaturePassive`, i.e.
  nothing in the grammar even predicted a player there.
  The cause is that every existing player rule in `rules/player.rs` either
  consumes a whole word of its own ("you", "defending player") or is
  `<quantifier> player` / `<quantifier> opponent`. "that" is neither: it lexes
  as `EnglishDemonstrative::That`, which no quantifier rule consumes — and it
  should not, because "that player" names no count. It points back at a player
  the surrounding text already picked out, exactly as "it" and "that creature"
  point back at an object (`object::PreviouslyMentionned`, already built by
  `rules/object/creature/previously_mentionned.rs`) and as "their" does
  (`player::Them`, D-020).
  So `PlayerReference<Q>` gains a `PreviouslyMentionned(object::PreviouslyMentionned)`
  variant, reusing the existing anaphor node rather than minting a player-side
  copy of it — `Them`'s doc comment already calls itself "the player-side
  counterpart of `object::PreviouslyMentionned`", so the two are the same idea
  and the distinction between them is the word, not the referent. Appended last,
  after `Them`, so no existing player reference id moves; no `NodeKind` is
  needed, since `PreviouslyMentionned` has one and `PlayerReference` has one.
  One thing had to come with it: `idris_derive::Idris` on `PlayerReference`
  recurses into tuple-variant payloads, so the payload type must implement
  `Idris`. `PreviouslyMentionned` did not, because until now it only ever sat in
  enums that do not derive `Idris` (`Creature`, `Permanent`, `DamageReceiver`).
  It gets the same hand-written trivial impl `Them` already carries
  (`COUNT = 1`, `id() == 0`). That is purely additive: an impl cannot move an id,
  and no enum that derives `Idris` held the type before.
  Two rules in `rules/player.rs`, the module named after the node they build:
  `That` + `PlayerSpecifier::Player` to `PlayerActive` for the acted-upon
  wordings ("that player draws a card", "that player sacrifices a creature") and
  the same to `PlayerPassive` for the described ones ("whenever ~ deals combat
  damage to that player", "that player's graveyard"), which is the two-voice
  shape every other reference family in this file already has. The rule is
  written against the two raw tokens, not against a quantifier, so it adds a
  derivation only where there was none and shadows nothing: "target player" and
  "each player" keep their `SpecifiedPlayer` path untouched. "that opponent"
  (1 printing) is deliberately not covered.
  The known cost is the one D-008 already booked: a player that reduces to both
  voices now has two derivations of the same `DamageReceiver`, since
  `DamageReceiver` has a variant per voice. That is pre-existing and still waits
  on P-004; both derivations spell the same tree.
- Evidence: "That player draws a card." and
  "This creature deals 1 damage to that player." both parse end to end and did
  not before, the first coming out as `draw / player reference / previously
  mentionned`. "Exile target card from that player's graveyard." now consumes
  the whole zone and dies on the zoneless exile deed downstream instead of on
  `Player`. No regression on the counted forms: "Target player draws a card."
  still parses with its `specified player / target quantifier` path. Both
  feature configurations build.
- Iteration: 51

## D-033 · `DamageReceiver` gains a creature variant, for the anaphoric form only
- Why: "deals <n> damage to that creature" is 95 printings
  (`grep -o "damage to that [a-z]*"`), and it is where iteration 50's two
  `` `Become` `` cards came to rest. The wall is the one P-004 describes:
  `DamageReceiver::Reference(DamageReceiverReference { quantifier, kind })` puts
  a quantifier in front of its kind, and `DamageReceiverKind::Creature` holds a
  bare `SpecifiedCreature`, so only a *counted* creature can reduce there.
  "that creature" names no count, so it had no derivation at all — proof is the
  pair "Destroy that creature." (parses, so `Creature::PreviouslyMentionned`
  reduces fine) against "This creature deals 1 damage to that creature." (died on
  `Dot`, the sentence never finishing because the receiver never reduced).
  The fix is D-008's, one noun over: `DamageReceiver::Creature(ActiveCreature)`,
  appended last, the exact mirror of `Player(ActivePlayerReference)`. A creature
  reference carries its own count when it has one, so it belongs directly under
  `DamageReceiver`, not under the quantifier-plus-kind pair. P-004 still proposes
  the real fix and stays open; this is the same stated additive workaround.
  The decision inside the fix is what the rule consumes, and it is D-029's
  reasoning verbatim. Unlike the player branch, the creature branch is *not*
  unreachable: "target creature" already reaches a receiver through the kind
  path. A rule over a whole `CreatureActive` would therefore give every counted
  creature a second derivation of the same receiver over the same span — and
  that is not reported, because `EarleyItem`'s `PartialEq` ignores backpointers
  and only the top-level `AbilityTree` completion is ambiguity-checked, so an
  interior double derivation silently keeps whichever was inserted first. The
  two are not equivalent (`Creature` keeps the specifiers and the count under a
  creature reference; `DamageReceiverReference` keeps them under a quantifier
  plus a specified creature), so it would have been a coin flip invisible to the
  corpus count. The rule is therefore written against the two raw tokens
  `That` + `CardType(Creature)`, in `rules/object/damage_receiver.rs`, the module
  named after the node it builds. It adds a derivation only where there was none.
  The other anaphoric nouns in the same slot — "that permanent" (30), "that land"
  (13), "that artifact" (8), "that spell" (5) — are not covered. Each wants its
  own variant on the same pattern, which is cheap to add once this shape is
  agreed; adding them blind would be five variants for wordings not probed.
- Evidence: "This creature deals 1 damage to that creature." parses and did not
  before, as `damage receiver / creature / previously mentionned` — the narrow
  derivation, checked rather than assumed. "Whenever this creature blocks or
  becomes blocked by a creature, this creature deals 1 damage to that creature."
  now parses end to end, trigger and effect, which is iteration 50's leftover
  card. No regression and no second derivation on the counted forms:
  "This creature deals 1 damage to target creature." still comes out through
  `damage receiver reference / count / kind`, and
  "This creature deals 2 damage to any target." still comes out as `any target`.
  Both feature configurations build.
- Iteration: 51

## D-034 · the anaphoric "that <noun>" belongs in the noun's own object module
- Why: iteration 51 added the anaphor for "that player" (D-032) and for
  "that creature" as a damage receiver (D-033), and left the other nouns for a
  later iteration on the assumption they were a damage-receiver question. They
  are not: probing shows the anaphor is missing **one level down**, in the
  object families themselves. `that spell` is 465 cards in the corpus,
  `that permanent` 163, `that land` 75, `that artifact` 33, and none of them
  reduced to anything at all — `Counter that spell.` and `Destroy that land.`
  both died on the bare noun with only `CreatureActive`/`PlayerActive`
  predicted, i.e. nothing in the grammar looked for a spell or a land there.
  Only `Creature` (via `rules/object/creature/previously_mentionned.rs`) and
  `Card` (D-029) had the anaphor.
  So the fix is not four more `DamageReceiver` variants, which would have bought
  only the 56 printings of "deals <n> damage to that <noun>"; it is two rules —
  the active and the passive voice — in each noun's own `rules/object/<noun>.rs`,
  the module named after the node they produce. No tree change was needed:
  `Spell`, `Permanent`, `Land` and `Artifact` all already carry a
  `PreviouslyMentionned` variant, used today only by the "it" rules that sit
  right above the new ones.
  Two decisions inside the fix, both following the established anaphor shape:
  - **Written against the raw tokens**, `That` plus the bare noun, not against a
    whole `SpecifiedSpell`/`SpecifiedPermanent`. This is D-029's and D-033's
    reasoning: the counted wordings ("target spell", "target land") already have
    a derivation through the quantifier plus specified-object rules, so a rule
    over the specified object would give them a second derivation of the same
    node over the same span — invisible, since only the top-level `AbilityTree`
    completion is ambiguity-checked. The raw-token rule adds a derivation only
    where there was none. The nouns are not all the same token family:
    "land", "artifact" and "enchantment" lex as `CardType`, while "permanent"
    and "spell" lex as `GameTerm`.
  - **Both voices**, as `creature/previously_mentionned.rs` does, because the
    anaphor appears both acted upon ("counter that spell", "destroy that land")
    and merely described ("if that spell's mana value was 2 or less"). That the
    two voices share a span is the same pre-existing cost the creature anaphor
    pays, and it is what P-004 would collapse.
  "that enchantment" (4 printings) is deliberately left out: it is below the
  noise floor and would be a fifth copy of the rule for no measurable gain.
- Evidence: `Counter that spell.` parses and did not before, as
  `counter / countered / spell / previously mentionned`.
  `Destroy that land.`, `Destroy that artifact.` and `Destroy that permanent.`
  all parse and did not before. No regression and no second derivation on the
  counted forms: `Counter target spell.` still comes out through
  `spell reference / count / specified spell`, and `Destroy target land.` /
  `Destroy target artifact.` still come out through
  `permanent reference / count / specified permanent`.
  "~ deals 1 damage to that permanent." now consumes the whole receiver phrase
  and dies on the damage receiver downstream instead of on the noun. Both
  feature configurations build.
- Iteration: 53

## D-035 · the trailing conditional clause is a second word order over `ConditionalImperative`
- Why: `Statement::ConditionalImperative` already carries exactly the shape a
  trailing conditional needs — a `Conditional`, the clause it governs, and an
  optional else-clause — but the only orders the grammar had were the two
  *leading* ones in `rules/statement/conditional_imperative.rs`:
  "if `<condition>`, `<imperatives>`" and the replacement form
  "`<imperatives>`. if `<condition>`, `<imperatives>` instead". An imperative
  could therefore be preceded by a condition but never followed by one, so
  `Draw a card if you control a creature.` died **on the `If` token** with the
  expectation set asking only for `Dot`, `Comma`, `And` or `For`. The same hole
  blocked the whole `` `Unless` `` group (403 cards): `EnglishConditional::Unless`
  already lexes and `Conditional::Unless` / `ConditionalUnless` already exist in
  the tree, but **no rule anywhere built them** — grepping the parser for
  `ConditionalUnless` and for `EnglishConditional::Unless` returned nothing, so
  that whole tree branch was dead code waiting for its word order.
  So the fix is two rules, in the module that already produces the node, and
  **no tree change at all**:
  - `<imperative list> "if" <condition>` → `Conditional::If`
  - `<imperative list> "unless" <condition>` → `Conditional::Unless`
  both with `cond_not_met_clause: None`.
  Three decisions inside the fix:
  - **The trailing order is a separate rule, not an alternative of the leading
    one**, and the two can never derive the same sentence: the leading form
    always has a comma between the condition and the imperatives, the trailing
    form never has one between the imperatives and the "if". So no counted
    wording gains a second derivation of the same node over the same span.
  - **The left side is an `ImperativeList`, not a single `Imperative`**, to
    mirror the leading rule. An `ImperativeList` of one is the common case, and
    in English the trailing clause scopes over the whole preceding list
    ("draw a card and gain 2 life if you control a creature"), which is what the
    list-level attachment says.
  - **"unless" negates in the `Conditional`, not in the clause.** The node's
    `condition_met_clause` is the clause the conditional *governs*, and
    `Conditional`'s own doc comment already defines `Unless` as "requires that
    the condition has not been met", so "sacrifice this creature unless you
    sacrifice two lands" puts the sacrifice in `condition_met_clause` under a
    `Conditional::Unless`. No extra field and no inversion in the rule.
- Evidence: `Draw a card if you control a creature.` and
  `Sacrifice this creature unless you control a creature.` both parse end to end
  and did not before, the second one as
  `conditional imperative / conditional / unless / player controls permanent` —
  the first `ConditionalUnless` the parser has ever produced. The trailing form
  also works inside a trigger
  (`When this creature enters, draw a card if you control a creature.`) and next
  to a second statement (`Draw a card if you control a creature. Draw a card.`).
  No regression on the two leading orders: `If you control a creature, draw a
  card.` and `Draw a card. If you control a creature, draw two cards instead.`
  both still parse. Both feature configurations build.
  What is *not* fixed, and is the next blocker on both groups, is the condition
  itself: `unless its controller pays {2}` dies on `Its`, `unless you pay {1}`
  dies on `Pay`, and `an opponent sacrifices a land` does not reduce to a
  `Condition` even in the **leading** position — so that gap is one level down,
  in `rules/conditional/`, not in the word order fixed here.
- Iteration: 54

## D-036 · "its owner" and "its controller" are anaphoric possessives, not object descriptions
- Why: the possessive anaphors had no derivation at all, and they are the largest
  single wording left in the corpus — `its owner` is **1498 printings**,
  `its controller` **650**, 2148 together. `Return target creature to its owner's
  hand.` died on the `ObjectOwner` token and `Counter target spell unless its
  controller pays {2}.` died on `Its`, both at the possessive itself. The parser
  already had the non-anaphoric forms, `<permanent active>'s controller` and
  `<card active>'s owner` in `rules/player.rs`, so the gap was only the pronoun
  that names no object of its own. This is the same shape as D-029, D-032 and
  D-034, one level up: the anaphor stands where a counted object would.
  **No tree change was needed**: `ObjectController` and `ObjectOwner` already
  hold a boxed object, and `Permanent` and `Card` already carry the
  `PreviouslyMentionned` variant those two rules put in it.
  Three decisions inside the fix:
  - **The two rules are not symmetric, because the lexer is not.** "its owner"
    is lexed as a *single* token, `terminal::OwnerSpecifier::ObjectOwner`, while
    "its controller" is two, `EnglishPossessive::Its` plus
    `PlayerSpecifier::Controller`. The greedy lexer always prefers the longer
    token, so there is no way to get `Its` + `Owner` and the owner rule has to
    match the fused token. Checked with the debug binary's token dump rather
    than assumed — writing the owner rule against `Its` would have compiled and
    silently never fired. `OwnerSpecifier` was until now consumed by **no rule
    at all** (its own doc comment asks "is this bullshit?"), so matching
    `ObjectOwner` adds no second derivation anywhere; its `YouOwn` /
    `YouDontOwn` siblings are object specifiers, a different job, and stay
    unconsumed.
  - **The object the possessive owns spans the possessive itself**, not
    `span.empty_at_start()`. An elided subject ("draw a card" → you) is invisible
    in the text and takes an empty span, but "its" *is* written: it is the
    anaphor, so the `PreviouslyMentionned` it builds spans those three letters,
    the way "it" and "that permanent" do in their own rules.
  - **Active only, mirroring the two rules above them.** `ObjectController` and
    `ObjectOwner` are reached through `PlayerActive`, and the pre-existing
    `<object>'s controller` rule produces only that, so the anaphors do too.
    Giving them a passive counterpart as well is the parameterised-quantifier
    question already filed as P-003, not something to settle here.
  - **"its controller" owns a `Permanent`**, because that is what
    `ObjectController` holds, even where the text means a spell ("unless its
    controller pays"). The anaphor is deliberately unresolved, so the compromise
    costs nothing a resolver would not have to redo anyway, and it keeps the
    anaphoric and the explicit form building the same node.
- Evidence: `Return target creature to its owner's hand.` parses end to end and
  did not before, as `to / owned zone / zone: hand / owner: object's owner /
  card / previously mentionned` — the whole effect, which is one of the most
  printed in the game. `Return it to its owner's hand.` and
  `Its controller draws a card.` / `Its controller sacrifices a creature.` also
  parse and did not before. On the biggest `Unless` wording,
  `Counter target spell unless its controller pays {2}.` now consumes "unless
  its controller" and dies on `Pay` instead of on `Its`, i.e. two blockers
  further than before this iteration. No regression: `Return target creature to
  its owner's hand. Draw a card.` and `Target player draws two cards.` both
  parse, and the only other rule that matches `Its` wants a `ManaCost` after it
  ("paying its mana cost"), never `Controller`. Both feature configurations
  build.
- Iteration: 54

## D-037 · a bare present-tense event is its own condition, `ConditionEventHappens`
- Why: `Condition::EventOccured` was the only event-shaped condition in the tree
  and its rule, `rules/conditional/event_occured.rs`, is
  `<event> <backward duration>` — the duration is **not** optional. So a
  present-tense event had no derivation as a condition at all, in either the
  leading or the trailing order: `Sacrifice this creature unless an opponent
  sacrifices a land.` built the whole event, then died on the final `Dot` with
  `trying to create "Condition", requiring "ThisTurn"` in the expectation set,
  while the same sentence with `this turn` appended parsed. One word was the
  whole gap, and it blocks the `` `Unless` `` group (403 cards) plus every
  trailing conditional D-035 opened.
  Three decisions inside the fix:
  - **A new `Condition` variant, not an `Option` on the existing one.** Making
    `ConditionEventOccured.timeframe` an `Option` is a subtractive change to an
    existing node's children and would need a proposal — but it is also the
    wrong model. "If a creature died this turn" asks whether something
    *already happened*; "unless an opponent sacrifices a land" asks whether a
    player *does it now*, as the effect resolves, and a resolver has to treat
    those two readings differently. Two readings, two nodes. Additive on all
    three counts: a new node type `ConditionEventHappens`, a new `NodeKind`
    variant of the same name, and a new `Condition::EventHappens` variant.
  - **No new `ParserNode` variant.** `ParserNode::Condition { condition }`
    already wraps the whole `Condition` enum, so the rule reduces to the same
    node id the sibling rule does, and every rule that already consumes a
    `Condition` — the leading and trailing `ConditionalImperative` orders, the
    intervening-if of a triggered ability — picks it up at once, for free.
  - **The two event rules cannot derive the same span**, so the one-element
    rule introduces no ambiguity: this one stops at the event, the
    `EventOccured` one always eats one more token. Verified both ways, with and
    without `this turn`, and the duration form still builds `EventOccured`.
- Evidence: `Sacrifice this creature unless an opponent sacrifices a land.`
  parses end to end and did not before, as `unless / condition / event happens /
  sacrifice / an opponent / a land`. `Sacrifice this creature unless you discard
  a card.` likewise. No regression: `If an opponent sacrifices a land this turn,
  draw a card.` still parses and still builds `event occured` with its
  `time frame`, `If you control a creature, draw a card.` still builds
  `player controls permanent` rather than an event, and
  `Whenever a creature dies, draw a card.` /
  `Whenever a creature dies, if you control a creature, draw a card.` /
  `Draw a card if you control a creature.` all still parse. Both feature
  configurations build.
- Iteration: 55

## D-038 · `PayMana` gains an optional, passive payer, so paying can be an event
- Why: `unless you pay {1}` is 229 printings and `unless its controller pays {2}`
  149, and after D-037 made the event a condition they consumed the whole
  subject and died on the `Pay` token: the expectation set listed every
  `Deed*Passive` node there is, and there was no pay one.
  `deed::pay_mana::PayMana` existed as a tree node, as a `Deed<F>` variant for
  **both** forms, and as a `ParserNode` variant — but `rules/deed/` had no
  `pay_mana.rs`, so it was built only in *cost* position, by
  `cost/mana_cost.rs`, `cost/atomic_cost.rs` and `keyword_ability/ward.rs`.
  That is why it had no player child at all: in "{2}, {T}:" or "ward {1}" the
  payer is whoever pays the cost and is never written down.
  Three decisions inside the fix:
  - **A new child on the existing node, not a second pay node.** `player` is
    additive and the three cost-position call sites now pass `None`, which keeps
    them honest: they have no payer *in the text*, and a `None` reads as that
    rather than as a fabricated implicit "you".
  - **The payer is `Option<PassivePlayerReference>`, not an active one.** The
    handover suggested the active family, but the reachable wording proves
    otherwise: a pay deed is only ever needed inside an `Event`, which holds a
    `Deed<PassiveForm>`, so the subject the grammar offers at that position is a
    `PlayerPassive`. This follows the precedent of
    `deed::etb::EntersTheBattlefield::permanent`, a form-fixed child on a
    non-generic deed inside the generic `Deed<F>`, whose doc comment makes the
    same "this can only ever be a passive reference" argument. A payer is always
    written as a bare noun phrase — "you", "an opponent", "that player" — never
    a targeted or counted one.
  - **A distinct `ParserNode::DeedPayManaPassive`, not a reuse of
    `ParserNode::PayMana`.** The two hold the same tree type, but `PayMana` is
    what `cost/atomic_cost.rs` consumes to make an `AtomicCost`; reducing
    "you pay {2}" to it would silently make a payment event a payable cost.
  - Consequence worth recording: `unless its controller pays {2}` is still
    blocked, and not by anything here. "its controller" reduces only to
    `PlayerActive`, so it cannot be the subject of a passive-form deed — exactly
    the same wall that stops `unless its controller sacrifices a land`. That is
    P-003, the parameterised-quantifier proposal, not a pay gap.
- Evidence: `Counter target spell unless you pay {2}.` and
  `Counter target spell unless an opponent pays {2}.` both parse end to end and
  did not before, as `unless / event happens / pay mana / player / amount`. No
  regression in cost position: `Ward {2}` and `{2}, {T}: Draw a card.` both
  still parse and now show `player: none` under their `pay mana`. Both feature
  configurations build.
- Iteration: 55

## D-039 · the causative "have <X> <verb>" collapses onto the deed it names
- Why: `` `Have` `` is the largest error group (500 cards), and ~220 printings of
  it are the causative — "you may have target player draw a card", "you may
  have it deal 2 damage to target player", "you may have this creature deal 3
  damage to any target". Nothing in the tree records a causative, and iterations
  50 and 51 had read that as two missing pieces: an inner clause, then a "have"
  wrapper over it. The wrapper turned out to already exist, and the causative
  turned out to need no node of its own.
  - **No new node.** "have <X> <verb>" and "<X> <verb>s" are the same deed: the
    active form of every deed already carries its own subject
    (`DrawActive { player, amount }`, `DealDamages { source, damages }`), so
    the player or permanent being made to act has a slot waiting for it and
    nothing is lost by dropping the word "have". MTG writes the causative only
    where the finite clause would be awkward — under "may", or with a permanent
    as the actor — and rule 701 defines no "have" action. This also follows the
    precedent already in the file: the five `may_ability.rs` rules are written
    as `<player> may have <imperative list>`, i.e. the author had already
    decided "may have" is "may" over the same imperative list.
  - **The agreement is the whole grammar gap.** `Tense` is part of a token's
    `Idris` id, so a rule written against `ThirdPersonSingularPresent` does not
    accept the bare infinitive. `deed/draw.rs` already demonstrated the
    intended shape — it carries *both* `<passive player> draws <n>` and
    `<passive player> draw <n>` as two rules over one node — so the fix is that
    same pair for the *active* subject, which is the one a causative takes.
  - **Generate over the tense where the module already generates.**
    `deed/deal_damages.rs` is a `flat_map` over `DamageKind::all()`, so its
    three wordings became a `flat_map` over `[ThirdPersonSingularPresent,
    BaseForm]` as well rather than six near-identical rules. The reductions
    then bind the tense with `tense: _`, exactly as they already bind
    `damage_kind` freely: `expanded` is what gates which tense reaches them.
  - **`gain life` and `lose life` needed nothing.** Their verb lexes as
    `AmbiguousToken::Lose` / `::Gain`, which carries no tense at all, so
    "have target player lose 2 life" was already accepted the moment the "may
    have" rules came alive. Check the token dump for an untensed verb before
    writing a base-form sibling.
  - Consequence worth recording: the base-form active rules over-generate.
    "Target player draw a card." is now a sentence the parser accepts, and no
    card is written that way. That is the same trade `deed/draw.rs` already
    made for the passive subject, and the two rules can never derive the same
    span, so it costs nothing but tolerance.
- Evidence: `You may have target player draw a card.`,
  `You may have target player discard a card.`,
  `You may have target player mill two cards.`,
  `You may have target player lose 2 life.`,
  `You may have this creature deal 3 damage to any target.` and
  `You may have it deal 2 damage to target player.` all parse end to end and
  none did before, each as a `may ability` whose action is the plain deed with
  the caused player or permanent in its subject slot. The "If you do"
  continuation works too: `When this creature enters, you may have target
  player mill two cards. If you do, draw a card.` No regression on the finite
  forms: `Target player draws a card.`, `Target player discards a card.`,
  `Target player mills two cards.`, `This creature deals 3 damage to any
  target.`, `Whenever this creature deals combat damage to a player, draw a
  card.` and `{T}: Add {G}.` all still parse. Both feature configurations build.
- Iteration: 56

## D-040 · a count read off the game state is a `Number`
- Why: "equal to" is the amount slot of 1949 printings, and every one of them was
  blocked because the tree had no number derived from the game state: the five
  `Number` variants (`AnyNumber`, `Flat`, `OrMore`, `UpTo`, `X`) are all literal
  or player-chosen. `GameStateNumber` existed as a node and had two consumers
  ("where X is …", "for each …"), but nothing bridged it into `Number`, and
  nothing produced it from words either.
  - **Additive, in two pieces.** `Number::GameState(GameStateCountNumber)` is a
    new variant on an existing node enum, and `GameStateCountNumber` is a new
    node type (plus its `NodeKind::NumberGameStateCountNumber`). The wrapper
    struct is needed, not cosmetic: `Number` → `GameStateNumber` →
    `PassiveQuantifier`/`CountQuantifier` → `Number` is a type cycle, so the
    recursion has to pass through a `Box`, and the `Idris` derive requires every
    enum variant's field to implement `Idris`, which `Box<T>` does not. A struct
    with a boxed child is the shape the tree already uses for exactly this
    (`OrMoreNumber.minimum`, `UpToNumber.maximum`, `XNumber.x_definition`).
  - **The words belong in the rule.** `rules/number/game_state_numbers.rs` was
    commented out of its parent because its one rule was a bare
    `<permanent passive>` → `GameStateNumber`, which would have made every
    permanent reference in the corpus also a count. It is now
    `"the number" "of" <permanent active>`, and enabled.
  - **The counted reference is the *active* one.** "the number of creatures you
    control" is the bare plural, which this grammar already reads as the
    implicit-"all" *active* quantifier (verified: "Creatures you control get
    +1/+1" builds `active quantifier → all`), so the phrase builds
    `NumberOfActivePermanents`, exactly as `player_action/for_each.rs` does for
    "for each <permanent active>". `NumberOfPermanents` stays unproduced; it
    will be what a genuinely passive count ("a creature", "no creature") needs,
    if one is ever written.
  - **"the number" is one token, and that had already killed a rule.**
    `lex` prefers the longest word run, and `"the number" => Number::ThatNumber`
    is matched before the bare article, so "the number of" always arrives as
    `ThatNumber` + `Of` — never as `The` + `NumberOf`. The pre-existing
    `x_definition.rs` rule spells the second form and therefore can never fire,
    which is why `Where` is still a 277-card error group. A sibling rule
    `"where" X "is" <game state number>` is now beside it; the dead one is left
    in place rather than removed, since removing it is not needed to fix
    anything and `"the amount of"` may yet lex that way.
  - **"equal to <number>" is always trailing, so it is the deed's word order
    that changes, not the number's.** Every one of the 1949 printings writes the
    expression *after* the noun ("damage equal to", 504; "life equal to", 325;
    "cards equal to", 138; "counters equal to", 69) and never before it, so
    wrapping "equal to <number>" into a `Number` would buy nothing: the deed
    rules all want their amount before the noun. The fix is a mirrored rule per
    deed — `<player> lose/gain life "equal" "to" <number>` beside the existing
    `<player> lose/gain <number> life` — which is also where the "equal to"
    words get consumed. Done here for `lose_life` and `gain_life` (the 325
    "life equal to" printings); `deal_damages`, `draw` and `put_counters` are
    the same shape and are left for a later iteration.
- Evidence: `Target player loses life equal to the number of creatures you
  control.`, `You gain life equal to the number of Zombies you control.` and the
  real card `When this creature enters, target opponent loses life equal to the
  number of Elves you control.` all parse end to end and none did before, with
  the amount showing as `game state number → number of permanents`. No
  regression: `Target player loses 2 life.`, `Draw a card for each creature you
  control.`, `Creatures you control get +1/+1.` and `You may have target player
  lose 2 life.` all still parse. No rule consumed `Number::ThatNumber` before
  this commit, so no card that parsed previously had those words read by a rule.
  Both feature configurations build.
- Iteration: 57

## D-041 · an object's characteristic is a game state number
- Why: with D-040 the "the number of …" half of "equal to" was covered (662
  printings), but the other half reads the amount off a *single object* rather
  than counting the board: `equal to its power` (392 printings),
  `equal to its mana value` (116), `equal to that creature's power` (61),
  `equal to its toughness` (57) — about 630 printings more, and the `Have`
  error group's own example
  ("You may have it deal damage equal to its power to target creature.") dies
  on exactly this. Nothing in the tree could hold it: `GameStateNumber` had
  only the two counting variants, both of which take a permanent *reference*
  and mean "how many match".
  - **Additive, in two pieces, mirroring D-040.**
    `GameStateNumber::ObjectCharacteristic(ObjectCharacteristicValue)` is a new
    variant on an existing node enum; `ObjectCharacteristicValue` (the object
    plus which characteristic) and `ObjectCharacteristicKind` (the
    characteristic itself, a terminal-leaf enum node in the shape of
    `state::CreatureState`) are two new node types, with
    `NodeKind::ObjectCharacteristicValue`,
    `NodeKind::ObjectCharacteristicKind(..)` and
    `NodeKind::ObjectCharacteristicKindIdMarker`. Nothing existing changed, so
    the `Number` bridge D-040 built carries it with no further work: it is
    already a `Number` everywhere a `Number` is accepted, including the
    "where X is …" and "for each …" positions.
  - **It hangs off `GameStateNumber`, not off `Number` directly.** "its power"
    is read off the board at resolution exactly as "the number of creatures you
    control" is; the two differ only in whether they count matches or read one
    object. Making it a third `GameStateNumber` variant keeps "a number the
    game state decides" as one node, and costs no second bridge.
  - **Only the characteristics that are amounts.** `ObjectCharacteristicKind`
    has four variants — `Loyalty`, `ManaValue`, `Power`, `Toughness` — and the
    rules are generated over a matching four-element list of
    `intermediate::CardProperty`, not over `CardProperty` as a whole. "equal to
    its name" is not an amount, and a rule that accepted every card property
    here would read one as a number. (`CardProperty::ManaValue` is also the
    lexer's token for "mana cost", which is correct for this slot: "equal to its
    mana cost" is the old wording of the same number.)
  - **The characteristic is matched again in the `reduction`, not captured.**
    A `reduction` is a plain `fn` pointer and cannot close over the
    characteristic its rule was generated for, so `counted_characteristic`
    maps the token that actually arrived. `expanded` has already gated which
    one that can be, exactly as `deal_damages.rs` binds its `damage_kind`
    freely.
  - **Two word orders, both anaphoric-aware.** `"its" <characteristic>` builds
    `object::Permanent::PreviouslyMentionned` spanning the possessive itself,
    copying the "its controller" rule in `player.rs`;
    `<permanent active> "'s" <characteristic>` ("that creature's power") names
    the object outright. "'s" lexes as `AmbiguousToken::ApostropheS`.
  - **No top-level ambiguity risk.** The new rules only ever produce a
    `GameStateNumber`; `parse_ability_tree` only rejects when two *top-level*
    rules complete, and internal multiple derivations collapse into one Earley
    item. Verified against cards that already parsed.
- Evidence: `~ deals damage equal to its power to target creature.`,
  `~ deals damage equal to that creature's power to each opponent.`,
  `Target player loses life equal to its mana value.` and
  `You gain life equal to its toughness.` all parse and none did before. Two
  cards straight out of the error lists now parse end to end:
  `When this creature enters, it deals damage equal to its power to target
  creature.` (the multikicker example's third line) and
  `You may have it deal damage equal to its power to target creature.` (the
  `Have` group's own example). No regression on
  `Destroy target creature with power 4 or greater.`,
  `Target player loses 2 life.`, `Draw a card for each creature you control.` or
  `{T}: Add {G}.`. Both feature configurations build.
- Iteration: 58, re-landed unchanged in 59 (iteration 58 was rejected because the
  gate's reviewer ran out of turns, not for anything in the diff; the two new
  node files, the `GameStateNumber` variant and the two `NodeKind` entries are
  the same, and the rules live in `rules/number/game_state_numbers.rs` beside the
  "the number of …" rules D-040 put there, since both produce `GameStateNumber`).

## D-042 · "for each <reference>" is a multiplied `Number`
- Why: `For` is the top error group (470 cards) and it is one construction with
  two hosts. The host the grammar already covers is a whole action:
  `player_action/for_each.rs` reads "<player action> for each <permanent>" as
  that action performed once per counted permanent, which is why
  `You gain 2 life for each creature you control.`,
  `Draw a card for each creature you control.` and
  `Target creature gets +1/+0 until end of turn for each Mountain you control.`
  all parse today. The host it does not cover is an *amount*, and the biggest
  such amount by far is the static power / toughness modifier:
  `gets +X/+X for each …` (262 printings) plus `get +X/+X for each …` (34), as
  in the error group's own examples
  `Equipped creature gets +1/+1 for each Swamp you control.` and
  `Uril gets +2/+2 for each Aura attached to it.` There the modifier has already
  reduced and nothing above it can consume the adjunct, so the parser dies on
  `For` with "trying to create ObjectModsEffect / Number / ContinuousEffect".
  - **Additive: `Number::ForEach(ForEachNumber)`**, a new variant on an existing
    node enum plus one new node type (`ForEachNumber { amount, per }`) and
    `NodeKind::NumberForEachNumber`. Nothing existing changed, and because
    D-040 already made every `Number` position accept a game-state count, the
    multiplier is usable by every other host of an amount — life, damage, mana,
    counters — with no further bridge, exactly as D-041 inherited D-040's.
  - **It hangs off `Number`, not off a per-host node.** A wrapper at the
    `PowerToughnessModifiers` level would fit this iteration's plurality
    exactly and buy nothing for the other ~170 `For` cards; D-040 and D-041 both
    chose "one node every consumer of `Number` already accepts" over a per-host
    node and both paid off immediately.
  - **Both halves of a power / toughness modifier are wrapped separately, and
    the counted reference is duplicated into each.** "+2/+2 for each Aura" means
    power +2 per Aura *and* toughness +2 per Aura, so the duplication states the
    sentence rather than approximating it. `amount` and `per` are both boxed:
    `Number -> ForEachNumber -> Number` recurses, and so does
    `GameStateNumber -> … -> Number`, so the layout needs an indirection on each
    (an unboxed `per` is an E0391 layout cycle, not a style choice).
  - **The rule is at the `PowerToughnessModifiers` level, never at `Number`.**
    A general "<number> for each <permanent>" rule looks tempting but is wrong
    here: in "+1/+1 for each Swamp" the token before "for" is the *toughness*
    number, so such a rule would attach the multiplier to toughness alone and
    silently read a different card. The host rule wraps both halves at once,
    and lives in `rules/power_toughness_modifiers.rs`, the module named after
    the node it produces.
  - **A modifier that *sets* power and toughness is excluded.**
    `PowerToughnessModifiers::Set` names a final value ("becomes 0/0"), not an
    amount to multiply, so `multiplied_modifiers` returns the no-match error
    for it rather than reducing.
- Evidence: `Equipped creature gets +1/+1 for each Swamp you control.` and
  `Creatures you control get +1/+1 for each artifact you control.` parse end to
  end and neither did before. Two more cards from the error group now fail
  *later*, on unrelated gaps rather than on `For`:
  `Uril gets +2/+2 for each Aura attached to it.` (now dies on "Aura attached
  to it") and `This creature gets +1/+1 for each oil counter on it.` (now dies
  on the counter, which no `GameStateNumber` variant can count yet). No
  regression on `Creatures you control get +1/+1.`,
  `Target creature gets +1/+1 until end of turn.`,
  `Enchanted creature gets -2/-0.`, `Draw a card for each creature you control.`
  or `You gain 2 life for each creature you control.` Both feature
  configurations build.
- Iteration: 60

## D-043 · counters on an object are a countable game state number
- Why: D-040 made "the number of <permanents>" a number and D-041 made "its
  power" one, but the third thing the corpus counts was still unreadable: the
  counters sitting on one object. 262 printings say "the number of <kind>
  counters on <object>" ("the number of +1/+1 counters on it" alone is 44) and
  201 say "for each <kind> counter on <object>", so ~460 printings over the two
  wordings — among them the `For` group's own example
  `This creature gets +1/+1 for each oil counter on it.`, which D-042 moved off
  `For` and straight onto the counter.
  - **Additive: `GameStateNumber::NumberOfCounters(NumberOfCounters)`**, a new
    variant on an existing node enum plus one new node type (the counter kind
    and the object it sits on) and `NodeKind::NumberOfCounters`. It is a third
    `GameStateNumber` for the reason D-041 gave for the second: counting the
    counters on an object is read off the board at resolution exactly as
    counting matching permanents is, and being a `GameStateNumber` makes it a
    `Number` everywhere through the bridge D-040 already built.
  - **Both wordings build the same node, in the module that produces
    `GameStateNumber`.** "the number of" fuses into one `Number::ThatNumber`
    token followed by "of"; "each" is `CountSpecifier::All`. They are the same
    count with two lead-ins, so they are two rules over one node, beside the
    "the number of <permanent>" rule D-040 put there.
  - **"each <counter> on <object>" reduces on its own, without the "for".**
    Giving the count its own node and letting the hosts read a bare
    `"for" <game state number>` means every host of an amount gets the counter
    wording at once, instead of each host respelling "for each <counter> on
    <object>". Two hosts take it today — `PlayerAction` (in
    `player_action/for_each.rs`, beside the permanent form) and
    `PowerToughnessModifiers` (the D-042 rule, beside its permanent form) — and
    each needs its own rule because the permanent form still has to consume the
    "each" itself, the quantifier belonging there to the reference.
  - **One rule pair per counter kind**, generated over
    [`terminal::Counter::all`], because the lexer's counter token carries its
    kind in its id; `deed/put_counters.rs` generates the same way.
  - **No new ambiguity.** Nothing reduces a counter count to a
    `PermanentActive` or the reverse, so the two "for each" host rules never
    cover the same span, and where a modifier and the action around it could
    both swallow the adjunct ("Target creature gets +1/+1 for each Mountain you
    control.") the card still parses.
- Evidence: `This creature gets +1/+1 for each oil counter on it.`,
  `This creature gets +1/+1 for each +1/+1 counter on this creature.`,
  `Target creature gets +1/+1 for each +1/+1 counter on it.` and
  `Target player loses life equal to the number of +1/+1 counters on it.` all
  parse end to end and none did before. No regression on
  `Put a +1/+1 counter on target creature.`,
  `Put a +1/+1 counter on each creature you control.`,
  `At the beginning of your upkeep, put a +1/+1 counter on this creature.`,
  `This creature enters with two oil counters on it.`,
  `Target creature gets +1/+0 until end of turn for each Mountain you control.`,
  `Draw a card for each creature you control.`, `{T}: Add {G}.` or
  `~ deals damage equal to its power to target creature.` Both feature
  configurations build.
- Iteration: 60

## D-044 · cards are counted off the game state like permanents, but as cards
- Why: D-040 made "the number of <permanent>" a number, D-041 an object's
  characteristic, D-043 the counters on an object — but the corpus also counts
  *cards*, and a card outside the battlefield is not a permanent. ~257
  printings: 205 "the number of … cards in your graveyard/hand/library" and 52
  "for each … card in `<zone>`" (35 of those "for each creature card in your
  graveyard"), among them the `For` group's own
  `This creature gets +1/+1 for each card in your graveyard.`, which died at the
  final `Dot` with "each card in your graveyard" reduced to a `CardActive` that
  nothing could consume.
  - **Additive: `GameStateNumber::NumberOfActiveCards(NumberOfActiveCards)`**, a
    new variant on an existing node enum, one new node type holding the counted
    card reference, and `NodeKind::NumberOfActiveCards`. It cannot borrow
    [`NumberOfActivePermanents`]: "creature card in your graveyard" reduces to a
    `SpecifiedCard` and has *no* permanent derivation at all (verified: nothing
    in the parser turns a `CardActive` into a `PermanentActive`), so squeezing it
    into the permanent node would claim a graveyard card is on the battlefield.
    The card child is boxed for the reason `NumberOfCounters` boxes its object: a
    card reference can hold a number, which closes a layout cycle back onto
    `Number`.
  - **The "the number of" lead-in reads a `SpecifiedCard`, not a `CardActive`.**
    The counting phrase takes a bare plural ("the number of cards in your
    graveyard"), which carries no quantifier, and there is no implicit-"all"
    active quantifier for cards the way `object/permanent.rs` has one for
    permanents. Rather than add a global `<specified card>` → `CardActive` rule —
    which would make every bare card description a complete reference everywhere
    in the grammar — the rule builds the implicit "all" itself, in the one place
    the bare plural occurs.
  - **The "for each" half is a host rule, not a `<card active>` → `Number`
    bridge.** A bare reference is not a number, exactly as the "the number of
    <permanent>" rule's own comment warns, so the two hosts of an amount each get
    a `"for" <card active>` rule beside the `"for each" <permanent active>` one
    they already carry: `player_action/for_each.rs` and
    `power_toughness_modifiers.rs`. There the "each" belongs to the reference and
    the reference has already consumed it, so the count cannot reduce on its own
    the way D-043's counter count does.
  - **The overlap with the permanent count is accepted, not avoided.** A
    permanent description also reduces to a specified card (through the
    "<specified permanent>" card kind), so "the number of creatures you control"
    and "for each creature you control" match both the permanent rule and the new
    card rule over the same span. The grammar has been ambiguous that way all
    along wherever a card slot accepts a permanent — "target creature" has two
    card derivations today — and `EarleyItem`'s `Eq`/`Hash` ignore backpointers,
    so the parser keeps one derivation per rule and the card never fails; the
    ambiguity only decides which of the two counts the tree records. In practice
    the permanent derivation still wins for "the number of creatures you
    control", which was checked.
- Evidence: `Target player loses life equal to the number of cards in your
  graveyard.`, `… the number of creature cards in your graveyard.`,
  `This creature gets +1/+1 for each card in your graveyard.`,
  `This creature gets +1/+1 for each creature card in your graveyard.` and
  `Draw a card for each creature card in your graveyard.` all parse end to end
  and none did before. No regression on
  `Target player loses life equal to the number of creatures you control.`
  (still a `number of permanents`),
  `Creatures you control get +1/+1 for each artifact you control.`,
  `Equipped creature gets +1/+1 for each Swamp you control.`,
  `This creature gets +1/+1 for each oil counter on it.`,
  `Draw a card for each creature you control.`,
  `You gain 2 life for each creature you control.`,
  `Target creature gets +1/+1 until end of turn.`,
  `Creatures you control get +1/+1.`, `Put a +1/+1 counter on target creature.`,
  `Enchanted creature gets -2/-0.` or `{T}: Add {G}.`. Both feature
  configurations build.
- Iteration: 62

## D-045 · `mtg_data` is generated from Scryfall, not a frozen vocabulary
- Why: P-002 asked whether a keyword with no `mtg_data` variant is unreachable
  for good. It is not, and it is not hand-edited either. `mtg_data/src/` is
  generated from the plain-text vocabularies in `mtg_data/data/`, which come
  from Scryfall's `/catalog/*` endpoints via `data_fetcher.py`, with corrections
  in `data/overrides.json`. New vocabulary arrives by refreshing that with every
  new set, which is user-side work — which is also why the crate is read-only to
  agents: a hand-added variant would be reverted on the next refresh.
- Evidence: both keywords P-002 named are present now,
  `mtg_data::KeywordAction::Recruit` and `mtg_data::KeywordAbility::Storied`,
  and the lexer needed no change at all — `Keyword*::from_str` picked them up,
  exactly as the proposal predicted. Neither appears in the missing-token list
  any more.
  The corollary matters too: not every unknown word is a keyword. `enduring`
  (6 cards) is the "enduring story" that the `Storied` keyword *grants*, which
  is a game concept wanting a token arm in `boseiju_lexer` — agent-side work,
  not a data refresh.
- Iteration: harness review following iteration 64 (answers P-002)

## D-046 · a controller is a player in either quantifier family
- Why: `ControlSpecifier { controller: ActivePlayerReference, controlled }`
  hardcoded the active quantifier family, so at the controller slot the parser
  predicted only `QuantifierActive` and `Destroy target creature an opponent
  controls.` died on `Opponent` — the grammar wanting "target" where the card
  wrote "an". Both families are genuinely in the corpus: "an opponent controls"
  960 printings and "a player controls" 14 (passive), against "target player
  controls" 71 and "target opponent controls" 46 (active), so neither flipping
  the field to passive nor leaving it active is right.
  P-003 proposed parameterising `ControlSpecifier<Q>`. Rejected: that threads
  `Q` through all seven per-type specifier enums, `Specifiers<T>` and every
  `SpecifiedX` above them, for a distinction that exists at exactly one node.
  Instead `ControllerReference { Active(ActivePlayerReference),
  Passive(PassivePlayerReference) }` holds the choice where the choice is, and
  `ControlSpecifier.controller` changes type while nothing above it changes.
  The two variants are not one meaning spelled twice. Targeting the controller
  is a rules difference — it can be responded to, and hexproof applies — so the
  tree should keep them apart.
  Built it with `#[derive(boseiju_derive::Node)]`, and the two lead-in rules
  (`<player active>` and `<player passive>` → `ControllerReference`) live in
  `rules/object_specifiers/controller_reference.rs`, named after the node they
  produce. Nothing else consumes a `ControllerReference`, so lifting a player
  reference there gives player references no new meaning anywhere else.
- Evidence: `Destroy target creature an opponent controls.`,
  `Return target creature an opponent controls to its owner's hand.` and
  `Destroy target creature a player controls.` all parse end to end and none
  did before. No regression on `Destroy target creature you control.`,
  `Destroy target artifact you control.`, `Creatures you control get +1/+1.` or
  `{T}: Add {G}.`. Both feature configurations build.
  Over the corpus: **6365 -> 6463 cards (+98), 22535 -> 22680 abilities (+145),
  frontier 1301039 -> 1311154**. The gain is smaller than the 960 printings the
  wording appears on, which is the normal shape of this work — most of those
  cards have another blocker behind this one, and the frontier moved by 10115
  characters to show it.
  `NodeKind::ControllerReference` is appended last so no existing node kind id
  moves.
- Iteration: harness review following iteration 64 (answers P-003)

## D-047 · a loyalty symbol is an atomic cost, and U+2212 is a minus sign
- Why: planeswalker loyalty abilities had no parse at all, and they are the
  bulk of two of the top error groups. `--group Colons` over 400 abilities comes
  back 489 loyalty symbols ("−2:" 103, "−3:" 86, "−7:" 64, "0:" 42, …) against
  26 "discard a card:" and a long tail of ones and twos; the `PlusSymbol` group
  (375 abilities) is the same construction with the other sign.
  Two things were missing. The first is in the lexer: Oracle text writes the
  minus of a loyalty cost with U+2212 MINUS SIGN, which was in neither
  `MATCHABLE_NON_WORDS` nor the `MinusSymbol` arm, so it was not tokenised and
  not an error either — `lex` simply skipped it, and "−2:" and "2:" arrived at
  the parser as the same token stream. It is a typographic variant of the ASCII
  hyphen that `MinusSymbol` already reads, so it is the same token.
  The second is in the tree. CR 606.1 makes a loyalty ability an activated
  ability whose cost includes a loyalty symbol, so the symbol belongs in
  `AtomicCost` beside `Mana`, `Life`, `Sacrifice`, `Tap` and `Untap` — then the
  existing `<cost> ":" <spell ability>` rule and the existing cost grouping
  handle the rest and nothing new is needed above it.
- What: `LoyaltyCost { Add(AddLoyalty), Remove(RemoveLoyalty) }` in
  `boseiju_tree/src/ability_tree/cost/loyalty_cost.rs`, both children a struct
  holding the `Number` amount, plus `AtomicCost::Loyalty`. The direction is two
  node types rather than one node with a sign, so each carries its own span and
  `display` labels itself; the alternative, an enum of two `Number` children,
  cannot hold the span of the sign character at all.
  Three `NodeKind` variants appended last so no existing id moves.
  `AddLoyalty` and `RemoveLoyalty` are the **first structs built through
  `#[derive(Node)]`** — AGENT.md flags that path as supported but unexercised.
  Two things to know for the next one: the struct arm appends the colon to the
  container label itself (`label = "loyalty counters to put"`, no colon, unlike
  the enum arm which writes the label verbatim), and a field `label` is the
  branch name with no colon either. Both print correctly, checked against the
  hand-written nodes around them.
  "0:" is `Add` with an amount of zero, which is what CR 606.2 says it is: the
  putting form with nothing to put, which is why the text writes no sign. It
  costs a rule reading a bare `<number>` as a loyalty symbol, so every number
  in the grammar is now also a potential cost. That is only reachable where a
  colon follows, no reduction can fail, and the corpus confirms it: no card
  lost, 42 abilities gained.
- Evidence: `+2: Draw a card.`, `−3: Draw two cards.`, `0: Draw a card.`,
  `+1: Add {R}{R}.`, `−X: Draw a card.` and a three-line planeswalker all parse
  end to end and none did before. No regression on `{T}: Add {G}.`,
  `{2}, {T}: Draw a card.`, `Pay 1 life: Draw a card.`,
  `Enchanted creature gets -2/-0.` or `Creatures you control get +1/+1.` — the
  ASCII-hyphen modifiers still read the same token.
  Over the corpus: **6463 -> 6471 cards (+8), 22680 -> 22892 abilities (+212),
  frontier 1311154 -> 1324357 (+13203)**. The eight cards are the shape of this
  work: a planeswalker has three or four loyalty abilities and usually a static
  one too, so unblocking the loyalty line leaves most of them failing on the
  next thing. Both feature configurations build.
- Iteration: 65

## D-048 · a saga chapter line is an ability of its own
- Why: `SagaChapterNumber` (467 abilities) was the biggest single *construction*
  left in the node list once the loyalty groups cleared, and every ability in it
  fails at character 0 on the same shape: chapter numbers, a long dash, an
  effect. The chapter number lexed already; nothing consumed it.
  CR 714.2b makes a chapter ability a triggered ability that fires when lore
  counters reach that chapter, so it is not a `WrittenAbility` variant: it is
  one of the ways a line of a card *is written*, exactly like the ability word
  form ("landfall — ..."), which `Ability` already models as its own variant
  over a `WrittenAbility` child. `Ability::SagaChapter` sits beside it and the
  rule mirrors `rules/ability.rs`'s ability-word rule token for token.
  The effect is a `WrittenAbility` rather than a `SpellAbility` because the
  corpus writes static chapters too: "iv — historic spells you cast this turn
  cost {2} less to cast."
- What: `SagaChapterAbility { chapters: SagaChapters, ability: WrittenAbility }`
  in `boseiju_tree/src/ability_tree/ability/saga_chapter.rs`, with
  `SagaChapters` a list of the lexer's `SagaChapterNumber` tokens (which is
  already a `Node` carrying its chapter as `AbTreeNodeData::Numeric`). Two
  `NodeKind` variants appended last.
  `SagaChapters` is **hand-written, deliberately**: a repeated child is the one
  node shape `#[derive(Node)]` cannot express, because a `HeapArrayVec` is not
  itself a `Node` and the derive makes one child per field. It is
  `ImperativeList` again, for the same reason, so that is what it copies --
  including the `try_push` guard in the joining rule, so a list longer than
  `MAX_CHILDREN_PER_NODE` is a rule that does not apply rather than a panic.
  `SagaChapterAbility` on top of it is derived.
  Several chapters on one line are joined with bare commas ("i, ii, iii — mill
  three cards."), which is a left recursive rule on `SagaChapters`, not a
  separate shape per arity.
- Evidence: `I — Destroy target creature.` / `II — Mill three cards.` /
  `III — Draw a card.` parses as a whole card, and `I, II — Draw a card.` and
  `I, II, III, IV — Draw a card.` parse with the chapters flat under one
  ability. None did before.
  Over the corpus: **22892 -> 22994 abilities (+102), frontier 1324357 ->
  1331797 (+7440)**, no card gained and none lost. That is the expected shape:
  a saga carries three or four chapters and a card needs all of them, so the
  chapters whose effect does not parse yet (`scry`, `investigate`, `recruit`,
  `surveil` and the other keyword actions with no deed rule) hold their cards
  back. Both feature configurations build.
- Iteration: 65

## D-049 · a predefined token is a token kind of its own
- Why: `Token` (501 abilities) was one construction almost end to end:
  "create a treasure token.", "create a food token.", "create a clue token.",
  "create a gold token.", "create a lander token.", "create a mutagen token.",
  "create two treasure tokens." Every one of them lexed fine and then died on
  the word `token` itself, after the subtype had already lexed as an
  `ArtifactSubtype` -- a rules gap, not a vocabulary one.
  CR 111.10 says what these are: a *predefined* token has its name, its types
  and its abilities defined by the rules, not by the effect that creates it. So
  the text spells out no power and toughness, no colour and no ability, and
  there is nothing to rebuild a `TokenLayout` from -- the subtype **is** the
  whole description. Minting a layout with `abilities: AbilityTree::empty()`
  would have been a quiet lie about a token that has a real ability, and
  spelling those abilities out in the parser would have put the rules text of
  ten tokens in the grammar. Naming the kind is both smaller and truer.
- What: `CreatedTokenKind::PredefinedToken(PredefinedToken)` in
  `boseiju_tree/src/ability_tree/deed/create_token.rs`, where `PredefinedToken`
  is a derived struct over the lexer's `ArtifactSubtype` (already a `Node`),
  plus one `NodeKind` variant appended last. The rule is
  `rules/token/created_token_kind.rs`, generated over every
  `mtg_data::ArtifactType`: "<artifact subtype> <token supertype>" is a
  predefined token.
  The three deed rules in `rules/deed/create_token.rs` now consume the new
  `ParserNode::CreatedTokenKind` where they consumed `ParserNode::
  TokenDefinition`, and a one-element rule wraps the spelled-out form
  (`<p/t> <colors> <creature token type line>`) into `CreatedTokenKind::
  NewToken`. That is a parser-internal node, not a tree node, so it is not a
  subtractive tree change; the gain is that both kinds of token reach the same
  deed through the same slot instead of needing the deed rules duplicated.
  The subtype list is `ArtifactType::all()` rather than a hand-written list of
  the predefined tokens. A hand-written list would be `mtg_data` copied into the
  grammar and would go stale with every set that prints a new one (lander and
  mutagen are both recent); the rule only fires where the text literally reads
  "<subtype> token", and "equipment token" or "vehicle token" written in full
  carries a `CardType::Artifact` between the two words, so there is no clash
  with the spelled-out form.
  `rules/token/known_tokens.rs` is superseded by this and stays unregistered: it
  was a dead stub covering treasure alone, and it never compiled -- it calls an
  `ability::common::treasure_token_ability` that does not exist. A comment in
  `rules/token.rs` says so, since the file cannot be deleted from this harness.
- Evidence: `Create a Treasure token.`, `Create two Treasure tokens.`,
  `Create a Food token.`, `Create a Clue token.`, `Create a Lander token.` and
  `Create a Powerstone token.` all parse end to end and none did before; the
  spelled-out form `Create three 1/1 white Soldier creature tokens.` still
  parses, which is the regression that mattered.
  Over the corpus: **6471 -> 6590 cards (+119), 22994 -> 23220 abilities
  (+226), frontier 1331797 -> 1337577 (+5780)**. Both feature configurations
  build; rule registration ok.
- Iteration: 66

## D-050 · scry and surveil are deeds of their own, shaped like mill
- Why: `Scry` (281 cards) and `Surveil` (168) were two of the biggest groups
  left and both are the same one-line construction: "{t}: scry 1.", "scry 3.",
  "surveil 2.", "draw a card. surveil 1.", "target player scries 2." Every one
  of them lexed cleanly -- `scry` and `surveil` are already
  `KeywordAction`s and the numeral is already a `Number` -- and then had no
  rule at all, so the parse died on the keyword itself.
  CR 701.18 (scry) and 701.42 (surveil) are both "look at the top N cards of
  your library and sort them", differing only in where the cards go. Neither
  mentions a zone the text could vary, so each is a player and an amount, which
  is exactly `Mill`: both new nodes say so in their doc comment and copy it.
  They are two nodes rather than one because they are two actions with two
  outcomes; collapsing them would be the same mistake as collapsing draw into
  mill.
- What: `deed::scry::Scry<Q>` and `deed::surveil::Surveil<Q>` in
  `boseiju_tree`, two `Deed` variants, two `DeedNodeKind` variants and two
  `PlayerAction` variants (all appended last so no existing id moves). In the
  parser, `rules/deed/scry.rs` and `rules/deed/surveil.rs` carry the five rules
  `rules/deed/mill.rs` has -- the implicit-"you" imperative, the explicit
  active and passive player in the third person ("scries"), and the bare
  infinitive of the causative "have <player> scry N" -- plus one lifting rule
  each in `active_deeds.rs`, `passive_deeds.rs` and `player_action.rs`.
  Both deed nodes are hand-written rather than derived. They are generic over
  the quantifier and their `NodeKind` is the nested
  `NodeKind::DeedKind(DeedNodeKind::Scry)`, which `#[node(kind = ...)]` cannot
  express, and `boseiju_derive` is read-only so the derive could not be
  extended. `Mill` is the model they copy, deliberately.
- What cost the time, and the lesson for the next deed: **a new deed needs
  four registrations, not two.** The deed rules plus the lifting rule into
  `DeedActiveForm`/`DeedPassiveForm` are *not* enough -- with only those, "scry
  3." still failed at character 0 and `DeedScryActive` never appeared in the
  parser's expectation list, because the generic `Deed` form is reached from
  events and triggers, while an *imperative* reaches a deed through
  `PlayerAction`. The missing link was one rule in `rules/player_action.rs`,
  which is where `DeedMillActive -> PlayerAction::Mill` already lives. Grep for
  an existing deed's `ParserNode::Deed<X>Active` across all of `rules/` before
  assuming a new deed is wired up: mill is in four places.
- Evidence: `Scry 3.`, `{T}: Scry 1.`, `Surveil 2.`,
  `Target player scries 2.` and `Draw a card. Surveil 1.` all parse end to end
  and none did before; `Mill three cards.` and `Create a Treasure token.` still
  parse.
  Over the corpus, on top of D-049: **6590 -> 6829 cards (+239), 23220 ->
  23586 abilities (+366)**. Both feature configurations build; rule
  registration ok.
- Iteration: 66

## D-051 · a characteristic defining ability is an object modification, and one half of a power / toughness pair can be set alone
- Why: `Be` (646 abilities) was the biggest group, and its largest single
  wording by a wide margin is the characteristic defining ability [CR 604.3]:
  "~'s power is equal to the number of Rats you control", "~'s power and
  toughness are each equal to the number of lands you control". Corpus-wide
  that is 190 card texts for the pair form, 91 for power alone and 9 for
  toughness alone; the next biggest `Be` sub-wording ("is in your graveyard")
  is a quarter of that.
  It needs no new effect family. CR 604.3 makes it a static ability that fixes
  a characteristic of the object it is printed on, which is the same shape as
  "creatures you control get +1/+1": an `ObjectModsEffect` over a permanent
  reference carrying one `ObjectMod::CreaturePowerToughness`. The only thing
  the existing modifiers could not say is *one* half of the pair.
  `PowerToughnessModifiersSet` holds both amounts, and a creature whose power
  alone is defined keeps its printed toughness, so reusing `Set` for "power is
  equal to N" would have to invent a toughness the card never gives.
- What: two variants on `PowerToughnessModifiers`,
  `SetPower(PowerToughnessModifiersSetPower)` and
  `SetToughness(PowerToughnessModifiersSetToughness)`, each a derived struct
  holding one `Number`, plus two `NodeKind` variants appended last so no
  existing id moves. The pair wording needs nothing new: "power and toughness
  are each equal to N" is exactly `Set { power: N, toughness: N }`, both halves
  reading the *same* number node, which is what "each equal to" says.
  The rules are three in
  `rules/object_mods/characteristic_defining.rs`, written with `rule!`: the two
  single-characteristic forms and the pair. They consume the possessive from
  tokens (`<permanent active> "'s" <card property> …`) rather than reusing the
  already-reduced `GameStateNumber::ObjectCharacteristic` that the *reading*
  direction of the same prefix builds. Keying the rule on `GameStateNumber`
  would have matched "the number of creatures you control is equal to …" too,
  and the reduction would have had to return `Err` for it -- which fails the
  whole card rather than dropping the derivation. The two derivations overlap
  on the prefix on purpose: only the words after the characteristic tell
  "equal to ~'s power" and "~'s power is equal to" apart.
  These three variants must stay out of `ParserNode::PowerToughnessModifiers`:
  `multiplied_modifiers` in `rules/power_toughness_modifiers.rs` returns `Err`
  for a modifier that sets rather than shifts, and that `Err` would fail the
  card. The new rules build the modification directly and never reduce to a
  bare modifier node, which is what keeps that arm unreachable; the comment
  there now says so.
  `PowerToughnessModifiersSetPower` and `…SetToughness` are the **first nodes
  in the tree built with the struct path of `#[derive(Node)]`**, which AGENT.md
  flags as supported but untested. It works: `children`, `display` (`"power set
  mod:"` then a labelled `"power set to:"` branch) and `Spanned` all come out
  right, and `#[node(label = "...")]` per field is what shapes the branch. The
  derive does *not* emit `idris::Idris`, so the one-variant `Idris` impl its
  siblings carry is still hand-written.
- Evidence: `Swarm of Rats` ("power is equal to the number of Rats you
  control"), `Zendikar Incarnate`, `Dakmor Sorceress`, `Treefolk Seedlings`
  (toughness), `Multani, Maro-Sorcerer` and `Nemata, Grove Guardian` ("power
  and toughness are each equal to …") all parse end to end and none did before.
  `Creatures you control get +1/+1.` and `Create a Treasure token.` still
  parse.
  Where it does not finish the ability, the blocker *moved*: `Mortivore`,
  `Maro`, `Yavimaya Kavu` and `Coiling Woodworm` now fail inside the counted
  phrase (`Card`, `On`) instead of on the verb, because "the number of" only
  reads a `PermanentActive` today -- "cards in your hand", "creature cards in
  all graveyards" and "Forests on the battlefield" are not one.
- Iteration: 67

## D-052 · "the number of <specified card>" is its own game state number, holding a bare specified card
- Why: iteration 67 parked ~250 abilities one clause short of done, all on the
  same node: "the number of" reduces only through
  `"the number" "of" <permanent active>`, and the four biggest things that
  follow it are not permanents but *cards in a zone* — "cards in your hand" 69
  card texts, "creature cards in your graveyard" 41, "instant and sorcery cards
  in your graveyard" 16, "cards in their hand" 15. A card is not a permanent
  [CR 110.1], so the permanent rule cannot be widened to cover them.
- What: a `NumberOfCards` struct node beside the existing
  `NumberOfPermanents` / `NumberOfActivePermanents`, one `GameStateNumber`
  variant and one `NodeKind` variant appended last so no existing id moves,
  plus one rule in `rules/number/game_state_numbers.rs`.
  It holds a bare
  `object::specified_object::SpecifiedCard` rather than a quantified card
  reference, which is the one place it departs from its permanent siblings, and
  that is deliberate on two counts. Semantically "the number of" *is* the
  quantification, so the noun phrase it counts is always a bare plural with no
  quantifier of its own. Mechanically, keying the rule on a quantified card
  reference would also match everything the permanent rule already matches,
  because `<permanent active>` lifts to `CardActive` in `rules/object/card.rs`
  — every permanent count would get a second derivation and the coin flip
  between them would sometimes report a permanent count as a card count.
  There is no implicit-"all" `<specified card>` → `CardActive` rule to mirror
  `rules/object/permanent.rs`'s, and this fix deliberately does not add one for
  the same reason.
- Evidence: `Maro` ("~'s power and toughness are each equal to the number of
  cards in your hand") parses end to end and did not before; `Soul Warden` and
  the permanent counts still parse. `Mortivore` moves on to the next blocker,
  "all graveyards", which is not a `ZoneReference` yet.
- Iteration: 68

## D-053 · "on the battlefield" is a zone specifier on the permanent families, built from those two tokens only
- Why: 78 counting phrases in the corpus end "on the battlefield" ("the number
  of Forests on the battlefield", "for each Elf on the battlefield"), and they
  died on the `on`: `ZoneSpecifier` exists and `CardSpecifier::Zone` already
  lifts it, but no permanent family had a zone specifier at all, so the parser
  wanted one more subtype / colour / control specifier and there was none.
  Sampling the `On` group, what carries the phrase is creature subtypes first
  (Elf, Zombie, Goblin, Sliver, Squirrel, Bird, Wizard, Cleric), then "creature"
  itself, then lands (Forest, Swamp, Locus), then a handful of artifacts and
  enchantments / Auras.
- What: a `Zone(ZoneSpecifier)` variant on `CreatureSpecifier`,
  `LandSpecifier`, `ArtifactSpecifier`, `EnchantmentSpecifier` and
  `PermanentSpecifier`, plus one rule each in `rules/object_specifiers/`.
  Each rule is keyed on the two tokens `"on"` + `GlobalZone::TheBattlefield`
  rather than lifting the generic `<preposition> <zone>` specifier that
  `common_specifiers.rs` builds for "from" and "in". That is the whole point:
  the battlefield is the only zone a *permanent* can be in [CR 110.1] — an
  object anywhere else is a card, not a creature or a land — so lifting the
  generic specifier would make "a creature in your graveyard" grammatical, and
  a looser grammar buys spurious derivations that can win the ambiguity coin
  flip against the right one. The reduction cannot filter the zone instead: a
  `ZoneReference` is a parser node whose id does not depend on its payload, so
  a rule over it would have to return `Err` for every non-battlefield zone, and
  a reduction that returns `Err` fails the whole card.
  The permanent one is the only one of the five not yet reachable: `rules/
  specified_object/specified_permanent.rs` has a single rule,
  `<permanent kind>` → `SpecifiedPermanent` with `specifiers: None`, and
  nothing in the grammar consumes `ParserNode::PermanentSpecifiers` at all — so
  the pre-existing `Control` and `Color` lifts in
  `rules/object_specifiers/permanent_specifiers.rs` are dead for the same
  reason, and "permanents you control" does not parse either. It is kept for
  symmetry and goes live with the missing `<permanent kind> <permanent
  specifiers>` rule; see NOTES for why that rule was not added here.
- Evidence: "you gain 1 life for each Forest on the battlefield" (`Fruition`),
  "… for each Elf on the battlefield", "… for each artifact on the
  battlefield", "… for each Aura on the battlefield" and "… for each creature
  on the battlefield" all parse end to end and none did before.
- Iteration: 68

## D-054 · a bare "permanent" noun takes specifiers, like every other object noun
- Why: `rules/specified_object/specified_permanent.rs` had exactly one rule,
  `<permanent kind>` → `SpecifiedPermanent` with `specifiers: None`, and
  nothing anywhere consumed `ParserNode::PermanentSpecifiers`. So the whole
  `rules/object_specifiers/permanent_specifiers.rs` module was dead — "permanents
  you control" did not parse, even though "creatures you control" has all along
  — and D-053's new `PermanentSpecifier::Zone` would have been dead with it.
  `specified_card.rs` has carried the equivalent rule for cards from the start;
  this is the permanent twin of it, not a new idea.
- What: one rule, `<permanent kind> <permanent specifiers>` →
  `SpecifiedPermanent`. No tree change: `SpecifiedPermanent::specifiers` is
  already an `Option` and was simply never filled.
  It does buy a second derivation for the kinds that carry a noun of their own:
  "creatures you control" already reduces as a specified *creature* that then
  lifts to a permanent kind, and can now also reduce as a permanent kind
  plus permanent specifiers. That overlap is the same shape `specified_card.rs`
  lives with, and it costs only ambiguity, never an `Err` — measured on the
  corpus it gains 5 cards and 13 abilities and loses none.
- Evidence: "you gain 1 life for each permanent you control", "you gain 1 life
  for each permanent on the battlefield" parse and did not before; "destroy all
  permanents" and "whenever another creature you control enters, you gain 1
  life" still parse.
- Iteration: 68

## D-055 · investigate is a deed of its own, shaped like scry without the amount
- Why: `Investigate` was 78 cards / 47 sampled abilities failing at character 0
  on the keyword itself, with no rule at all — the same shape D-050 found for
  scry and surveil. CR 701.33 makes it "create a Clue token": one token, no
  number, so the deed is a player and nothing else.
  Sampling the group, the corpus writes it bare on 60 abilities
  ("investigate.", "{4}, {T}: investigate.", "creatures you control get +2/+1
  until end of turn. investigate.") against 5 for "investigate twice", 2 for
  "investigate X times", 2 for "investigates", and single cards for
  "investigate three times", "investigate an additional time" and "investigate
  once for each …". The repetition wordings modify the whole deed rather than
  naming a quantity inside it — "investigate twice" creates two Clues the way
  doing the deed twice would — so they are left to a repetition rule and the
  node deliberately has no amount child to put them in.
- What: `deed::investigate::Investigate<Q>` in `boseiju_tree` (hand-written for
  the reason D-050 gives: generic over the quantifier, and its `NodeKind` is
  the nested `DeedKind(DeedNodeKind::Investigate)` that `#[node(kind = ...)]`
  cannot express), one `Deed` variant with its three match arms, one
  `DeedNodeKind` variant and one `PlayerAction` variant, all appended last so
  no existing id moves. In the parser, `rules/deed/investigate.rs` carries
  scry's five rules with the `Number` taken out, plus the four registrations
  D-050 enumerates: `deed.rs`'s `mod` line and `rules()` list,
  `active_deeds.rs`, `passive_deeds.rs` and `player_action.rs`.
- Evidence: `Investigate.`, `{4}, {T}: Investigate.` and `Target player
  investigates.` all parse end to end and none did before; `Create a Treasure
  token.` still parses. Over the corpus this fix alone is +38 cards and +59
  abilities.
- Iteration: 68

## D-056 · amass, discover and recruit are three more deeds in the scry / investigate family
- Why: all three were whole error groups failing at the keyword itself with no rule at all —
  `Amass` 76 cards, `Discover` 40, `Recruit` 18 — and all three already lex to
  `Token::KeywordAction(Tensed { keyword_action, .. })`, so the gap was grammar and nothing
  else. D-050 and D-055 had already settled the shape twice over; this is the third and fourth
  and fifth application of it, and the handover of iteration 68 named it as the cheapest work
  on the board for exactly that reason.
  There *is* an older `AmassKeywordAction` in
  `boseiju_tree/src/ability_tree/imperative/keyword_action/amass.rs` with a rule in
  `boseiju_parser/src/ability_tree/rules/keyword_action/amass.rs`, but `mod keyword_action;`
  is commented out in `rules.rs`, so that whole path is uncompiled dead code (AGENT.md's
  "28 files not in their parent's mod list"). It also has no player child and builds a
  `SpellAbility` with no effects via an `ability()` stub marked `Fixme: unimplemented`, so it
  was never a candidate to revive — it is not the deed, it is a placeholder for one.
- What: three new nodes in `boseiju_tree/src/ability_tree/deed/`, three `Deed` variants with
  their three match arms each, three `DeedNodeKind` variants and three `PlayerAction` variants,
  all appended last so no existing id moves. In the parser, three rule modules under
  `rules/deed/` carrying the five-wording family (implicit "you", third person active, bare
  infinitive active, third person passive, bare infinitive passive) and the four registrations
  D-050 enumerates.
  - `Recruit<Q>` is `Investigate<Q>` with the keyword swapped: "draw a card, then discard a
    card, and create a 1/1 white Human Soldier creature token if the discarded card was a
    nonland card" names no quantity, so a player is the only child.
  - `Discover<Q>` is `Scry<Q>` with the keyword swapped: CR 701.52 takes one number, the mana
    value cut-off, and the library is always the discovering player's own.
  - `Amass<Q>` is `Scry<Q>` **plus a creature type**: `player`, `army_type`, `amount`. CR 701.44
    makes the type what the created Army token gets and what an existing Army keeps, and every
    printing in the corpus spells it out — "amass Orcs 2" (13), "amass Zombies 2" (10), "amass
    Goblins 1" (7), "amass Orcs X" (10) — with no amountless or typeless wording anywhere. So
    the type is a child, not a specifier on something else, and the rule is the three-element
    sequence keyword + `ParserNode::CreatureSubtype` + `ParserNode::Number`.
    `ParserNode::CreatureSubtype` already exists and is already produced, by the
    `mtg_data::CreatureType::all()` fan-out in `rules/token/token_type_line.rs`; its id does not
    depend on the subtype, so one rule covers every army type.
- Also fixed, in the lexer and in one line each: "amasses" and "recruits" had no arm at all, and
  "discovers" was mapped to `Tense::SimplePast` — a copy of the "discovered" arm below it rather
  than the third person singular present it is. Nothing matched `SimplePast` + `Discover` before
  (there were no discover rules), so correcting it cannot regress a card, and without the three
  arms the third-person half of each new family would be unreachable. The corpus writes
  "each player amasses Rats X" and "its controller amasses Goblins X" (2 cards), "that player
  discovers" (1) and "that player recruits" (1).
- Evidence: `Amass Zombies 3.`, `When this creature dies, amass Zombies 2.`, `Whenever you
  attack, amass Goblins 2.`, `Discover 4.`, `At the beginning of your end step, discover 5.`,
  `When this creature enters, recruit.`, `Target player recruits.` and `Create a Treasure
  token.\nAmass Orcs 2.` all parse end to end and none did before; `Scry 2.` and
  `{4}, {T}: Investigate.` still parse. The `Amass` group is down from 76 cards to 4, and all
  4 are false attributions — ability-word lines such as "lord of chaos — …" that have nothing
  to do with the keyword.
- Iteration: 69

## D-057 · "discard a card:" is an atomic cost, built from a passive discard deed
- Why: the handover of iteration 67 measured it as the 5% tail of the `Colons` group, and the
  corpus agrees it is not small: "Discard a card:" is 219 printings, "Discard two cards:" 16,
  "Discard three cards:" 3, "Discard X cards:" 1. `AtomicCost` had `Life`, `Loyalty`, `Mana`,
  `Sacrifice`, `Tap` and `Untap` but no discard, so every one of them died on the colon:
  "discard a card" reduced fine as a `DeedDiscardActive`, and an active deed is a
  `PlayerAction`, never a cost.
- What: one `AtomicCost::Discard(DiscardPassive)` variant with its one `display_node` arm, one
  rule lifting `ParserNode::DeedDiscardPassive` to `AtomicCost` in
  `rules/cost/atomic_cost.rs` beside the sacrifice and tap lifts, and — the piece that was
  actually missing — a passive twin of the existing implicit-"you" rule in
  `rules/deed/discard.rs`. `DeedDiscardPassive` was only ever built from an explicit player
  ("target player discards a card"), so the bare cost wording had no passive reading at all.
  `rules/deed/sacrifice.rs` has carried exactly this pair since the start and its comment
  states the discipline: the same wording gets both readings and the context picks one, because
  only the passive deed reduces to an `AtomicCost` and only the active one to a `PlayerAction`.
  The lift goes in `atomic_cost.rs`, not the `imperative_cost.rs` the handover named:
  `atomic_cost.rs` holds every other deed-to-cost lift including a `TapPassive` one that
  `imperative_cost.rs` duplicates, so the family lives there.
- Not covered, and deliberately: "Discard this card:" (cycling- and madness-style costs). The
  `Discard` deed holds a player and a `Number` and has no object child, so "this card" has
  nowhere to go — it would need a card reference on the deed, which is a change to an existing
  node's children and therefore a proposal, not a decision. It is also far smaller than the
  492 raw matches suggest: almost all of them are inside the parenthesised reminder text that
  `preprocess` strips.
- Evidence: `Discard a card: Draw a card.`, `{1}, Discard a card: Draw a card.`,
  `{1}, {T}, Discard a card: Draw a card.` and `Discard two cards: Draw a card.` all parse end
  to end and none did before; `Discard a card.`, `Target player discards a card.` and
  `{T}, Sacrifice a creature: Draw a card.` still parse.
- Iteration: 69

## D-058 · removing counters is a deed of its own, and an atomic cost
- Why: `Remove` was the handover's target at 435 abilities and the corpus wording is almost
  uniform — `"remove" <number> <counter kind> "from" <permanent>`, 100 printings of
  "+1/+1 counter", 38 "time counter", 36 "charge counter", 26 "fade counter", 25 "shield
  counter", down a long tail — plus 58 with no kind stated at all ("remove a counter from
  target permanent", "remove up to five counters from target permanent"). Nothing covered any
  of it: `boseiju_tree/src/ability_tree/deed/` had `counter.rs` (countering a *spell*) and
  `put_counters.rs` and nothing between them.
- What: a `RemoveCounters<Q>` deed mirroring
  [`deed::put_counters::PutCounters`] — an object the counters come off and a list of
  amount-and-kind pairs — with its `DeedNodeKind::RemoveCounters`, `Deed::RemoveCounters`,
  `PlayerAction::RemoveCounters`, `AtomicCost::RemoveCounters` and the two `ParserNode`
  variants, and four rules in `rules/deed/remove_counters.rs`: the stated-kind and the
  unstated-kind wording, each in its active and its passive reading.
- Two things that are *not* copies of `put_counters`:
  - **the kind may be unstated.** "remove a counter from target permanent" names no counter;
    the bare noun lexes to the untensed `intermediate::AmbiguousToken::Counter`, the very
    token the "counter a spell" verb uses, so the two are told apart by the shape of the rule
    alone (D-023's discipline). That reading needs a counter kind that can say "any", hence
    `RemovableCounterKind { AnyCounter, NewCounter }` next to `put_counters`'s
    `CounterKind { NewCounter }` rather than a shared type — counters are always *put* on by
    name, so the put side has no use for the variant.
  - **both readings of the bare verb are offered**, exactly as D-057 did for discard, because
    half of this group is activation costs ("{T}, remove a +1/+1 counter from ~: draw a
    card.", "remove a charge counter from this artifact: add {C}.") where only the passive
    deed reduces to an `AtomicCost`, and half is imperatives ("remove up to five counters from
    target permanent.") where only the active deed reduces to a `PlayerAction`. Here the
    quantifier family hangs on the **object**, not on a player as it does for discard and
    sacrifice, so the pair is `PermanentActive` / `PermanentPassive`.
- The two node kinds `RemovableCounterKind` and `RemovableCounterOnPermanent` were already in
  `node_kind.rs`, unused: `boseiju_tree/src/ability_tree/imperative/` declares no `mod` for any
  of its files, so **nothing under it is compiled** — the handover of iteration 69 called
  `remove_counters_imperative.rs` "compiled-but-unreached" and that is wrong, it is not
  compiled at all. The new types reuse those two ids, which is what they were minted for; the
  dead file was not revived (D-056's lesson on `keyword_action/amass.rs`).
- Not covered, deliberately: **"remove all counters from ..."** ("Aether Snap", "Vampire
  Hexmage", ~20 printings). "all" lexes to `CountSpecifier(All)`, not to a `Number`, and
  `Number` has no "all" variant, so the amount has nowhere to go. Also untouched, and a
  different effect entirely despite sharing the verb: "remove <creature> from combat"
  ("Reconnaissance", "Labyrinth of Skophos", "Gustcloak Runner").
- Evidence: `Remove up to five counters from target permanent.`,
  `Remove a +1/+1 counter from this creature: Add {C}.`,
  `{3}: Remove an ice counter from ~.`, `{T}, Remove a +1/+1 counter from ~: Draw a card.`,
  `Remove a divinity counter from ~: Destroy all lands.`,
  `Remove a charge counter from this artifact: Add {C}.` and
  `Remove two +1/+1 counters from target creature.` all parse end to end and none did before;
  `Counter target spell.`, `Put a +1/+1 counter on target creature.` and
  `Discard a card: Draw a card.` still parse. Corpus: 7045 -> 7129 cards, 23955 -> 24128
  abilities.
- Iteration: 70

## D-059 · "protection from <quality>" is a keyword ability with an argument
- Why: the `From` group was 383 abilities and almost all of it is one line — "protection from
  red" (49 printings), "from black" (63), "from white" (43), "from blue" (18), "from green"
  (16), then a tail of card types ("from artifacts" 15, "from creatures" 11) and subtypes
  ("from vampires", "from demons", "from zombies"). The word "protection" is in
  `boseiju_lexer::terminal::StandaloneKeywordAbility`, so it *did* reduce — to a keyword
  ability with no argument — and then the parse sat on the preposition with nothing to do.
- What: a `ProtectionKeywordAbility` node holding a `ProtectionQuality`, its
  `KeywordAbilityNodeKind::Protection` and `ExpandedKeywordAbility::Protection` variants, a
  `NodeKind::ProtectionQuality`, and one rule in
  `rules/keyword_ability/protection.rs`: keyword + `From` + `ParserNode::ColorSpecifier`.
- Why a `ProtectionQuality` enum rather than a bare colour child: CR 702.16b lists what a
  quality may be — a colour, a card type, a subtype, a card name, "everything" — and each of
  those reduces to a *different* node, so the quality is a choice, not a colour. Only the
  colour variant is built; `ParserNode::ColorSpecifier` already covers the five colours and
  colorless in one rule, which is about half the group. The rest is a rule and a variant each,
  and the next iteration's first candidate.
- The standalone reading of the bare word is left in place. It is not wrong to have both —
  the Earley table explores both and only the longer derivation completes on a real printing —
  and removing `Protection` from the standalone list is a subtractive change to a generated
  lexer vocabulary.
- Evidence: `Protection from red`, `Protection from white`, `Protection from colorless` and
  `Flying, protection from blue` all parse end to end and none did before; `Flying` still
  parses. Corpus over the whole iteration: 7045 -> 7198 cards, 23955 -> 24238 abilities.
- Iteration: 70

## D-060 · a rule family of one repeated element shares one reduction
- Why: `deed/add_mana.rs` spelled "add <mana symbol>" at one symbol and at two, and stopped
  there, so "add {b}{b}{b}." (Dark Ritual), "{t}: add {c}{c}{c}." and "add {w}{u}{b}{r}{g}."
  had no rule at all — `mana.rs` has carried the same ladder up to five for `ManaCost` all
  along, and nothing but the length of the copy-paste decided where each stopped. The same
  shape blocked the choice lists: "{t}: add {r}, {g}, or {w}." is every tri-land and every
  obelisk, and only the comma-less "add A, B or C" at exactly three was written down.
- What: both families are now generated. `symbol_run_rules()` emits one rule per arity from one
  to `MAX_CHILDREN_PER_NODE`, and `oxford_comma_or_list_rules()` one per possibility count from
  three up, each over the Oxford-comma shape "add M, M, …, or M".
- The design point: **the generated rules of one family share a single `reduction`, which reads
  the consumed nodes back by kind rather than mirroring one `expanded` exactly.** AGENT.md's
  rule is that the reduction arm mirrors `expanded`, and that is right when a rule has a shape;
  here the whole family *is* one shape with a repetition count, so twelve literal arms would be
  twelve copies of the same body differing only in how many bindings they name — which is
  precisely the thing that made the file stop at two. The safety property AGENT.md actually
  cares about is preserved: the shared reduction still returns `Err` on anything that is not
  the shape, so it cannot silently accept a sequence `expanded` did not describe.
- The arity ceilings are read off the data structures rather than guessed: the symbol run stops
  at `boseiju_tree::MAX_CHILDREN_PER_NODE`, the capacity of `ManaToAddSymbols::symbols`, and the
  or-list at `min((RuleLhs::MAX_TOKENS - 1) / 2, MAX_CHILDREN_PER_NODE - 1)` — `RuleLhs` holds
  16 elements and a list of n possibilities fills 2n + 1 of them, so seven binds, two more than
  the five colours any printing lists. A run longer than the ceiling has no rule, rather than a
  rule whose reduction would have to fail and take the whole card with it.
- Evidence: `add {b}{b}{b}.`, `add {w}{u}{b}{r}{g}.`, `add {r}{r}{r}{r}{r}.`,
  `{t}: add {c}{c}{c}.`, `{t}: add {r}, {g}, or {w}.`, `{t}: add {r}, {g}, {w}, or {u}.`,
  `{1}, {t}: add {u}, {b}, or {r}.` and `{t}, pay 1 life: add {g}, {u}, or {r}.` all parse end
  to end and none did before; `{t}: add {g}.`, `{t}: add one mana of any color.` and the
  comma-less `add {r}, {g} or {w}.` still parse.
- Iteration: 71

## D-061 · a negated quality is a specifier, keyed on the whole word
- Why: `intermediate::NonKind` has one arm per negated quality ("nonland", "noncreature",
  "nontoken", "nonbasic", …) and **the parser mentioned it nowhere at all** — zero grep hits
  under `boseiju_parser/src`. So every wording that spells one died on that token: `NonLand`
  alone was 335 abilities, and over the corpus "nonland permanent" is 615 printings,
  "nonland card" 500, "noncreature spell" 401, "nontoken creature" 238, "nonbasic land" 86,
  "noncreature artifact" 60.
- What: a `NonSpecifier` node holding the `NonKind` token, a `NodeKind::NonSpecifier`, a
  `TerminalNodeKind::NonKind` pair for the token itself, a `Non(NonSpecifier)` variant on the
  artifact, card, creature, enchantment, land, permanent and spell specifier enums, and one
  rule module `rules/object_specifiers/non_specifiers.rs`: one rule per quality making the
  specifier, then one lift per family.
- Why the token and not a tree-side enum: Magic writes a negated quality as *one word* and so
  does the lexer — "nonland" is a single token, not "non" applied to "land" — so there is
  nothing to compose it out of. And the qualities are not one family: `NonLand` and
  `NonCreature` negate card types, `NonBlack` a colour, `NonBasic`/`NonLegendary`/`NonSnow`
  supertypes, `NonToken`/`NonAttacking` states. Reducing them to any one of those would need a
  four-way split for no gain, so the specifier keeps the token and the node walks it the way
  `ColorSpecifier` walks `terminal::Color`.
- `NonKind` lives in the lexer's `intermediate` module and every other token the tree stores is
  a `terminal` one, but it is a terminal in everything that matters: one arm per word, a
  concrete game value, nothing built on top of it. Its `Node` impl therefore went in
  `boseiju_tree/src/ability_tree/terminal/non_kind.rs` alongside `order.rs` and
  `damage_kind.rs`, with the same dummy-terminal child per quality so a consumer can tell
  "nonland" from "nontoken" through `children()` without matching on the node type. The lexer
  side gained `ConstVariants`, `serde`, `Default`, `Display` and an `all()` read off
  `ConstVariants::VARIANTS` — all additive, and `all()` is derived rather than written out so
  it cannot fall behind the enum.
- **No placement rule was needed.** Every specified-object family already carries a
  "<specifiers> <kind>" shape (the permanent one since iteration 71), which is exactly the
  position English puts a negated quality in, so the lift alone placed the word in all seven.
  The planeswalker family was left out on purpose: there is no `ParserNode::PlaneswalkerSpecifier`
  to lift into, so a variant there would have been dead.
- Evidence: `Exile all nonland permanents.`, `Destroy all nonland creatures.`,
  `Exile target nonland permanent.`, `Tap X target nonland permanents.`,
  `Whenever you cast a noncreature spell, draw a card.`,
  `Search your library for a nonbasic land card.`, `Tap target nontoken creature.`,
  `Destroy target nonblack creature.`, `Return target nonland permanent to its owner's hand.`,
  `Destroy target nonbasic land.` and `Destroy target noncreature artifact.` all parse end to
  end and none did before. Corpus: 7361 -> 7567 cards, 24519 -> 24842 abilities.
- Iteration: 72

## D-062 · "enchant" takes any specified permanent, not the literal word "creature"
- Why: `rules/keyword_ability/enchant.rs` was keyed on the literal `CardType::Creature` token
  and built the whole `PermanentReference` out of nothing — kind, specifiers and all — so
  "enchant creature" was the only aura subject the grammar had. "enchant land" (85 printings),
  "enchant creature you control" (47), "enchant permanent" (23), "enchant artifact" (20),
  "enchant nonland permanent" (6, reached by D-061) and the rest of the tail all died on the
  noun; some of them are the `Or` group's examples ("enchant creature or land").
- What: one rule, "enchant <specified permanent>", replacing the literal one. The quantifier is
  still the implicit "target" CR 702.5b gives an aura, built empty at the end of the keyword the
  way `deed/draw.rs` builds the elided "you"; the subject is now whatever `SpecifiedPermanent`
  derived, which covers "creature" as a strict special case of what it covered before.
- The literal rule was removed rather than left beside the general one: it produced a *different*
  tree for the same span (a hand-built `CreatureKind::Creature` rather than the one the kind
  rules build), so keeping both would have made every aura in the corpus print one of two trees
  at random for no gain. Verified `Enchant creature` still parses before and after.
- Not covered, and deliberately left: "enchant player" and "enchant opponent" (51 printings).
  `EnchantKeywordAbility::enchantable_object` is an `object::Permanent`, so a player cannot be
  the subject at all; widening it is a change to an existing node's child, which is a P-entry,
  not a D-entry.
- Evidence: `Enchant land`, `Enchant permanent`, `Enchant artifact`, `Enchant creature you
  control` and `Enchant nonland permanent` all parse end to end and none did before; `Enchant
  creature` still parses. Corpus for this fix alone: 7567 -> 7589 cards, 24842 -> 25104
  abilities.
- Iteration: 72

## D-063 · a card type used before another card type is a specifier
- Why: a permanent may carry several card types at once [CR 205.2b] and Oracle text spells that
  by stacking the type words, the last one being the noun the reference is built on: "artifact
  creature", "artifact land", "enchantment creature". Every one of those words lexes as the same
  `terminal::CardType` token, and the grammar only ever read that token as a *kind*, so the
  second type word found a complete object reference already built and nothing to attach to.
  "destroy target artifact creature." died on the dot with "creature" consumed and no deed
  closed; "artifact creatures you control have flying." died on "have" the same way.
- What: a `TypeSpecifier` node holding the `terminal::CardType` token, a `NodeKind::TypeSpecifier`,
  a `Type(TypeSpecifier)` variant on the artifact, creature, enchantment, land and permanent
  specifier enums, and one rule module `rules/object_specifiers/type_specifiers.rs`: one rule per
  card type making the specifier, then one lift per family. Exactly the shape D-061 proved out,
  and like D-061 **no placement rule was needed** — every family already carries a "<specifiers>
  <kind>" shape, which is the position English puts the restricting type word in.
- `terminal::CardType` already had a `Node` impl (`terminal/mtg_data_as_token/card_type.rs`) and
  an `all()`, so the lexer side needed no change at all — strictly less work than `NonSpecifier`,
  which had to gain four derives first.
- The card and spell families were deliberately left out, which is the one place this differs
  from D-061. "<card type> card" and "<card type> spell" already parse, through
  `CardKind::Permanent` and the spell kinds, which take a whole `SpecifiedPermanent` as the noun's
  content. A specifier lift there would hand the same span a second, differently-shaped
  derivation for no new wording — the thing D-062 removed the literal "enchant creature" rule to
  avoid. They get the type specifier transitively instead: "artifact creature card" is
  `CardKind::Permanent` over the `SpecifiedCreature` these rules build, and it parses.
- The over-generation is accepted: nothing stops "creature creature" or "sorcery land", because
  the restriction on which card types may co-occur is a type-line fact, not a grammar fact, and
  the corpus never writes those. Keyed per card type rather than on the token family because the
  id a rule matches on is the id of the value inside the token.
- Evidence: `Destroy target artifact creature.`, `Destroy target artifact land.`,
  `Destroy target enchantment creature.`, `Exile target artifact creature you control.`,
  `Destroy all artifact creatures.`, `Counter target artifact spell.`, `Enchant artifact creature`
  and `Search your library for an artifact creature card.` all parse end to end and none did
  before; `Destroy target creature.`, `Destroy target artifact.`, `Destroy target nonland
  permanent.` and `Destroy target noncreature artifact.` still parse. Corpus: 7589 -> 7640 cards,
  25104 -> 25194 abilities, frontier 1443174 -> 1450497.
- Iteration: 73

## D-064 · `Specifiers::merge_specifiers` is total
- Why: `merge_specifiers` had two arms and `_ => unimplemented!("fuck me")`, and D-063 reached it.
  The panic is not a failed card — it aborts the process, so `ability_count` printed nothing at
  all and `check.sh` reported `abilities parsed 25104 -> (-25104)` while `card_count` happened to
  survive. Reproduced with `debug_many --group Dot 3`, which parses every ability in the corpus to
  attribute them: `panicked at specifiers.rs:34: not implemented: fuck me`.
- What: two more arms, both exact. The two sides of the function are the specifiers written before
  and after the same noun, so the result is their conjunction; `add_factor_specifier` already
  distributes a single factor over any shape including an or-list, so the only thing missing was
  to reduce the other side to factors. A `Single` is one factor (the arms that existed) and an
  `And` is a list of them, folded one at a time.
- The leftover case is a disjunction on *both* sides, which is a product of two or-lists and
  cannot be held by `SpecifierOrOfAndList` at all — its outer list caps at three
  (`or_of_ands.rs`), so two or-lists of two would need four. That arm keeps the left-hand reading
  rather than panicking. Verified unreachable: the arm was temporarily made
  `unimplemented!("PROBE: ...")` and a full per-ability corpus scan did not reach it.
- Not a reduction returning `Err` instead, which was the other option: an `Err` fails the *whole
  card*, including abilities that parse, so it would have cost cards that a correct merge keeps.
- Iteration: 73

## D-065 · counters a player gets are their own deed, `GetCounters`
- Why: the `Get` group's counter family ("you get {E}{E}.", "each opponent gets a poison
  counter.", "that player gets two poison counters.", "you get two rad counters.") had no deed at
  all. Energy, experience, poison and rad counters are not on an object [CR 122.1a], they are on a
  player, so `put_counters::PutCounters` cannot hold them: its `object` is an
  `object::Permanent<Q>` and widening it would be a structural change to a node 500 rules already
  key on. The lexer needed nothing — `{e}` is already a `Counter` token, "poison counter" /
  "poison counters" is one token, and "a"/"two"/"one or more" already reduce to `Number`. Every
  card in the family died exactly on the `Get` token with a clean stream behind it.
- What, all additive: `deed::get_counters::GetCounters<Q> { player: PlayerReference<Q>, amount:
  Number, counter: put_counters::CounterKind }`, a `DeedNodeKind::GetCounters` (appended last, so
  no existing deed kind id moves), a `Deed::GetCounters` variant with its three hand-written arms,
  a `PlayerAction::GetCounters` variant, `ParserNode::DeedGetCounters{Active,Passive}`, and
  `rules/deed/get_counters.rs` registered in `rules/deed.rs` with the three lifts (active deed,
  passive deed, player action).
- The counter kind is `put_counters::CounterKind` rather than a new enum: it is the same
  vocabulary, only the thing it sits on differs, and "that many counters" will want the same
  anaphoric variant on both deeds when it arrives.
- Two rule families. "<player> get(s) <number> <counter>" is generated per counter kind and per
  tense times the active/passive split (1008 rules), the shape `put_counters` already uses,
  because the id a rule is keyed on is the id of the *value* in the token. "<player> get(s)
  <counter><counter>…" covers the energy runs, which carry their amount in their own length with
  no number word: one rule per length 1..=4 (the longest the corpus writes), so a run of n symbols
  has exactly one derivation, and the amount is a `Number::Flat` of the run length as D-060 did
  for mana runs. The run family is keyed on the energy counter alone for a *lexical* reason, not a
  card-specific one: `{e}` is the only counter the lexer accepts as a mana-style symbol
  (`terminal/counter.rs`), and only a symbol can be written twice in a row with no word between.
- **`PlayerAction` is the barrier a new active deed has to be lifted through, and missing it looks
  exactly like a rule that was never registered.** Prediction in this parser is top-down and keyed
  on a rule's *merged* id (`rule_map.rs`), so a deed nobody expects is never predicted and the
  verb reads as an unexpected token — 1024 registered rules, rule registration green, and "you get
  a poison counter." still failing on `Get` with no `DeedGetCountersActive` anywhere in the
  expectation list. The `DeedActiveForm` lift in `active_deeds.rs` is not enough on its own: an
  imperative sentence reaches a deed through `PlayerAction`, which `player_action.rs` documents as
  "a sublist of the deeds in the active form, acting as a barrier to prevent any deed from being a
  player action". Adding the `PlayerAction::GetCounters` variant and its one-element rule is what
  made the whole family parse.
- The deed node's `Node` impl is hand-written, which `#[derive(Node)]` cannot do here: the derive
  emits `crate::NodeKind::#kind` from a single ident, and every deed's id is
  `NodeKind::DeedKind(DeedNodeKind::X)`. That is why all 33 deeds are hand-written, and
  `boseiju_derive` is read-only. Accepting a path (or a deed-kind option) in `#[node(kind = ...)]`
  would take the whole deed family through the derive.
- Evidence: "you get {e}.", "you get {e}{e}.", "you get {e}{e}{e}.", "you get a poison counter.",
  "each opponent gets a poison counter.", "each player gets a poison counter.", "that player gets
  two poison counters.", "you get two rad counters.", "its controller gets a poison counter." and
  "you get an experience counter." all parse end to end and none did before; of the real cards
  Tune the Narrative, Prologue to Phyresis, Phyrexian Vatmother, Pistus Strike, Infectious
  Inquiry, Ichor Rats, Glimmer of Genius, Marsh Viper and Territorial Gorger ("whenever you get
  one or more {e}", the passive form) now parse whole. Corpus: 7640 -> 7658 cards, 25194 -> 25306
  abilities, frontier 1450497 -> 1454975.
- Iteration: 74

## D-066 · "enchant <player>" is a second enchant keyword ability, over a player
- Why: the half of the aura subject D-062 could not take. 47 printings write "Enchant player" and
  4 "Enchant opponent", and `EnchantKeywordAbility::enchantable_object` is an
  `object::ActivePermanent` — a player is not a permanent, so no widening of `SpecifiedPermanent`
  reaches it. Verified before the fix: "enchant player" died on the `Player` token with the whole
  `SpecifiedPermanent` family in the expectation list and nothing for a player noun.
- What, all additive: `EnchantPlayerKeywordAbility { enchantable_player: ActivePlayerReference }`,
  an `ExpandedKeywordAbility::EnchantPlayer` variant and a `KeywordAbilityNodeKind::EnchantPlayer`
  (both appended last so no exported id moves), and two rules in `rules/keyword_ability/enchant.rs`
  sharing one `enchanted_player` body.
- Keyed on the bare player noun ("player", "opponent") rather than on a whole player reference,
  which is the one place this differs from D-062's "take the specified form" shape: there is no
  countless player node. `PlayerActive` is always `SpecifiedPlayer`, which *holds* its quantifier,
  so unlike the permanent side (`SpecifiedPermanent` = noun + specifiers, `PermanentReference` =
  quantifier + that) a player noun has nothing to reduce to on its own. The implicit "target" CR
  702.5b gives every aura subject is therefore built in the rule, empty at the end of the keyword,
  the same way the permanent rule above it builds it. "opponent" carries the same
  `PlayerSpecifier::Opponent` the `<quantifier> opponent` rules in `rules/player.rs` attach.
- A countless player noun node would collapse the two rules into one and would also give "deals N
  damage to target creature or player" (P-002) the countless player branch it is still missing. It
  is a bigger change than this group justifies on its own; noted here so the next reader sees the
  two wants are the same want.
- Evidence: "enchant player" and "enchant opponent" parse end to end and neither did before; "Eye
  of Singularity" parses whole; "enchant creature", "enchant land you control" and "enchant
  artifact creature" still parse. Corpus for this fix alone: 25306 -> 25352 abilities, frontier
  1454975 -> 1456118, cards unchanged at 7658 (the "enchant player" cards all carry a second
  ability that still fails -- Cruel Reality dies on "enchanted player's upkeep").
- Iteration: 74

## D-067 · a player gaining an ability is its own continuous effect, `PlayerGainsAbilitiesEffect`
- Why: "you have shroud.", "you have hexproof." and "you have protection from <quality>" had no
  node to land in. `rules/object_mods/creature_has_ab.rs` already parses "<permanent> has/have/
  gains <ability>" for every permanent subject, but it builds an `ObjectModsEffect`, whose
  `object` field is an `object::ActivePermanent` — a player is not a permanent, so no widening of
  the permanent side reaches it. Verified before the fix: "you have shroud." died on the `Have`
  token with only deed-active and statement rules in the expectation list and nothing wanting a
  verb after a player. This is the third time the same wall has been hit (D-062 on the aura
  subject, D-066 on "enchant player"), and the answer is the same one: a sibling node, not a
  widened field, because widening an existing node's field is structural and every rule above it
  reads it.
- What, all additive: `ability_tree::player_mods::PlayerGainsAbilitiesEffect { player:
  ActivePlayerReference, abilities: AbilityTree }`, a `NodeKind::PlayerGainsAbilitiesEffect`
  appended last, a `ContinuousEffectKind::PlayerGainsAbilities` variant appended last, a
  `ParserNode::PlayerGainsAbilitiesEffect`, `rules/player_mods.rs` (three rules, one per verb)
  registered in `rules.rs`, and the one-element lift to `ContinuousEffectKind` in
  `rules/continuous_effect_kind.rs`.
- The node holds only the gained abilities, not a list of `ObjectMod`s. An `ObjectMod` is power
  and toughness or a gained ability, and a player has no power and toughness, so reusing it would
  have let the tree say "you get +1/+1" — it is a `HeapArrayVec` of modifications precisely
  because an object can take several kinds of them, and a player can take one.
- The lift goes to `ContinuousEffectKind`, not through `PlayerAction`: unlike the new *deed* of
  D-065 (see the note there), a continuous effect is not reached by an imperative sentence, so
  `ContinuousEffectKind` is the only thing that has to expect the new node. Checked by grepping
  for who consumes `ObjectModsEffect` before writing the rule, which is one grep and the lesson
  iteration 74 paid four turns for.
- **First node in the tree built with `#[derive(Node)]` on a struct.** AGENT.md flags that path as
  supported but untested; it is tested now. The generated `display` prints `player gains abilities
  effect:` with a labelled branch per field, which is exactly the shape the hand-written siblings
  write, and `span` is skipped by name. The one thing worth knowing: a field label defaults to the
  field name as words, so `abilities` needed `#[node(label = "gained abilities")]` to read as a
  sentence. 254 structs are still hand-written and this one is evidence they could be migrated.
- Keyed on `ParserNode::PlayerActive`, which already covers "you", "each opponent", "that player"
  and "<quantifier> player", so "each opponent has shroud." parses from the same three rules with
  no extra wording. The three verbs are generated from one `ability_gaining_verbs()` the way the
  permanent side does, because the verb's token family *and* its tense are part of the rule's id.
- Evidence: "you have shroud.", "you have hexproof.", "you have protection from black.", "each
  opponent has shroud." and "target player gains shroud until end of turn." all parse end to end
  and none did before; "creatures you control have shroud." still parses. Corpus: 7658 -> 7664
  cards, 25352 -> 25366 abilities, frontier 1456118 -> 1456580.
- Iteration: 75

## D-068 · maximum hand size is a rule modification, not an object modification
- Why: "you have no maximum hand size." (22 abilities, the largest single wording in the `Have`
  group) and "your maximum hand size is <number>." (14 more, in the `Your` group) had no node.
  Both change CR 402.2, a rule of the game: nothing about the permanent that prints them changes,
  so neither is an `ObjectModsEffect`, and the player who has the hand size is not gaining an
  ability either, so neither is D-067's `PlayerGainsAbilitiesEffect`. `ModifyRuleEffect` is
  exactly the family — it already holds `CreatureCantDoAction`, the other "the rules are different
  now" effect — and it is a derived enum, so the variant is one line.
- What, all additive: `continuous_effect::modify_rules::maximum_hand_size` with
  `MaximumHandSizeEffect { player: ActivePlayerReference, size: MaximumHandSize }`,
  `MaximumHandSize { Unlimited(NoMaximumHandSize), Exactly(Number) }` and the span-only
  `NoMaximumHandSize`; three `NodeKind` variants appended last; a
  `ModifyRuleEffect::MaximumHandSize` variant; and
  `rules/continuous_effect_kind/modify_rules_effects/maximum_hand_size.rs`, chained from its
  parent's `rules()`.
- No new `ParserNode`. The rules reduce straight to `ParserNode::ContinuousEffectKind`, the way
  the `<creature> can't <action>` rules in the same file do. A rule modification is reached only
  through `ContinuousEffectKind`, which is already predicted, so an intermediate node would have
  bought nothing but a second lift to forget — the reachability trap iteration 74 documented cuts
  both ways.
- `Exactly` holds a plain `Number` rather than a wrapper struct, so "eight", "eleven" and "twenty"
  are one rule. "is equal to the number of hour counters on this enchantment" still fails, on
  `Equal`: that is a missing `Number` form, not a missing hand size form, and it will fall out of
  whatever fixes "equal to" everywhere else. "is reduced by two" / "is increased by one" (6
  abilities) are deliberately left out: a delta is not a value, so they want a third variant
  carrying a direction, and that is a design question worth more evidence than six printings.
- "your maximum hand size" names its player by the possessive, which `rules/zone.rs` already
  treats as `PlayerReference::You` for "your library"; the same reading is used here, spanning the
  word "your". The "you have no maximum hand size" form is generated over both tenses of "have",
  so "each opponent has no maximum hand size." parses too although no card writes it.
- Evidence: "you have no maximum hand size.", "each opponent has no maximum hand size." and "your
  maximum hand size is eight." all parse end to end and none did before. Corpus for this fix
  alone: 7664 -> 7670 cards, 25366 -> 25393 abilities, frontier 1456580 -> 1457932.
- Iteration: 75

## D-069 · "this turn" is the duration "until end of turn", and a duration is a node, not a token
- Why: "{1}{u}: this creature can't be blocked **this turn**." failed at `@0` on `ThisTurn` while
  the same ability with "until end of turn" parsed end to end. Two separate causes sat behind the
  `ThisTurn` group (187 abilities / 92 cards):
  1. "this turn" lexes as `Token::BackwardDuration(BackwardDuration::ThisTurn)` — the same token
     the *backward* reading uses in "if an opponent lost life this turn" — and no rule anywhere
     turned it into a duration.
  2. The two rules that attach a duration to a continuous effect, in
     `rules/player_action/generate_continuous_effect.rs`, matched the raw lexer token
     `Token::ForwardDuration(ForwardDuration::UntilEndOfTurn)` and hardcoded `UntilEndOfTurn` on
     the result, so *only* that one spelling of a duration could ever close an effect. "until the
     end of your next turn" lexes fine and died at `@0` for exactly that reason.
- What, no tree change at all:
  - `rules/time.rs` gains a third one-element rule: `Token::BackwardDuration(ThisTurn)` reduces to
    `ParserNode::ForwardDuration { duration: ForwardDuration::UntilEndOfTurn }`, carrying the span
    of the words "this turn".
  - the two rules in `rules/player_action/generate_continuous_effect.rs` now consume
    `ParserNode::ForwardDuration` instead of the raw token, and copy the duration they were given
    instead of asserting it.
- Why "this turn" becomes `UntilEndOfTurn` rather than a new `ForwardDuration` variant: as the
  duration of an effect the two wordings mean the same thing (CR 611.2 — the effect lasts for the
  rest of the turn), and the lexer is greedy-longest, so a second terminal spelled "this turn"
  would have made the *word* ambiguous rather than the reading. The token keeps its backward
  identity; it is the parser that reads it forwards, and only in the position where a duration is
  what the grammar expects. The backward reading ("if you gained life this turn") is untouched —
  nothing consumes `ParserNode::ForwardDuration` there, so the new rule adds a derivation that
  nothing above it can use.
- The second half is the wider half: making the duration a node rather than a token means every
  `ForwardDuration` the grammar already builds now closes an effect. "until the end of your next
  turn" came free, and so will "for the rest of the game" and "for as long as it remains exiled"
  as soon as `rules/time.rs` learns their tokens.
- Evidence: "{1}{u}: this creature can't be blocked this turn.", "this creature can't be blocked
  this turn.", "this turn, creatures you control get +1/+1." and "creatures you control get +1/+1
  until the end of your next turn." all parse end to end and none did before; "until end of turn,
  creatures you control get +1/+1.", "creatures you control get +1/+1 until end of turn." and
  "target creature gains flying until end of turn." still parse. Corpus: 7670 -> 7690 cards,
  25393 -> 25420 abilities, frontier 1457932 -> 1460971.
- Iteration: 76

## D-070 · forbidding a state on a stack object is a rule modification, `StackObjectCantBeStateEffect`
- Why: "this spell can't be countered." is **86 abilities**, by a factor of sixteen the largest
  single wording in the `Cant` group (433 abilities) and one of the largest anywhere in the
  corpus. It had no node. It is not an object modification: nothing about the spell changes, the
  game is simply not allowed to counter it — the same shape as `CreatureCantDoAction`, which is
  why `ModifyRuleEffect` is the family and the variant is one line on a derived enum.
- What, all additive: `continuous_effect::modify_rules::stack_object_cant_be_state` with
  `StackObjectCantBeStateEffect { stack_obj: PassiveSpell, state: StackObjectState }`, one
  appended `NodeKind` variant, a `ModifyRuleEffect::StackObjectCantBeState` variant, and
  `rules/continuous_effect_kind/modify_rules_effects/stack_object_cant_be_state.rs` chained from
  its parent's `rules()`.
- The forbidden state is the **same `StackObjectState`** the condition "if that spell was
  countered" already tests for (`conditional/stack_object_has_state.rs` builds it), rather than a
  bespoke "can't be countered" node. One state node, two readings — the condition asks whether it
  happened, the rule modification forbids it from happening — and the family extends to "can't be
  copied" (3 abilities) the moment `CardState`/`StackObjectState` learn "copied", with no second
  effect node.
- No new `ParserNode`, for D-068's reason: the rule reduces straight to
  `ParserNode::ContinuousEffectKind`, which is already predicted everywhere a rule modification
  can appear.
- Keyed on `ParserNode::SpellPassive`, which is what "this spell" (self-referencing), "that spell"
  (previously mentioned) and "<specified spell>" all reduce to, so "spells you cast can't be
  countered." and "creature spells you control can't be countered." come from the same rule.
- Along the way: **`SpellSpecifier::Control` was unreachable.** The tree has had the variant all
  along and no rule built it, so "spells you control" did not reduce to a spell at all while
  "spells you cast" did — a spell on the stack has a controller as well as a caster and the two
  are different specifiers. One rule in `rules/object_specifiers/spell_specifiers.rs`, copied from
  the permanent side, and it is reachable. That is the third unreachable tree branch found by
  grepping for who *builds* a variant rather than who consumes it (see P-003, D-068).
- Evidence: "this spell can't be countered.", "spells you cast can't be countered.", "spells you
  control can't be countered." and "creature spells you control can't be countered." all parse end
  to end and none did before; "counter target spell." still parses. Corpus for this fix alone:
  7690 -> 7721 cards, 25420 -> 25517 abilities, frontier 1460971 -> 1466637.
- Iteration: 76

## D-071 · a forbidden deed is its own rule modification, `DeedCantHappenEffect`
- Why: `rules/continuous_effect_kind/modify_rules_effects.rs` keys every "can't" rule on
  `ParserNode::CreaturePassive`, so "this creature can't block." parsed and "target creature can't
  be blocked this turn." did not. A targeted creature is an *active* one. Measured on the `Cant`
  group after D-069: of the 183 abilities still failing on the `can't` token, **118 say "can't
  block" or "can't be blocked"**, and the subject is "target creature" or a variant of it in
  almost every one.
- Why not widen `CreatureCantDoAction`: it holds a `CreatureAction`, whose participants are all
  passive, and the quantifier families do not correspond -- "all" has no active form and "target"
  no passive one -- so lifting `CreatureActive` into `CreaturePassive` would make every active
  creature in the grammar ambiguous with a passive one. Sibling node, the D-062/066/067 answer.
- What, all additive: `continuous_effect::modify_rules::deed_cant_happen` with
  `DeedCantHappenEffect { deed: Box<ActiveFormDeed> }`, one appended `NodeKind` variant, a
  `ModifyRuleEffect::DeedCantHappen` variant, and
  `rules/continuous_effect_kind/modify_rules_effects/deed_cant_happen.rs` (two rules) chained from
  its parent's `rules()`.
- **It holds a whole `ActiveFormDeed`, not a restricted action.** `Deed<F>` is already generic
  over the quantifier form and already has `Blocks<Q>` and `BecomesBlocked<Q>`, so the active
  subject needed no new participant node at all: "target creature can't block" is
  `Deed::Blocks(BlocksActive)` and "target creature can't be blocked" is
  `Deed::BecomesBlocked(BecomesBlockedActive)` -- the passive voice names the attacker and leaves
  the blocker unsaid, which is exactly what `BecomesBlocked` was written for. Every other "can't"
  in the corpus ("can't attack", "can't draw more than one card", "can't cast noncreature spells")
  is a deed the vocabulary already knows, so each is one rule in this module and no new effect
  node. The deed is boxed because `Deed` is large and the enum would otherwise carry it inline.
- The old passive-subject rules are untouched, so "this creature can't block." keeps its
  `CreatureCantDoAction` tree. The two trees say the same thing about different quantifiers; that
  is the price of the sibling and it is the price every one of D-062, D-066, D-067 paid.
- Left out deliberately: "can't attack <player>", because `CreatureAttack<Q>` has no attacked
  player (that participant only exists on the event side, in `CreatureAttacksAction`), and the
  corpus wordings that want it ("creatures can't attack you unless their controller pays {2}")
  need the "unless" clause before the subject matters. Also left out: "can't block <creature>"
  and "can't be blocked except by <creature>", which are one more rule each on the same node.
- Evidence: "target creature can't block this turn.", "target creature can't be blocked this
  turn.", "{3}, {t}: target creature can't be blocked this turn.", "up to two target creatures
  can't block this turn." and "target creature you control can't be blocked this turn." all parse
  end to end and none did before; "this creature can't block." and "this creature can't be
  blocked." still parse. Corpus for this fix alone: 7721 -> 7806 cards, 25517 -> 25632 abilities,
  frontier 1466637 -> 1470523.
- Iteration: 76

## D-072 · a permanent naming itself with "this" has both voices
- Why: the `Deal` group's six shortest examples were all one of "this saga deals 4 damage to any
  target.", "{t}: this artifact deals 1 damage to any target." and "{t}: add {c}{c}. this land
  deals 2 damage to you." -- the self-reference, not the damage. "this creature deals 1 damage to
  you." and "this enchantment deals 2 damage to you." parsed; land, artifact, every enchantment
  subtype and the bare "permanent" did not, whatever the verb.
- What was actually missing, and it is not the self-reference: `rules/object/land.rs` and
  `rules/object/artifact.rs` have built `object::Land::SelfReferencing` /
  `object::Artifact::SelfReferencing` all along -- but only as a **`LandPassive` / `ArtifactPassive`**.
  `rules/object/creature/self_referencing.rs` and `rules/object/enchantment.rs` each have *two*
  rules over the same tokens, one per voice, and the two that work are exactly the two that do.
  The deed rules take `ParserNode::CardActive` as their subject, and the only path to it is
  `XActive` -> `PermanentActive` -> `CardActive`: all three lifts already exist, so a
  self-reference with no active voice can be described but can never act.
- So the rule is: **every permanent kind's self reference exists in both voices.** Four rules, no
  tree change, each in the module named after the node it produces -- the active twin of the
  existing passive rule in `land.rs`, `artifact.rs` and `enchantment.rs` (that last over
  `SpecifiedEnchantment`, which is how a Saga, an Aura or a Case names itself), plus *both* voices
  in `permanent.rs`, where the bare noun had neither and "sacrifice this permanent." died on it.
- Why over `Specified<X>` rather than the card type token: that is what the existing passive rules
  are keyed on, and it is what carries the subtypes. "this enchantment" already had both voices
  from the `CardType::Enchantment` rule two rules up; "this saga" needed the specified route.
- The reverse asymmetry is deliberate and stays: `rules/object/card.rs` gives "this card" the
  active voice over the **bare noun** only, because a kind that carries a noun of its own reaches
  an active card through its own family and that derivation keeps the kind-ness a self-referencing
  card throws away. These four rules are what makes that comment true.
- Evidence: "this land deals 1 damage to you.", "{t}: add {c}{c}. this land deals 2 damage to
  you.", "{t}: this artifact deals 1 damage to any target.", "this saga deals 4 damage to any
  target.", "this permanent deals 2 damage to you.", "sacrifice this permanent.", "destroy this
  permanent." and "exile this permanent." all parse end to end and none did before; "this creature
  deals 1 damage to you.", "this enchantment deals 2 damage to you." and "this creature can't
  block." still parse. Corpus for this fix alone: 7806 -> 7904 cards, 25632 -> 25873 abilities,
  frontier 1470523 -> 1482549.
- Iteration: 77

## Note on D-069, D-070 and D-071 · re-implemented in iteration 77
Iteration 76 was reverted by the gate for a protected-file change, which took its code but not its
notes: D-069, D-070 and D-071 were left documented and unimplemented. Iteration 77 re-implemented
all three from those entries. Everything the three entries say still holds, and the corpus deltas
they quote were reproduced exactly (7670 -> 7806 cards, 25393 -> 25632 abilities, frontier
1457932 -> 1470523). One detail the entries do not record, found while rewriting them: the two
rules D-069 rewires in `player_action/generate_continuous_effect.rs` bind the comma's span and
never use it, so the binding is `_comma_span` -- `rule!` rejects `..`, so a field you do not want
still has to be named.

## D-073 · setting an object's colors is one object modification, `ObjectSetColors`
- Why: the `Become` group (381 abilities) and the `Be` group (607) are the same construction told
  twice. `Become`'s shortest examples are "{u}: target creature becomes blue until end of turn.",
  "{2}: this creature becomes colorless until end of turn.", "{1}: this creature becomes all colors
  until end of turn." and "one or more target creatures become red until end of turn."; `Be`'s are
  "~ is colorless.", "~ is all colors." and "all creatures are black." Every one of them says the
  object's colors are now these, and nothing in the tree could say it.
- What was missing: an `ObjectMod` variant. `ObjectModsEffect { object: ActivePermanent,
  modifications }` is already the continuous effect over a named permanent -- it is what "creatures
  you control get +1/+1" and "all artifacts have shroud" build -- but `ObjectMod` had exactly two
  variants, power/toughness and gained abilities. Colors are a characteristic like the other two
  [CR 613.1d, layer 5], so this is a third variant, `SetColors(ObjectSetColors { colors })`,
  appended last so no exported node kind id moves. `ObjectSetColors` is the first node in the tree
  built with `#[derive(Node)]`'s *struct* path; the derive's output is exactly the hand-written
  shape ("object becomes colors:" then one labelled branch), so that path is no longer untested.
- Why one rule over four verbs rather than two constructions: "becomes blue" generates an effect
  and "is blue" states one, but the difference is already carried *above* this node -- a generated
  effect closes with a `ForwardDuration` in `player_action/generate_continuous_effect.rs` and a
  stated one becomes a static ability. So the rule deliberately does not consume the duration, and
  the shape is written once and generated for `is`/`are`/`becomes`/`become`. "until end of turn"
  and "until your next turn" come free from D-069.
- Keyed on `PermanentActive`, the subject every other rule in `rules/object_mods/` takes, for the
  reason `creature_has_ab.rs` records: the sentence is the same whatever the subject is a permanent
  of, and restricting it to a creature would lose "target permanent becomes white" and
  "all lands become black".
- Two things found on the way, both in `rules/token/custom_tokens.rs`: **"all colors" was the one
  color set with no rule at all** -- it lexes as `CountSpecifier::All` plus the bare noun
  `AmbiguousToken::Color`, written as one rule rather than as a five-color spelling of the list
  because the corpus never writes the five out -- and the two existing `Colors` lifts left the
  node's span at its default, which starts at character zero and would have made every span merged
  above it wrong. `Colors::with_span` (new, additive, feature-gated) is how they say where they
  were written.
- Left out deliberately, and they are the next two jobs in this group: "<land> becomes a swamp"
  (a land type, not a color), and "becomes red and gains haste" / "gains flying and becomes blue",
  which is a conjunction of two modifications over one subject and belongs to whatever rule
  combines them, not here.
- Evidence: "{u}: target creature becomes blue until end of turn.", "{2}: this creature becomes
  colorless until end of turn.", "{1}: this creature becomes all colors until end of turn.",
  "one or more target creatures become red until end of turn.", "{w}: target permanent becomes
  white until end of turn.", "all creatures are black.", "~ is colorless." and "~ is all colors."
  all parse end to end and none did before. Corpus for this fix alone: 7904 -> 7923 cards,
  25873 -> 25899 abilities, frontier 1482549 -> 1485713.
- Iteration: 78

## D-074 · a step spelled with a definite article has no owner, so it takes "any player"
- Why: "at the beginning of the end step, sacrifice this creature." is the shape ~12 cards use and
  it was in the `The` group, failing at `@20` on the article. "your <step>" and "each <step>"
  both parsed; only "the <step>" did not, and `rules/instant.rs` is where the other two live.
- The decision is what owner to give it. A `RecurrentInstant` carries a `PassivePlayerReference`
  and the text names no player, so the choice is between inventing "you" and reading the article
  as the distributive it is. It is the latter: the end step comes round once a turn whoever's turn
  it is, which is exactly what "the beginning of each <step>" already means, so the two rules build
  the same owner -- `SpecifiedPlayer` with an `Any` quantifier, now shared through one `any_player`
  helper. Its span is `empty_at_start()` on the article, the discipline for an elided node.
- What this does **not** fix, and it is the bigger half of the family: "at the beginning of the
  **next** end step" (517 occurrences, the commonest delayed-trigger wording in the corpus).
  That one builds an `IncomingInstant`, and **nothing in the compiled grammar consumes one** --
  the only consumer is `rules/imperative/generate_delayed_triggered_ab_rules.rs`, one of the 28
  modules missing from its parent's `mod` list, and it cannot be switched on as it stands: it
  builds `boseiju_tree::ability_tree::imperative::ImperativeKind`, and `ImperativeKind` is a
  `NodeKind` variant with no node type behind it. So the rule was written, found to be
  unreachable, and removed again, leaving a comment in `instant.rs` saying why. The node comes
  first; the two rules after it are one line each.
- Evidence: "at the beginning of the end step, sacrifice this creature." and "at the beginning of
  the upkeep, sacrifice this creature." parse end to end and neither did before; "at the beginning
  of your upkeep", "at the beginning of each end step" and "at the beginning of your next upkeep"
  are unchanged. Corpus for this fix alone: 7923 -> 7945 cards, 25899 -> 25926 abilities,
  frontier 1485713 -> 1487413.
- Iteration: 78

## D-075 · setting up a delayed trigger is a player action, `GenerateDelayedTriggeredAbility`
- Why: "at the beginning of the next end step" is the commonest delayed-trigger wording in the
  corpus (467 occurrences) and iteration 78 found it walled off twice over: the instant rule would
  have built an `IncomingInstant`, and **nothing in the compiled grammar consumed one**. The only
  consumer, `rules/imperative/generate_delayed_triggered_ab_rules.rs`, is one of the 28 modules
  missing from its parent's `mod` list, and switching it on was not enough -- it builds
  `imperative::ImperativeKind`, a `NodeKind` with no node type behind it.
- The decision is **not** to build `ImperativeKind`. The handover proposed it, but making
  `Imperative` hold a kind enum rather than its `action: PlayerAction` child is a structural change
  to a node eleven rules already destructure, which needs the user. It is also not necessary:
  "exile it at the beginning of the next end step." *does* something when it resolves -- it creates
  a delayed triggered ability [CR 603.7] -- and creating one is a thing a player does, so it is a
  `PlayerAction` like any other. That is additive: one new variant appended last, so no exported
  node kind id moves.
- So the node is `player_action::generate_delayed_triggered_ability::GenerateDelayedTriggeredAbility
  { ability: DelayedTriggerAbility }`, built with `#[derive(Node)]`'s struct path and placed beside
  its exact sibling `GenerateContinuousEffect`: same shape (a "generate X" action whose whole
  payload is the X), same trick of reusing the `...Imperative` `NodeKind` the enum already carries,
  so `node_kind.rs` is untouched. The stale `imperative/generate_delayed_trigger_ab_imperative.rs`
  is left where it is -- it was written against the `ImperativeKind` design this entry declines, so
  reviving it would have meant adopting that design's naming.
- Two rules, because the corpus writes the instant on either side of the deed:
  - prefix, `"at" <incoming instant> "," <spell ability>` -- the clause after the comma runs to the
    end of the sentence, so the effect is taken as a whole spell ability.
  - postfix, `<imperative> "at" <incoming instant>` -- this is the one that pays, four of the five
    commonest wordings use it. The deed side is **one imperative**, not a spell ability: the
    instant qualifies the clause it hangs off, not every sentence before it, and taking a spell
    ability there would let "destroy target creature. exile it at the beginning of the next end
    step." put both sentences inside the delayed trigger. The one imperative is lifted into the
    `SpellAbility` the node holds through the two nodes the grammar would have built anyway
    (`ImperativeList`, `Statement`).
- Both rules are keyed on the `IncomingInstant` *node*, so "your next upkeep" (which has had a rule
  since before iteration 78 and was unreachable for want of a consumer) now works too, and so will
  every incoming instant added later.
- Plus the instant itself: "the beginning of the next <step>", the sibling D-074 marked as missing
  in `instant.rs`. It reads the article exactly as D-074 does -- the next end step is whichever
  comes first, whoever's turn it falls in -- so it takes the same elided `any_player` owner through
  the same helper. What makes it incoming rather than recurrent is that it happens once.
- Evidence: "exile it at the beginning of the next end step.", "sacrifice it at the beginning of
  the next end step.", "destroy target creature at the beginning of the next end step.", "at the
  beginning of the next end step, return that creature to its owner's hand.", "at the beginning of
  the next end step, sacrifice it.", "exile it at the beginning of your next upkeep." and "at the
  beginning of your next upkeep, draw a card." all parse end to end and none did before; "at the
  beginning of your upkeep, draw a card." and "at the beginning of the end step, sacrifice this
  creature." are unchanged. Corpus: 7945 -> 7963 cards, 25926 -> 25948 abilities, frontier
  1487413 -> 1489550.
- What still blocks the rest of the family, and it is the next job: **"under its owner's control"**
  (324 occurrences, 585 for "under your control", 24 for "under their owner's control"). 55 of the
  467 "next end step" abilities are "return it to the battlefield under its owner's control at the
  beginning of the next end step.", which now reaches `@29` on `Under` instead of `@9` on `At`.
- Iteration: 79

## D-076 · who a moved card ends up under is a fourth participant of `MoveCard`
- Why: "under <player>'s control" is written 933 times in the corpus (324 "its owner's", 585
  "your", 24 "their owner's"), and 244 of those are "to the battlefield under its owner's control"
  with another ~64 "to the battlefield under your control". It is also what was left of the
  delayed-trigger family D-075 opened: "return it to the battlefield under its owner's control at
  the beginning of the next end step." moved from failing at `@9` on `At` to failing at `@29` on
  `Under`, which is 55 abilities on its own.
- The decision is **where the clause attaches**. Grammatically it hangs off the destination, and
  making `TheBattlefield` carry an owner would have been the smaller change -- every rule that
  takes a destination zone would get it for free. But the battlefield is one shared zone; "under
  your control" says who controls the *object* after it moves [CR 110.2], not which zone it went
  to, and a zone-with-an-owner would be read as a falsehood by every consumer that walks the tree.
  So it is a fourth child on `MoveCard`, `controller: Option<ActivePlayerReference>`, appended last
  so the existing three keep their order.
- `Option`, not a required participant, because the text usually leaves it out and because only a
  move *onto the battlefield* has a controller to name at all -- a card returned to a hand or a
  library does not. `None` means "the text did not say", and it displays as
  "under the control of: none", the shape `TriggeredAbility::condition` already uses for an absent
  optional child.
- `ActivePlayerReference`, matching `zone::OwnedZone::owner`: "its owner's hand" and "its owner's
  control" are the same player phrase in the same sentence, so they reduce through the same
  `PlayerActive` family.
- Two rules, both written **over the finished deed** rather than inside each of the three rules
  that build one, so that every spelling of the move takes the clause for free and a later
  spelling gets it without a fourth copy: `<deed> "under" <player active> "'s" "control"` covers
  "its owner's" and "that player's", and `<deed> "under" "your" "control"` is the possessive
  pronoun, which the lexer emits with no apostrophe to match. A deed that already has a controller
  would simply be overwritten; the corpus never writes two.
- Left out: "under **their** owner's control" (24 occurrences). `PlayerActive` has no rule for
  "their owner" -- "return it to their owner's hand." fails at `Owner` too -- so that is a gap in
  `rules/player.rs`, not here, and fixing it fixes both at once.
- Evidence: "return it to the battlefield under its owner's control.", "return it to the
  battlefield under your control.", "exile target creature, then return it to the battlefield under
  its owner's control." and "return it to the battlefield under its owner's control at the
  beginning of the next end step." all parse end to end and none did before; "return it to its
  owner's hand.", "exile target creature.", "return target creature card from your graveyard to
  your hand." and "return target creature to its owner's hand." are unchanged. Corpus for this fix
  alone: 7963 -> 7977 cards, 25948 -> 25964 abilities, frontier 1489550 -> 1490838.
- Iteration: 79

## D-077 · "put <card> onto <zone>" is a move with an unsaid source zone
- Why: "onto the battlefield" is written 1476 times in the corpus ("put it onto the battlefield"
  alone is 465, "from your hand onto the battlefield" 177), and the grammar only knew "return ...
  **to** <zone>". Both verbs build the same deed; "onto" is simply how a card written as a *card*
  rather than as a permanent gets to the battlefield.
- The decision is what to put in `from`, which `MoveCard` requires. "put it onto the battlefield."
  does not say where "it" is -- library, hand or graveyard, depending on the sentence before it --
  so the honest answer is `ZoneReference::Anywhere`, the reference that already means "the text did
  not say", with an empty span at the verb the way an elided node is located. Inventing a library
  there would be a guess the text does not support, and the `from` of the sibling "return
  <permanent> to <zone>" rule is only `TheBattlefield` because a *permanent* is on the battlefield
  by definition.
- Two rules, mirroring the two "return" rules exactly: `"put" <card> "onto" <zone>` and `"put"
  <card> "from" <zone> "onto" <zone>`. The cross spellings ("return ... onto", "put ... to") are
  not in the corpus and are not written.
- Evidence: "put it onto the battlefield.", "put target creature card from your graveyard onto the
  battlefield." and "put it onto the battlefield under your control." (which needs D-076 as well)
  parse end to end and none did before; "put a +1/+1 counter on target creature." is unchanged, so
  the `Put` keyword's other use is untouched. Corpus for this fix alone: 7977 -> 7979 cards,
  25964 -> 25969 abilities, frontier 1490838 -> 1492371 -- few cards, because what the 465 "put it
  onto the battlefield" abilities mostly sit behind is "search your library for a basic land card,
  ... , then shuffle.", which still fails at `Basic`.
- Iteration: 79

## D-078 · "into" is the same move as "onto", so the two rules are generated over both
- Why: "into your hand" is written 1426 times ("put it into your hand" 693), and it is D-077's deed
  with a different destination -- the preposition follows the zone, not the action. So rather than
  a third and fourth copy of the rule, D-077's two rules are now generated over
  `[Onto, Into]`, the way `rules/zone.rs` generates over zones.
- "to" stays out of that list: it is the preposition "return" takes, and the two rules at the top
  of the module already carry it. Adding it here would give "return it to the battlefield" a second
  derivation for no new wording.
- Evidence: "put it into your hand." and "put target card from your graveyard into your hand."
  parse end to end and neither did before; D-077's four wordings and "put a +1/+1 counter on target
  creature." are unchanged. Corpus for this fix alone: no card or ability completed (7979 / 25969
  unchanged) but frontier 1492371 -> 1493815, i.e. ~1400 abilities now get further into the
  sentence. What they hit next is the clause after it -- "then shuffle." (1179 occurrences) and
  "reveal it" -- not the move.
- Iteration: 79

## D-079 · A supertype word is an object specifier, not a noun
- Why: "basic", "legendary", "snow", "world" and "token" lex as `Token::Supertype` and the grammar
  had no reading for any of them. "destroy target legendary creature." died on "legendary" with the
  deed still open, "destroy target snow land." on "snow", and every "search your library for a
  **basic** land card" -- the sentence the corpus writes most -- died at the same word, which is
  why the `Basic`/`Legendary`/`Snow` groups all looked like three different problems.
- A supertype is written before the card types on a type line [CR 205.4a] and Oracle text keeps
  that order when it refers to an object, so a supertype word only ever restricts the noun that
  follows it -- it is never the noun. That is exactly `TypeSpecifier`'s shape, so the fix is its
  twin: a new common `SupertypeSpecifier` node (new `NodeKind`, additive), a new `Supertype`
  variant on the five specifier enums that already carry `Type` (artifact, creature, enchantment,
  land, permanent), and a `supertype_specifiers` rule module wired the same two ways
  `type_specifiers` is -- one rule per supertype making the specifier, then one lift per family.
  Placement needs no rule: the families' existing "<specifiers> <kind>" rules already put a
  specifier exactly where English puts the supertype word.
- Generated over **every** supertype, including `Token`, for the reason `type_specifiers` is
  generated over every card type: the id a rule is keyed on is the id of the value in the token, so
  a list is the only way to write "any supertype", and singling some out would be a judgement the
  text does not support. "token creature" is a real reference, and `Token` as a *noun*
  ("... creature token") is unaffected -- a specifier only ever precedes its kind.
- Card, spell and planeswalker are left out, for `type_specifiers`' reason: "basic land card" picks
  the specifier up transitively through `CardKind::Permanent` over the `SpecifiedLand` these rules
  build, so a lift there would give the same span a second, differently-shaped derivation for no
  new wording.
- Evidence: "search your library for a basic land card.", "destroy target legendary creature.",
  "destroy target snow land.", "destroy target legendary permanent.", "destroy target snow
  permanent." and "destroy target legendary artifact." all parse end to end and none did before;
  "create a 2/2 white Spirit creature token.", "destroy target nonbasic land.", "destroy target
  nonlegendary creature." and "destroy target artifact creature." are unchanged. Corpus:
  7979 -> 8031 cards (+52), 25969 -> 26073 abilities (+104), frontier +17228.
- Iteration: 80

## D-080 · A status word before a noun is an object specifier
- Why: "tapped" and "untapped" lex as `Token::CardState` and the grammar had no reading for either
  word in front of a noun. "destroy target tapped creature." died on "tapped" with the deed still
  open, and so did "untap target tapped artifact.", "other tapped creatures you control have
  indestructible." and "return target tapped creature to its owner's hand." -- the whole `Tapped`
  group, which is one of the larger ones in the list and almost entirely this one construction.
- Tapped and untapped are a permanent's *status* [CR 110.5], not one of its characteristics
  [CR 109.3], so this is not a `CharacteristicSpecifier`; and the word is written before the noun
  it restricts, never as the noun. That is exactly `TypeSpecifier`'s and D-079's
  `SupertypeSpecifier`'s shape, so the fix is their twin: a new common `StateSpecifier` node (new
  `NodeKind`, additive), a new `State` variant on the five specifier enums that already carry
  `Supertype` (artifact, creature, enchantment, land, permanent), and a `state_specifiers` rule
  module wired the same two ways -- one rule per status word making the specifier, then one lift
  per family. Placement needs no rule: the families' existing "<specifiers> <kind>" rules already
  put a specifier where English puts the word.
- `StateSpecifier` holds a `PermanentState`, the node the existing "enters tapped" replacement
  effect already builds, so the two spellings of the same status produce the same subtree. It has
  to be **boxed**: `PermanentState::Targeted` holds a spell reference, which reaches back to a
  specifier through the object it specifies, and without the box `boseiju_tree` fails to compile
  with a layout cycle.
- Only the two status words every permanent has are generated here, unlike D-079 which is
  generated over every supertype. The reason for the difference is that `Supertype` is a closed
  `mtg_data` list whose every member is a type-line word, while `CardState` is 47 variants of very
  different things -- "countered", "the gift was promised", "most recently cast" -- most of which
  are never written in front of a noun and several of which already have their own grammar. So the
  honest generalisation here is "the states a permanent's status can be", which is two.
  "attacking" and "blocking" are the same construction but states only a *creature* can be in, so
  they are a creature-family specifier rather than a common one; they are not in this entry.
  The card and spell families are left out for D-079's reason: "tapped <card type> card" reaches
  this specifier transitively through `CardKind::Permanent`, and a lift there would give the same
  span a second, differently-shaped derivation for no new wording.
- The word also appears *after* the noun -- "enters tapped", "put it onto the battlefield tapped"
  -- and that is a different construction: a status the object takes on, not one it is required to
  already be in. `replacement_effect/etb_replacement.rs` covers the first; the second is still
  open, and is the rest of the `Tapped` group.
- Evidence: "destroy target tapped creature.", "untap target tapped artifact.", "destroy target
  untapped land.", "other tapped creatures you control have indestructible.", "return target tapped
  creature to its owner's hand.", "destroy target tapped permanent." and "~ deals 5 damage to
  target tapped creature." all parse end to end and none did before; "destroy target creature." and
  "tap target creature." are unchanged. Corpus: 8127 -> 8177 cards (+50), 26224 -> 26299 abilities
  (+75), frontier +4330.
- Iteration: 81

## D-081 · "attacking" and "blocking" are creature-only state specifiers
- Why: D-080's construction, for the two words a creature's combat state is written with. "exile
  target attacking creature." died on "attacking", "destroy target blocking creature." on
  "blocking", and "attacking creatures get +2/+0 until end of turn." on the very first word -- the
  whole `Attacking` group, 333 abilities, and the `Blocking` one behind it.
- Separate from `StateSpecifier` because only a creature can be attacking or blocking
  [CR 506.3, CR 509.1], so the specifier has no reading on an artifact, a land or a bare permanent.
  That is a new `CreatureStateSpecifier` node holding the `CreatureState` the "<creature> is
  attacking" condition rule already builds (new `NodeKind`, additive), a new `CombatState` variant
  on `CreatureSpecifier`, and one lift into the creature family only -- the same two layers as
  D-080, in the same rule module, because it is the same construction.
- `CreatureState::Equipped` is left out of the generated list. "equipped creature" is the creature
  an Equipment is attached to and `AttachedCreature` already parses it end to end, so a specifier
  reading of the word would only give that span a second, differently-shaped derivation.
- "destroy target attacking **or** blocking creature." parses with no extra rule: `Specifiers`'
  existing or-list combines two creature specifiers, so the one lift buys the one-among wording
  too. The postfix form, "each creature attacking you", is a different construction -- the state
  takes an object -- and is untouched.
- Evidence: "exile target attacking creature.", "destroy target attacking or blocking creature.",
  "destroy target blocking creature.", "attacking creatures get +2/+0 until end of turn.",
  "attacking creatures you control have double strike.", "~ deals 1 damage to each attacking
  creature.", "put a -1/-1 counter on each attacking creature." and "exile x target attacking
  creatures." all parse end to end and none did before; "equipped creature gets +2/+0.", "destroy
  target creature." and D-080's "destroy target tapped creature." are unchanged. Corpus for this
  fix alone: 8177 -> 8345 cards (+168), 26299 -> 26521 abilities (+222), frontier +13381.
- Iteration: 81

## D-082 · A status word after a move says what status the moved object has
- Why: the other half of D-080's word. "put it onto the battlefield **tapped**" is written 412
  times and is the last missing piece of "search your library for a basic land card, put it onto
  the battlefield tapped, then shuffle." -- the single sentence the corpus writes most, which
  D-077, D-079, iteration 80's shuffle deed and this entry between them now parse end to end.
- This is **not** D-080's specifier. Before the noun the word restricts which objects the sentence
  is about ("destroy target tapped creature" only hits creatures already tapped); after the move it
  says what the object's status becomes. Same word, opposite direction, so it is a participant of
  the move, not of the object -- which is the shape `MoveCard::controller` already has from D-076.
  So: a new `state: Option<Box<PermanentState>>` child on `MoveCard` (additive, 5 children of 12),
  and one rule per status word over the *finished deed*, `<active move card deed> <status word>` ->
  the same deed with `state` filled in. Written over the finished deed for D-076's reason: every
  spelling of the move -- "put <card> onto <zone>", "return <permanent> to <zone>", "put <card>
  from <zone> into <zone>", "exile <permanent>" -- takes the clause for free, and `..deed.clone()`
  keeps the rest.
- `None` means "the text did not say", not "untapped". A permanent entering the battlefield is
  untapped by default [CR 110.5a], so the default and the explicit word mean the same thing on the
  battlefield -- but they do not on a move to another zone, where a card has no status at all, and
  reading `None` as a statement about status would make every "return it to its owner's hand." say
  something the text does not.
- Boxed for D-080's reason: `PermanentState::Targeted` holds a spell reference, which can reach
  back to a deed through the object it targets.
- Generated over tapped and untapped, the two a permanent's status can be, not over every
  `CardState`. "tapped and attacking" is the same slot and is still unparsed: it needs a conjoined
  state, and `PermanentState` has no and-list.
- Evidence: "put it onto the battlefield tapped.", "return it to the battlefield tapped.", "put
  target creature card from your graveyard onto the battlefield tapped." and "search your library
  for a basic land card, put it onto the battlefield tapped, then shuffle." all parse end to end
  and none did before; "put it onto the battlefield.", "put it onto the battlefield under your
  control.", "return it to its owner's hand." and "search your library for a land card, put it onto
  the battlefield, then shuffle." are unchanged. Corpus for this fix alone: 8345 -> 8414 cards
  (+69), 26521 -> 26613 abilities (+92), frontier +3072.
- Iteration: 81

## D-083 · The plural possessive marker is a token, not part of the noun
- Why: "return <objects> to their owners' hands" is written 106 times, "under their owners'
  control" 26, "during their controllers' untap step" 26, "of their owners' libraries" 9 -- 193
  occurrences of a possessive the grammar could not see, because `PlayerSpecifier` spelled
  `"owners'"` and `"controllers'"` as literals of its own. Fused that way the phrase lexes as
  `Their` `Owner` `Hand`, with no `ApostropheS` between the player and the zone, so the
  "<player>'s <zone>" zone rule could never match it.
- These two were the **only** fused plural possessives in the whole lexer: every other plural
  noun ("opponents", "players", "creatures") relies on `'` lexing separately as
  `AmbiguousToken::ApostropheS`, which `ambiguous_tokens.rs` has matched all along. So dropping
  the two literals is a consistency fix, not a vocabulary loss -- "owners'" now lexes as
  `Owner` + `ApostropheS`, which is byte for byte the shape "owner's" already had.
- Nothing regressed because nothing parsed: every corpus occurrence of the fused form is
  preceded by "their" or "its", and neither had a reading.
- Paired with it, two rules in `rules/player.rs`: `Their` + `Owner` and `Their` + `Controller`
  are the plural counterparts of the "its owner" / "its controller" rules next to them, building
  `PlayerReference::ObjectOwner` / `ObjectController` over a `PreviouslyMentionned` object. Only
  an object has an owner or a controller, so "their" in this position can never be the player
  anaphor the zone rules read it as, and the two readings do not compete.
- Evidence: "return it to their owner's hand.", "return two target creatures to their owners'
  hands.", "return all nonland permanents to their owners' hands." and "return it to the
  battlefield under their owner's control." all parse end to end and none did before; "return it
  to its owner's hand." and "return target creature to its owner's hand." are unchanged. Corpus
  for this fix alone: 8414 -> 8441 cards (+27), 26613 -> 26651 abilities (+38), frontier +1108.
- Iteration: 82

## D-084 · "them" is the plural of "it" and reduces to the same anaphor
- Why: `EnglishPronoun::Them` had no rule anywhere in the grammar, so every sentence that picks
  objects out once and then acts on them again died on the pronoun -- "search your library for up
  to two basic land cards, put them onto the battlefield tapped, then shuffle.", "create three
  2/2 white knight creature tokens. exile them at the beginning of the next end step.", "reveal
  them, put them into your hand", "put a +1/+1 counter on them".
- `PreviouslyMentionned`, the node "it" already reduces to, is the right node for it: the anaphor
  **names no antecedent**, so it states no count of its own either. The count belongs to the
  antecedent -- "up to two basic land cards" -- which the preceding deed already carries in the
  same tree. A `plural` flag on the anaphor would be the only place the tree states a count
  twice, and it would state it without saying what it counts.
- So: one rule per object family that already has an "it" rule -- card, permanent, creature
  (active and passive), land, artifact, enchantment -- each the "it" rule with `Them` in place of
  `It`. No tree change at all.
- "them" also reads as a **player**, as in "target opponent may have ~ deal 4 damage to them".
  That is the player `PlayerReference::Them` already stands for -- the node the possessive
  "their" builds in the zone rules -- so the player reading is one more rule in `rules/player.rs`
  producing it, and `DamageReceiver::Player` carries it into the damage slot. The two readings
  overlap on the same token and are a genuine ambiguity of the word, not of the grammar.
- `damage_receiver.rs` deliberately gets no rule of its own: its "it" rule builds
  `DamageReceiver::PreviouslyMentionned`, an *object* receiver, and the plural object readings
  already reach that slot through the permanent and creature lifts.
- Evidence: the five wordings above, plus "return them to their owners' hands.", "destroy them."
  and "whenever ~ become untapped, put a +1/+1 counter on them." all parse end to end and none
  did before; "return it to its owner's hand." is unchanged. Corpus for this fix alone: 8441 ->
  8477 cards (+36), 26651 -> 26698 abilities (+47), frontier +2984.
- Iteration: 82

## D-085 · An anaphoric player reads both active and passive
- Why: the `Pay` group's head, "counter target spell unless its controller pays {2}." and the 400
  abilities written like it, failed on the verb even though "sacrifice this creature unless you
  pay {2}." parsed. The reason is not the payment and not the conditional, both of which work:
  `rules/deed/pay_mana.rs` takes a **passive** payer by design (a payment names its payer with a
  bare noun phrase, never a targeted one), and "its controller" only had an *active* rule.
- The active/passive split is about the quantifier a player phrase was counted with -- "target
  player" against "a player" -- and `PlayerReference<Q>` carries the quantifier only in its
  `SpecifiedPlayer` variant. `You`, `Them`, `ObjectOwner` and `ObjectController` hold no
  quantifier at all, so neither reading is more natural than the other for them, and "you" has
  had both rules side by side all along.
- So the five anaphors get their passive counterpart: "its owner", "its controller", "their
  owner", "their controller" (D-083) and "them" (D-084). Each is its active sibling with the
  parser node swapped, which is exactly the shape the two "you" rules already have.
- No tree change: the same `PlayerReference` value sits in both nodes, which is what the
  quantifier parameter is for.
- Still missing next door, and deliberately not fixed here: "unless its controller pays 2 life"
  (19 occurrences). `boseiju_tree::ability_tree::deed::pay_life::PayLife` exists but has no
  `player` child and no parser node, so a payer-ful life payment needs a tree change for a group
  a thirtieth the size of the mana one.
- Evidence: "counter target spell unless its controller pays {2}.", "{u}: tap target creature
  unless its controller pays {1}.", "exile target attacking creature unless its controller pays
  {x}." and "counter target spell unless its controller pays {1}. scry 1." all parse end to end
  and none did before; "sacrifice this creature unless you pay {2}." and "return it to its
  owner's hand." are unchanged. Corpus for this fix alone: 8477 -> 8518 cards (+41), 26698 ->
  26752 abilities (+54), frontier +1600.
- Iteration: 82

## D-086 · "those <noun>" is the same anaphor as "that <noun>"
- Why: `EnglishDemonstrative::Those` had no rule anywhere, while "that permanent", "that land"
  and "that creature" all had one. "those cards" is written 382 times, "those creatures" 212,
  "those tokens" 68, "those permanents" 32, "those spells" 30 -- the whole `Those` group, whose
  head is "tap up to two target creatures. those creatures don't untap during their controller's
  next untap step."
- A demonstrative names no count, exactly as the "that" rules' own comments already say about the
  singular, so the plural says no more about how many than the singular does: the count belongs
  to the antecedent, which the sentence that introduced it already carries. So "those" reduces to
  the same `PreviouslyMentionned` node, read both ways the "that" rules are read (active, for a
  clause acting on the objects, and passive, for one only describing them). This is D-084's
  argument about "them" applied to the demonstrative.
- Done for **permanent, land and creature** only. The pattern is mechanical and the remaining
  families -- `object/artifact.rs`, `object/spell.rs` ("those spells") and `object/card.rs`
  ("those cards", 382 occurrences and the largest of the lot) -- want the same two rules each.
  `card.rs` is the odd one: it has **no "that card" rule either**, only "this card", so "exile
  that card." fails on the noun too and that family needs the singular and the plural together.
- Evidence: "destroy those permanents.", "destroy those lands." and "destroy those creatures."
  all parse end to end and none did before; "destroy that permanent.", "destroy that land." and
  "destroy that creature." are unchanged. Corpus for this fix alone: 8518 -> 8525 cards (+7),
  26752 -> 26764 abilities (+12), frontier +877.
- Iteration: 82

## D-087 · The card family gets the demonstrative anaphor the permanents already had
- Why: D-086 left three families without "those <noun>" -- artifact, spell and card -- and the
  last of them, `object/card.rs`, had **no demonstrative anaphor at all**, singular or plural.
  Its only demonstrative rule was "this card", which is the *self* reference
  (`Card::SelfReferencing`), so "exile that card" and "put those cards into your graveyard" had
  nothing to reduce the card phrase with and died on the noun. "that card" and "those cards" are
  written thousands of times between them and `Card` was the largest group in the list.
- The card anaphor is the same node the other families' is, `Card::PreviouslyMentionned`, and
  the same four readings: "that" and "those" each reduce to it, active and passive. Written
  against the bare `GameTerm::Card` noun rather than against a whole `SpecifiedCard`, for the
  reason the "this card" active rule next to it already gives and the reason land.rs and
  artifact.rs give for their "that" rules: the counted wordings ("target card", "two cards") go
  through the quantifier rules, and an anaphor names no count. The plural says no more about how
  many than the singular does -- the count belongs to the antecedent -- which is D-086's argument.
- `object/artifact.rs` and `object/spell.rs` got D-086's two-rule `those_anaphor_rules()` helper
  verbatim, which closes D-086: every object family that has a "that <noun>" rule now has the
  "those <noun>" sibling.
- Evidence: "destroy those artifacts.", "counter those spells.", "put those cards into your
  graveyard.", "put that card into your hand." and "reveal those cards." all parse end to end
  and none did before. "exile that card." still fails, on the dot, but so does "exile this card."
  -- that is a missing *deed*, not a missing reference. Corpus: 8525 -> 8582 cards (+57),
  26764 -> 26839 abilities (+75), frontier +4746.
- Iteration: 83

## D-088 · Instant and sorcery are object kinds, with a node of their own
- Why: `CardKind` and `SpellKind` had three variants each -- `OneAmong`, `Permanent(SpecifiedPermanent)`
  and the bare noun -- and reached every *permanent* type through `Permanent`: "creature" builds a
  specified creature, which lifts to a specified permanent, which lifts to the kind. The two
  **non** permanent types [CR 205.2a] have no permanent family to lift through, so "instant" and
  "sorcery" had no rule anywhere and lexed into a dead end. "return target **sorcery card** from
  your graveyard to your hand." failed on the noun while the same sentence with "creature card",
  "land card", "artifact card", "enchantment card" or "planeswalker card" parsed end to end.
  The wording is written **445 times as "instant or sorcery spell"**, 213 as "instant or sorcery
  card", 357 as "sorcery card" and 40 as "instant card".
- Added node: `object::kind::NonPermanentKind`, a struct holding the raw
  `boseiju_lexer::terminal::CardType` token (which already implements `Node`), plus
  `NodeKind::NonPermanentKind`. It holds the token rather than a specified object because there
  is nothing else to say about "instant" than that it is "instant": a card that is never on the
  battlefield has no permanent characteristics to specify, and the specifiers a sentence does
  write ("from your graveyard") attach one level up, at `SpecifiedCard`/`SpecifiedSpell`.
- Added variants: `CardKind::NonPermanent(NonPermanentKind)` and
  `SpellKind::NonPermanent(NonPermanentKind)`. Both enums need it because the same two words name
  a card in a graveyard and a spell on the stack.
- Two generated rules per enum, over a shared `non_permanent_card_types()` list in
  `rules/object_kind.rs`, written the way `rules/zone.rs` generates over its zones. Nothing else
  was needed: "<kind> card" / "<kind> spell" and "<kind> or <kind>" are rules that already exist,
  so "instant or sorcery card" and "instant or sorcery spell" fall out for free.
- Deliberately only Instant and Sorcery, not every type `mtg_data::CardType` lists. The other
  non-battlefield types (Plane, Scheme, Conspiracy, …) are not written as object kinds in the
  corpus, and widening the list would add rules nothing reaches.
- Evidence: "counter target instant spell.", "counter target instant or sorcery spell.",
  "whenever you cast an instant or sorcery spell, draw a card.", "return target sorcery card from
  your graveyard to your hand." and "return target instant or sorcery card from your graveyard to
  your hand." all parse end to end and none did before. Corpus for this fix alone: 8582 -> 8646
  cards (+64), 26839 -> 26925 abilities (+86), frontier +6582.
- Iteration: 83

## D-089 · "with mana value <n>" is a specifier of every object family, not just cards
- Why: `CardManaValueSpecifier` lives in the shared `specifiers/common_specifier/` bucket, but the
  only rule that built one produced a `CardSpecifier`, and `CardSpecifier` is the only specifier
  enum that could hold it. So "return target **card** with mana value 3 from your graveyard to
  your hand." parsed while "destroy target **creature** with mana value 3." did not -- the parse
  reached the end of the sentence having read "creature with mana value 3" as a *card* phrase,
  and then had no deed that destroys a card. The identical sentence with the one characteristic
  the creature family does carry, "destroy target creature with **power** 3 or less.", parsed end
  to end, which is what pinned the gap to the specifier enums rather than to the deeds.
  Occurrences of "<noun> with mana value" in the corpus: card 409 (already worked), spell 128,
  creature 65, permanent 35, artifact 16, enchantment 10, planeswalker 7, land 0.
- Added variants, all wrapping the existing shared `CardManaValueSpecifier`:
  `CreatureCharacteristicSpecifier::ManaValue`, `SpellSpecifier::ManaValue`,
  `PermanentSpecifier::ManaValue`, `ArtifactSpecifier::ManaValue`,
  `EnchantmentSpecifier::ManaValue`. No new node type and no new `NodeKind`: a permanent keeps
  the mana value its card printed [CR 202.3] and a spell has the mana value of the card it was
  cast from, so there is one game concept here and it already had a node.
- Why creature goes through a layer and the others do not: `CreatureSpecifier` (like
  `CardSpecifier`) already had a `WithCharacteristic(<Family>CharacteristicSpecifier)` grouping
  variant, because those two families carry more than one characteristic (power, keyword
  ability). The other four carry exactly one, so they get a direct `ManaValue(...)` variant
  rather than a new one-variant enum each. Add the grouping layer to a family when it gains its
  second characteristic, not before.
- Deliberately not `LandSpecifier` and not `PlaneswalkerSpecifier`. "land with mana value" is
  written zero times in the corpus. The planeswalker family is a separate problem: no rule
  anywhere produces a bare `ParserNode::PlaneswalkerSpecifier`, so the whole
  `PlaneswalkerSpecifiers` path is unreachable and a variant added there would be dead. That is
  worth a look on its own; a mana value variant is not the way in.
- Five rules, one per family, each a copy of the `card_specifiers.rs` one written with `rule!`,
  each in its family's `object_specifiers/*_specifiers.rs` module under a
  `characteristic_specifiers` list (new in four of them, registered in the flatten list).
- Evidence: "destroy target creature with mana value 3.", "destroy all creatures with mana value
  3 or less.", "exile target permanent with mana value 3 or less.", "destroy target artifact with
  mana value 3.", "destroy each artifact with mana value x or less.", "counter target spell with
  mana value 2 or less." and "destroy target enchantment with mana value 2." all parse end to end
  and none did before. Corpus for this fix alone: 8652 -> 8706 cards (+54), 26933 -> 27006
  abilities (+73), frontier +3359.
- Iteration: 84

## D-090 · "a graveyard" is a zone reference whose owner the text does not name
- Why: `ZoneReference` had four variants -- `TheBattlefield`, `Exile`, `Anywhere` and
  `OwnedZone { zone, owner }` -- and the only rules that built an `OwnedZone` all required a
  possessive: "your graveyard", "their hand", "<player>'s library". A graveyard written without
  whose it is had no rule, so "exile target card from **a graveyard**." stopped on the zone noun
  while the same sentence with "your graveyard" parsed end to end. The `Graveyard` error group is
  almost entirely this one wording: eight of the twelve shortest abilities in it are "exile
  target card from a graveyard." with a different activation cost in front. Occurrences in the
  corpus: "from a graveyard" 268, "into a graveyard" 265, "in a graveyard" 29.
- Added node: `zone::AnyOwnerZone`, a struct holding the raw `terminal::OwnableZone` token and
  nothing else, plus `NodeKind::ZoneReferenceAnyOwnerZone`. It is not an `OwnedZone` with the
  owner left out: "a graveyard" picks one graveyard out of all of them and leaves the choice to
  the rules [CR 400.2], which is a different statement from "that player's graveyard", and
  making `OwnedZone::owner` an `Option` would be a structural change to a node other rules read.
  It is not `Anywhere` either -- that one means "the text named no zone at all", as in the
  implicit source of "put it onto the battlefield" -- because here the text does name the zone.
- Added variant: `ZoneReference::AnyOwnerZone(AnyOwnerZone)`, **appended last** so that no
  existing zone reference id moves, the way `PlayerReference::Them` was appended.
- Two rules per ownable zone in `rules/zone.rs`, generated over the same three-zone list the
  possessive rules use: "a <zone>" and "any <zone>". Nothing else was needed -- every deed that
  already takes a `ZoneReference` takes this one too, so "exile target card from a graveyard.",
  "return target creature card from a graveyard to your hand." and "put target creature card from
  a graveyard onto the battlefield." all fell out of the same two rules.
- Deliberately not the bare plural. The lexer folds "graveyards" onto the singular
  `OwnableZone::Graveyard` token, so "from graveyards" and "from all graveyards" (28 and 18
  occurrences) would need a bare-noun rule, and a bare `<zone>` -> `ZoneReference` rule would
  also match the noun inside every possessive phrase. That is a quantified zone reference, which
  is a wider question than this fix: all graveyards at once is not the same reference as one of
  them.
- Evidence: the six wordings above plus "exile target card from any graveyard." all parse end to
  end and none did before. Corpus for this fix alone: 8712 -> 8754 cards (+42), 27032 -> 27107
  abilities (+75), frontier +4834.
- Iteration: 84

## D-091 · an additional cost to cast is a cost modification carrying a whole `Cost`
- Why: `CostModification` had three variants -- `More`, `Less` and `Set` -- and all three hold a
  `ManaCost`. So the only cost modification the tree could express was a change to the amount of
  mana paid. "As an additional cost to cast this spell, discard a card." is a cost modification
  too [CR 601.2b], but the cost it adds is not mana: it is "discard a card", "sacrifice a
  creature", "pay X life", and the group was 320 abilities with one dominant wording -- 351 of
  the 358 "as an additional cost to" occurrences in the corpus are the exact prefix "as an
  additional cost to cast this spell,".
- Added node: `CostModificationAdditionalCost`, a struct holding one child, a
  `ability_tree::cost::Cost`, plus `NodeKind::CostModificationAdditionalCost` appended last in
  the "appended last" block so that no existing node kind id moves. `Cost` is the right child and
  not a new cost-like node: it already is "a list of `AtomicCost`" covering discard, sacrifice,
  pay life, pay mana, tap, untap and remove counters, which is exactly the vocabulary additional
  costs are written in, and every one of those wordings already reduces to a `Cost` because an
  activated ability's cost is the same phrase ("sacrifice a creature: draw two cards." parses, and
  so does "sacrifice a creature" after the comma).
- Added variant: `CostModification::AdditionalCost(CostModificationAdditionalCost)`, appended
  last after `Set`.
- Not a new `ContinuousEffectKind` and not a new static-ability shape: the enclosing
  `CostModificationEffect { applies_to: PassiveSpell, modification }` already says "this
  modification applies to that spell", and "this spell" is a `SpellPassive` the rules already
  build (which is why "this spell costs {1} less to cast." parses). So the one new rule produces
  a `CostModificationEffect` and everything above it -- continuous effect, static ability, the
  closing dot -- was already there.
- One rule, in `rules/cost_modifications.rs`, written with `rule!`:
  `"as" "an" "additional" <cost property> "to" "cast" <spell passive> "," <cost>`. Keeping it as
  one rule rather than a bare `<cost>` -> `CostModification::AdditionalCost` lift is deliberate:
  a one-element lift would make every cost anywhere in any ability a candidate cost modification.
- Because the spell is a `SpellPassive` and not a hardcoded "this spell", the seven
  "as an additional cost to cast <kind> spells, ..." printings (Aether Flash-style enchantments)
  go through the same rule.
- Evidence: "as an additional cost to cast this spell, discard a card. / sacrifice a creature. /
  pay x life. / discard x cards. / sacrifice an artifact. / sacrifice a land." and
  "as an additional cost to cast creature spells, discard a card." all parse end to end and none
  did before. Corpus for this fix alone: 8754 -> 8831 cards (+77), 27107 -> 27244 abilities
  (+137), frontier +20453.
- Iteration: 85

## D-092 · "your opponents" is the "all" count over the opponent specifier
- Why: `rules/player.rs` built a specified player from `<quantifier> opponent` only, so "each
  opponent", "an opponent" and "target opponent" all worked and the plural possessive "your
  opponents" -- 624 occurrences in the corpus, and the head of the 437-ability `Your` group --
  had no rule at all. "creatures your opponents control get -1/-0." stopped on `Your`; the same
  sentence with "an opponent controls" parsed.
- No tree change. The decision is what count "your opponents" carries, and the answer is the one
  "each opponent" already carries: the possessive plural is exhaustive, it names every opponent at
  once, so it is `ActiveQuantifier::All` / `PassiveQuantifier::Any` over
  `PlayerSpecifier::Opponent` -- the same node "each opponent" reduces to, where "each" lexes to
  `CountSpecifier::All`. The "your" token takes the count's span, because "your" is the word doing
  the quantifying; the noun keeps the specifier's span.
- Two rules, one per player family, mirroring the two `<quantifier> opponent` rules directly above
  them. Both are needed: a controller reference ("creatures your opponents control") can be built
  from either family.
- The possessive "your opponents' graveyards" falls out for free: `AmbiguousToken::Your` +
  `Opponent` reduces to a player, and the existing `<player> "'s" <zone>` rule takes it from there.
  Verified with "exile target creature card from your opponents' graveyards."
- Deliberately not "your team" (30 occurrences, "warriors your team controls have haste"): a team
  is not a player and there is no team node, so that one needs a node and is not this fix.
- Evidence: "creatures your opponents control get -1/-0.", "your opponents lose 1 life.",
  "destroy all creatures your opponents control.", "add {r} for each artifact your opponents
  control.", "~ deals 1 damage to each creature your opponents control." and "exile target
  creature card from your opponents' graveyards." all parse end to end and none did before.
  Corpus for this fix alone: 8831 -> 8875 cards (+44), 27244 -> 27307 abilities (+63),
  frontier +6448.
- Iteration: 85

## D-093 · an unnamed life amount is `Number::AnyNumber`, not an optional amount
- Why: `deed/gain_life.rs` and `deed/lose_life.rs` had four rules each, and every one of them
  requires a `Number` between the verb and "life" ("gain <n> life", "gain life equal to <n>").
  "Whenever you gain life, draw a card." names no amount, so the trigger condition could not be
  built and the ability died on the comma -- 97 printings of "whenever you gain life", 15 of
  "whenever you lose life", 7 of "whenever an opponent loses life", and they are the head of the
  568-ability `Comma` group.
- No tree change. `GainLife::amount` and `LoseLife::amount` are a plain `Number`, and the right
  filler is `Number::AnyNumber`: the event is the gaining, whatever the amount was, which is
  exactly what "any number" says. The precedent is already in the tree --
  `deed/deal_damages.rs` fills the amountless "deals damage to <receiver>" with
  `Number::AnyNumber` spanning `empty_at_start()` of the following noun, and these two rules copy
  it verbatim. Making `amount` an `Option` would have been a structural change to a node several
  rules read, for no gain: `AnyNumber` already is the "the text did not say" number, the way
  `ZoneReference::Anywhere` is the "the text did not say" zone (D-090).
- Two rules, one per file, passive form only. The active form is deliberately left out: an
  amountless *active* "you gain life" is not written on any card -- an effect that grants life
  always says how much -- so an active rule would be grammar with no corpus behind it.
- Evidence: "whenever you gain life, draw a card.", "whenever you lose life, draw a card.",
  "whenever an opponent loses life, draw a card.", "whenever a player gains life, draw a card."
  and "whenever you gain life, each opponent loses 1 life." all parse end to end and none did
  before; "you gain 2 life." still parses, so the counted form is untouched. Corpus for this fix
  alone: 8875 -> 8914 cards (+39), 27307 -> 27369 abilities (+62), frontier +5181.
- Iteration: 85

## D-094 · an activation instruction is a third child of `ActivatedAbility`
- Why: CR 113.3b writes an activated ability as "\[Cost\]: \[Effect.\] \[Activation
  instructions (if any).\]", and the tree had the first two and nothing for the third.
  `ActivatedAbility` held `effect` and `cost` only, so every "Activate only ..." sentence --
  590 printings of "Activate only as a sorcery", 110 of "Activate only once each turn", 69 of
  "Activate only during your turn", and ~90 of "Activate only if <condition>", about 900
  occurrences and the head of the 440-ability `Activate` group -- had nowhere to go. The
  activated ability itself parsed; the sentence after it did not, so the whole ability failed.
- Tree change, additive: a new `restriction: Option<ActivationRestriction>` child appended last
  on `ActivatedAbility` (cost and effect keep their child positions), a new
  `ActivationRestriction` enum with three variants, and two new structs under it. Three new
  `NodeKind` variants, appended last.
  - `Timing(ActivationTimingRestriction)` holds a `boseiju_lexer::terminal::CardType`: "only as
    a sorcery" / "only as an instant" are the two timings CR 602.5d names, and a card type is
    exactly what distinguishes them. Generated over the (type, article) pairs because "a" and
    "an" are distinct tokens, the way `object_kind.rs` already keys on
    `[CardType::Instant, CardType::Sorcery]`.
  - `Frequency(ActivationFrequencyRestriction)` holds a `Number`, the cap on activations per
    turn, rather than a per-turn flag -- "no more than three times each turn" exists on two
    cards and now has somewhere to land without another variant.
  - `Conditional(Conditional)` holds the existing conditional node, so "only if you control a
    Swamp" reuses every `Condition` the parser can already build, and "only during your turn"
    reuses `Condition::ThisIsYourTurn` -- the same condition `triggered_condition.rs` builds
    out of the same three words.
  - `Option` with the `none_node` dummy is the shape `ContinuousEffect::condition` already uses
    for "the text did not say", so consumers that walk `children()` see a stable arity.
- The rule attaching the restriction is **in `activated_ability.rs`, over the whole
  `<cost>: <effect>. <restriction>` sequence**, not a lift over a finished `WrittenAbility`.
  That is the load-bearing part: `ParserNode::WrittenAbility`'s id says nothing about which of
  the four variants it carries, so a rule reading "<written ability>. <activation restriction>"
  would also match a triggered or a static ability and could only reject it from its reduction
  -- and a reduction that returns `Err` fails the whole card, not just that derivation.
- Deliberately left out: bare "Activate only once" (16 printings -- whether it means once per
  game or once per turn is a rules question, not a grammar one), "Activate only during your
  upkeep" (35, needs a step reference that does not reduce to a node yet -- "at the beginning
  of your upkeep" does not parse either), and the conjoined "Activate only once each turn and
  only if ..." (under 10 printings each).
- Evidence: "{2}: draw a card. activate only as a sorcery.", "... only as an instant.",
  "... only once each turn.", "... only during your turn." and "{t}: add {w}. activate only if
  you control a plains." all parse end to end and none did before; "{2}: draw a card." still
  parses, so the restrictionless form is untouched. Corpus for this fix alone: 8914 -> 9107
  cards (+193), 27369 -> 27621 abilities (+252), frontier +11276.
- Iteration: 86

## D-095 · "during your turn, <effect>" is the `ThisIsYourTurn` condition on a continuous effect
- Why: `rules/continuous_effect.rs` had three rules and only one conjunction between them, "as
  long as", so "as long as you control a plains, this creature has flying." parsed and "during
  your turn, this creature has flying." died on character 0. "During your turn" is 311
  occurrences in the corpus and the whole head of the `During` group -- ten of its twelve
  shortest abilities are "during your turn, <a different effect>".
- No tree change. `ContinuousEffect::condition` is already an `Option<Conditional>`, and
  `Condition::ThisIsYourTurn` already exists for exactly these three words:
  `triggered_condition.rs` builds it from "whenever <event> during your turn". So "during" is
  this wording's "as long as" and the condition under it is one the tree could already say.
- The preposition stays inside the rule instead of reducing "during your turn" to a bare
  `Condition` first. A bare condition would need a second rule reading "<condition>, <effect>"
  with no conjunction in front of it, which is a shape Oracle text never writes and which would
  make every condition a legal sentence opener.
- Deliberately not generalised to "during each opponent's turn" (10), "during an opponent's
  turn" (18) or "during turns other than yours" (10): `ConditionThisIsYourTurn` carries no
  player, so those three want a turn condition that holds a player reference -- a new node, and
  a different decision from this one. Nor to "during your upkeep" and the other step wordings,
  which need a step reference that does not reduce to a node yet.
- Evidence: "during your turn, this creature has flying.", "... gets +0/+2.", "during your turn,
  attacking creatures get +1/+0." and "during your turn, creatures you control get +1/+1." all
  parse end to end and none did before; "as long as you control a plains, this creature has
  flying." still parses. Corpus for this fix alone: 9107 -> 9136 cards (+29), 27621 -> 27673
  abilities (+52), frontier +4266.
- Iteration: 86

## D-096 · "enchanted <type>" is the same attached object "enchanted creature" is
- Why: the lexer carries "enchanted creature", "equipped creature", "enchanted artifacts" and
  "fortified land" as whole `AttachedObject` tokens, and `rules/object/permanent.rs` lifts each
  one to `Permanent::Attached`. Every other noun "enchanted" can qualify arrives as two tokens
  -- `CardState::Enchanted` and the noun -- and had no rule at all, so "enchanted land is a
  swamp." and "enchanted permanent has indestructible." died on character 0. That is 115
  printings of "enchanted permanent", 115 of "enchanted land", 25 of "enchanted artifact", 10
  of "enchanted planeswalker" and 4 of "enchanted enchantment", and the head of the
  294-ability `Enchanted` group.
- No tree change. The answer is that the type the sentence names is **dropped**, which is what
  the three existing rules already do: "fortified land" and "enchanted artifacts" both reduce to
  a bare `AttachedObject`, a node with no children that says "the object this is attached to"
  and nothing else. The type is not lost from the card -- the aura's own `enchant <type>`
  keyword ability is where it is recorded, and it is the thing that makes the attachment legal.
  Inventing a typed attached object would duplicate that and leave two places to keep in step.
- Twelve rules generated over the six permanent card types (Kindred left out: it never stands
  alone as a noun), plus two for "permanent", which is a `GameTerm` rather than a `CardType`.
  Each type gets both the active and the passive permanent, the way
  `object/creature/attached.rs` gives "enchanted creature" both.
- Deliberately not "enchanted player" (57 printings): a player is not a permanent, and
  `AttachedObject` reduces to `Permanent`, so that one wants the player family's own attached
  reference. Nor "equipped <type>" -- outside "equipped creature", which the lexer already has,
  the corpus has none.
- Evidence: "enchanted permanent has indestructible.", "enchanted artifact has shroud.",
  "enchanted land has shroud." and "enchanted enchantment has shroud." all parse end to end and
  none did before; "enchanted creature has flying." still parses. "enchanted land is a swamp."
  now reaches character 18 instead of 0 -- the attached reference is built and the remaining gap
  is the type-changing effect "is a <subtype>", which is a different group. Corpus for this fix
  alone: 9136 -> 9168 cards (+32), 27673 -> 27730 abilities (+57), frontier +6330.
- Iteration: 86

## D-097 · "regenerate <permanent>" is a deed, not a keyword ability
- Why: `Regenerate` was a 276-ability error group and "regenerate target creature." died on
  character 0. The corpus writes it 240 times, in five shapes and no more: "regenerate this
  creature" (154), "regenerate target creature" (30), "regenerate enchanted creature" (15),
  "regenerate it" (10) and a tail of typed targets ("target artifact", "target zombie", "each
  creature you control"). Every one of them is a single permanent reference the parser already
  builds.
- There *was* a regenerate rule, in `rules/keyword_action/regenerate.rs`, and it is one of the
  28 rule modules that are not in the module tree: `// mod keyword_action;` in `rules.rs` is
  commented out, so none of its 50 submodules is compiled. It produces
  `ParserNode::ImperativeKind` holding an `ImperativeKind::KeywordAction`, a node shape the live
  tree no longer has -- `rules/imperative.rs` builds `Imperative { action }` from a
  `PlayerAction`. Reviving that file would mean reviving the whole obsolete branch, so the rule
  was written fresh against the live path instead and the dead file left exactly as it was.
- The live path for an instruction is `DeedXActive` -> `PlayerAction` -> `Imperative`, and the
  tree node is a deed with one object child, so regenerate is modelled as the sibling of
  `destroy`: new `deed::regenerate::Regenerate<Q> { object: Permanent<Q> }`, new
  `DeedNodeKind::Regenerate` appended last so no existing deed kind id moves, new
  `Deed::Regenerate` variant, new `PlayerAction::Regenerate` variant, new
  `ParserNode::DeedRegenerateActive`. All additive.
- Hand-written rather than `#[derive(Node)]`, because every node under `deed/` is generic over
  the quantifier `Q` and its `node_id` is the nested `NodeKind::DeedKind(DeedNodeKind::_)`,
  which the derive's `kind = Ident` cannot spell. The three arms in `deed.rs`'s own
  hand-written enum have to be added by hand for the same reason.
- No passive form. The corpus never writes "<permanent> is regenerated", so there is no
  `DeedRegeneratePassive` and no entry in `passive_deeds.rs`; the active deed is still lifted
  into the generic `DeedActiveForm` the way every other active deed is, so a cost or a
  one-among can reach it.
- Evidence: "{g}: regenerate ~.", "regenerate target creature.", "regenerate target permanent.",
  "{b}: regenerate this creature.", "{g}: regenerate enchanted creature.", "{g}: regenerate
  target artifact." and "regenerate each creature you control." all parse end to end and none
  did before; "destroy target creature." still parses.
- Iteration: 87

## D-098 · the deal-damage deed is generic over its source's voice
- Why: `Deal` was a 345-ability error group, and the examples divide in two. One half is the
  passive source -- "whenever a creature deals damage to you, destroy it.", "whenever a human
  deals damage to you, destroy it.", "whenever a creature you control deals combat damage to a
  player" -- which died *on the verb*, at the character of "deals". The other half is the
  passive receiver, "whenever ~ is dealt damage", which is a different gap and is left alone
  (see below). Sampling the group's 400 shortest cards, ~100 are the "is dealt" wording and the
  rest are mostly a source the parser could not name.
- The cause was in the tree, and the node said so itself: `deal_damages::DealDamages` was the
  one deed that is *not* generic over the quantifier, with `source: ActiveCard` hard-coded, and
  carried a Fixme reading "the source can be passive: 'whenever a creature you control deals
  combat damage' (reconnaissance)". Because the deed had only one form, `deed/active_deeds.rs`
  and `deed/passive_deeds.rs` both lifted the *same* node, so a damage trigger could only ever
  be written about a source that happens to derive actively -- `~`, "this creature", "it" --
  and "a creature" has a passive quantifier by construction ("a"/"another"/a count are
  `PassiveQuantifier`; "target"/"all" are `ActiveQuantifier`).
- So: `DealDamages<Q> { source: Card<Q>, damages }`, with `DealDamagesActive` /
  `DealDamagesPassive` aliases, exactly the shape every other deed under `deed/` already has.
  `Deed<F>::DealDamages` takes `DealDamages<F::Quantifier>`, `PlayerAction::DealDamages` takes
  the active alias, and `ParserNode::DeedDealDamages` splits into `DeedDealDamagesActive`
  (lifted into `DeedActiveForm` and `PlayerAction`, as before) and `DeedDealDamagesPassive`
  (lifted into `DeedPassiveForm`, replacing the active lift there).
- **This is the one change here that is not purely additive**, and it is additive in effect:
  the node keeps its name, its children, their order and their meaning, and
  `DealDamages<ActiveQuantifier>` *is* the old `DealDamages` field for field. Nothing outside
  `boseiju_parser`/`boseiju_tree` names the type (`rg DealDamages` over the read-only crates is
  empty), and the four parser sites that consumed the old parser node are all in the tree we
  may edit.
- All five wordings `rules()` spells actively are spelled again passively, in
  `passive_source_rules()`, over the same two agreements and the same `DamageKind::all()`.
  Spelling only the common ones would have been a regression: `passive_deeds.rs` now lifts the
  *passive* node, so a wording absent from the passive list is a wording no trigger can use,
  and "whenever ~ deals damage to target creature equal to …" was reaching `DeedPassiveForm`
  through the active node before. `~` and "this creature" both reach `CardPassive`
  (`~` -> `CreaturePassive` -> `PermanentPassive` -> `CardPassive`), so the active-only
  references lose nothing.
- Written with `rule!` rather than by hand: the passive block is five rules in 230 lines where
  the active block is five rules in 400, and the damage kind and the tense decide the rule's id
  while the pattern only binds them, which is exactly the `<pattern> = <expression>` form
  `rules/zone.rs` introduced.
- **The passive receiver is still missing**, and is not the same fix. "whenever ~ is dealt
  damage" names no source at all, so it wants a source that may be absent -- a new variant or
  an option on `source`, not another voice -- and that is ~100 of the group. The Fixme is
  rewritten to say only that.
- Evidence: "whenever a creature deals damage to you, destroy it.", "whenever a human deals
  damage to you, destroy it.", "whenever a creature you control deals combat damage to a
  player, draw a card." and "whenever another creature deals combat damage to you, you gain 1
  life." all parse end to end and none did before; "whenever ~ deals combat damage to a player,
  draw a card.", "whenever this creature deals combat damage to a player, draw a card.",
  "whenever ~ deals damage, draw a card.", "~ deals 2 damage to any target." and "~ deals
  damage to target creature equal to the number of elves you control." all still parse.
  Corpus 9372 -> 9413 cards (+41), 27985 -> 28059 abilities (+74).
- Iteration: 88

## D-099 · "<permanent> is dealt damage" is its own deed, not a form of the deal-damage deed
- Why: the other half of the `Deal` group D-098 measured. Sampling the group's 400 shortest
  cards, ~100 are this wording: "whenever this creature is dealt damage, you gain 1 life.",
  "enrage — whenever this creature is dealt damage, draw a card.", "when enchanted creature is
  dealt damage, destroy it.", "whenever a creature you control is dealt damage, put a +1/+1
  counter on it." Every `enrage` card in the corpus is one of them.
- It is **not** another voice of `DealDamages`. "<source> deals damage to <receiver>" names the
  source and may leave the receiver implicit; "<object> is dealt damage" names the object
  *taking* the damage and names no source at all -- that is the point of the wording, the
  ability triggers on damage from anywhere. Fitting it into `DealDamages` would mean a source
  that may be absent, i.e. an optional child on a node whose only child was mandatory, which
  says less than a separate deed does and would make every reader of `DealDamages.source`
  handle a case that only one wording produces.
- So: `deal_damages::IsDealtDamages<Q> { object: Permanent<Q>, amount: Number, kind:
  DamageKind }`, a new `DeedNodeKind::IsDealtDamages` appended last, a new
  `Deed::IsDealtDamages` variant appended last, a new `ParserNode::DeedIsDealtDamagesPassive`.
  All additive.
- The subject is a `Permanent<Q>`, not a `DamageReceiver`. The corpus writes this wording about
  a permanent and only a permanent -- "this creature", "enchanted creature", "equipped
  creature", "a creature you control", "a dragon you control", `~` -- and `DamageReceiver` has
  no passive creature reference anyway ("whenever ~ deals combat damage to a creature" still
  fails on the noun, which is a separate gap in `object/damage_receiver.rs`).
- **Passive only.** There is no instruction "<permanent> is dealt damage", so there is no
  active twin, no `PlayerAction` variant and no entry in `active_deeds.rs` -- the same shape
  `deed/becomes_blocked.rs` has. The amount is `Number::AnyNumber` when the wording gives none,
  mirroring the implicit `AnyTarget` receiver of a bare "deals combat damage".
- Two rules, over `DamageKind::all()` and over both agreements of "be". "is" lexes as
  `EnglishVerb::Be` in the third person singular and "dealt" as `ActionKeyword::Deal` in the
  **simple past** (not the past participle), exactly the pair `deed/destroy.rs` matches for
  "<permanent> is destroyed"; the base form of "be" is spelled too, for a plural subject.
- Evidence: "whenever this creature is dealt damage, draw a card.", "whenever ~ is dealt damage,
  draw a card.", "when enchanted creature is dealt damage, destroy it.", "whenever a creature
  you control is dealt damage, draw a card.", "whenever this creature is dealt combat damage,
  you gain 1 life.", "whenever this creature is dealt 3 or more damage, investigate." and
  "whenever equipped creature is dealt damage, destroy it." all parse end to end and none did
  before. Corpus 9413 -> 9435 cards (+22), 28059 -> 28088 abilities (+29).
- Iteration: 88

## D-100 · the chosen characteristic is one node, shared by the ability that sets it and the ones that read it
- Why: the `Of` group was the largest on the board (698 abilities) and the head of the `Of`,
  `Card`, `Creature`, `Color` and `The` groups at once, and ten consecutive handovers had
  deferred it. Measured over the corpus, the setter -- "choose a color" (106), "choose a creature
  type" (96), "choose a card name" (51 + 19 "nonland" + 5 "creature"), "choose a card type" (11),
  "choose a basic land type" (11), "choose a word" (10), "choose a land type" (6) -- and the
  reader -- "the chosen type" (132), "the chosen color" (101), "the chosen name" (73),
  "the chosen word" (10) -- come to roughly 550 printings between them. Nothing in the tree
  named a characteristic at all: "as ~ enters, choose a creature type." died on the noun.
- The two halves name the same thing, so they share one node:
  `ability_tree::characteristic::Characteristic`, a hand-written enum (span-only variants, the
  shape the nine `object/kind/*Kind` enums already have) with `Type`, `CardType`,
  `Subtype { card_type }`, `BasicLandType`, `Color`, `Name` and `Word`.
  `Type` exists *alongside* `Subtype` on purpose: the setter is the more precise of the two
  because it has to say which kind of type it wants, and the reader never repeats it -- "choose
  a creature type" then "creatures of the chosen type". Making the reader carry a card type it
  does not write would be inventing information.
  `BasicLandType` is its own variant rather than "basic" plus `Subtype(Land)`: the five basic
  land types are a strictly smaller choice than all land types [CR 205.3i], and the tree should
  say which one a card offered.
- Setter: `deed::choose::Choose<Q> { player, characteristic }`, with the usual aliases, a
  `DeedNodeKind::Choose` appended last, a `Deed::Choose` variant appended last, a
  `PlayerAction::Choose`, and `ParserNode::DeedChooseActive` / `DeedChoosePassive`. Three
  wordings, each over both indefinite articles: the bare imperative with an implicit "you"
  ("choose a color."), the active-player form ("target player chooses a card name") and the
  passive-player form ("each player chooses a creature type") -- the same two voices
  `deed/sacrifice.rs` spells for its own subject, since "each player" is a `PassiveQuantifier`
  by construction.
- Reader: `ChosenCharacteristicSpecifier { characteristic }` under `common_specifier/`, built
  from `<preposition> "the" "chosen" <characteristic>` and lifted into the artifact, card,
  creature, enchantment, land, permanent and spell specifier families. Both prepositions are
  accepted over every characteristic: which one a card writes follows from the characteristic
  rather than the other way round -- an object is *of* a type and *with* a name -- so the
  preposition carries nothing the characteristic does not already say, and keying each
  preposition to its own characteristics would be two rules saying one thing.
- Both lifts live in one module, `object_specifiers/chosen_characteristic_specifiers.rs`,
  rather than one lift per `<family>_specifiers.rs`. All seven are the same single rule over
  the same node, and reading them side by side is what shows they agree; the module is still
  named after the node its construction rule produces.
- `Characteristic` is also reachable from the bare nouns "type" and "name", which is what makes
  the reader work ("the chosen type", "the chosen name"). That is deliberately permissive and
  adds ambiguity rather than error: a `Characteristic` item can be created at any "type" or
  "name" token, and it dies unless "choose a" or "the chosen" precedes it.
- Not done here, and each is one more rule on top of this node: `<permanent> is the chosen
  type/color` (a continuous effect, `The` group), "add one mana of the chosen color" (20
  printings, the mana family), "protection from the chosen color" (~10), and "choose a number"
  -- that last one lexes as the single token `Number(ANumber)`, with no article, so it belongs
  to the number family rather than to this enum.
- Evidence: "as ~ enters, choose a creature type.", "as ~ enters, choose a color.", "as ~
  enters, choose a card type.", "as this aura enters, choose a card name.", "as ~ enters,
  choose a basic land type.", "choose a card name.", "creatures of the chosen type get +1/+1.",
  "creatures of the chosen type have fear." and "creatures you control with the chosen name have
  haste." all parse end to end and none did before. Corpus 9435 -> 9474 cards (+39), 28088 ->
  28268 abilities (+180), frontier 1645541 -> 1658677 (+13136). The `Of` group fell from 698
  abilities to 280.
- Iteration: 89

## D-101 · damage prevention is a continuous effect, not a deed
- Why: the `Prevent` group was 268 cards and 328 failing abilities with **no `prevent` rule at
  all** -- every example failed at @0. Measured over the corpus: "prevent all damage" 146,
  "prevent all combat damage" 130, "prevent the next <n> damage" ~130, "prevent all noncombat
  damage" 7, plus "prevent that damage" 89 which belongs to the replacement-effect family and is
  *not* done here. Of the participants, "that would be dealt to <receiver>" is 316 printings,
  "dealt by <source>" 38, "dealt to and dealt by <x>" 24 and "dealt this turn" with no
  participant at all 72.
- `ContinuousEffectKind::PreventDamage`, appended last, rather than a `Deed::Prevent`. A
  prevention effect *is* a continuous effect [CR 615], and putting it there is what makes the
  two shapes the corpus writes one construction instead of two: a bare continuous effect already
  becomes a static ability ("prevent all damage that would be dealt to ~." on Dawn Elemental),
  one followed by a duration already becomes a `GenerateContinuousEffect` ("... to target
  creature this turn." on a spell), and `rules/time.rs` already reads "this turn" forwards as
  "until end of turn". So the node records **no duration**, and "until end of turn" and
  "as long as <condition>" came free. This is the same argument `object_set_colors.rs` makes for
  not consuming the duration of "<permanent> is/becomes <colors>".
- `PreventDamageEffect { amount, kind, to: Option<DamageReceiver>, by: Option<ActiveCard> }`.
  Both participants are optional because the wording names whichever ones it restricts the
  shield to and may name neither -- "prevent all combat damage that would be dealt this turn."
  (Jaheira's Respite) prevents damage whoever deals it and whoever takes it. `None` here means
  "the text did not say", which for a prevention is "any", not "nobody". Two Options rather than
  a direction enum so that "dealt to and dealt by that creature" (24 printings) is one more rule
  on this node rather than a third variant.
- `PreventedDamageAmount { All { span }, Next(Number) }` rather than a `Number` with "all"
  squeezed in: "prevent all damage" prevents every point for as long as the effect lasts, while
  "prevent the next 2 damage" is a shield that absorbs that much and is then used up [CR 615.3].
  Those are different effects, not two spellings of one. Hand-written (span-only variant), with
  `NodeKind::PreventedDamageAmountAll` as the leaf marker, the shape `Characteristic` uses.
- The two participants are **suffix rules over the finished effect**, not alternatives inside
  the construction -- the shape `deed/move_card.rs` uses for its "under <player>'s control"
  clause. The clause follows the whole effect however the effect was spelled, so one rule per
  clause beats one rule per combination, and the wording that names neither participant is the
  base case rather than a special case.
- Evidence: "prevent all damage that would be dealt to you.", "prevent all combat damage that
  would be dealt this turn.", "prevent the next 3 damage that would be dealt to any target this
  turn.", "prevent all combat damage that would be dealt by target creature this turn." all
  parse end to end and none did before. Corpus 9474 -> 9559 cards (+85), 28268 -> 28373
  abilities (+105).
- Iteration: 90

## D-102 · a damage receiver may carry no count of its own
- Why: with D-101 in place, "prevent all damage that would be dealt to you." parsed and "prevent
  all damage that would be dealt to ~." did not, because
  `object::DamageReceiver::SelfReferencing` **had no rule building it at all** -- the variant
  existed unused. "damage that would be dealt to this creature" is 19 printings on its own,
  "dealt to enchanted creature"/"equipped creature" another 5+, and the same hole blocked every
  deal-damage and is-dealt-damage wording naming the card itself.
- Three rules in `rules/object/damage_receiver.rs`: `~` and "this <card type>" (generated over
  every card type) build `DamageReceiver::SelfReferencing`, and the single `AttachedCreature`
  token builds `DamageReceiver::Creature(Creature::Attached(..))`.
- Written against the **raw tokens**, not against a whole `CreatureActive`, which is the reason
  the "that creature" rule above them gives and is worth restating: `RuleLhs` keys a rule on the
  *node id*, and for a non-token node the id does not depend on the payload. So a rule over
  `ParserNode::CreatureActive` would match "target creature" too -- which already reaches a
  receiver through the quantifier plus kind rule -- and could only reject it by returning `Err`,
  which fails the whole card rather than that derivation. Raw tokens are how a rule says "the
  forms with no quantifier" at all.
- Still open, and the next step on this node: the bare plural, "prevent all damage that would be
  dealt to creatures you control." / "... to creatures." A plural with no quantifier needs the
  whole specifier chain under a countless quantifier, which is what P-002's
  `DamageReceiver<Q>` would give; it is not one rule.
- Evidence: "prevent all damage that would be dealt to ~.", "... to this creature.",
  "... to enchanted creature.", "~ deals 1 damage to this creature." and "~ deals 1 damage to
  enchanted creature." all parse end to end and none did before. Corpus 9559 -> 9594 cards
  (+35), 28373 -> 28421 abilities (+48).
- Iteration: 90

## D-103 · gaining control of a permanent is a continuous effect, not a deed
- Why: the `Gain` group was 279 cards and 377 failing abilities, and its head had **no rule at
  all** -- "gain control of target creature.", "gain control of all permanents you own." and
  "gain control of target artifact or creature." all failed at @0, on the `gain`. Measured over
  the corpus: the imperative is ~200 printings ("gain control of target creature until end of
  turn" 47 alone), and the player-voiced form adds "gains control of this creature" 13, "gains
  control of it" 8, "gains control of this artifact" 7, "gains control of this enchantment" 5,
  "gains control of target permanent you control" 4 and a tail of singles.
- `ContinuousEffectKind::GainControl`, appended last, rather than a `Deed::GainControl`. A
  control-change effect *is* a continuous effect [CR 613.1b, layer 2], and D-101's argument
  applies unchanged: a bare continuous effect already becomes a static ability, one followed by
  a duration already becomes a `GenerateContinuousEffect`, and `rules/time.rs` already reads
  "this turn" forwards. So the node records **no duration** and the 60-odd "until end of turn"
  printings came free -- "gain control of target creature until end of turn. untap that
  creature. it gains haste until end of turn." (Act of Treason) parses all three sentences off
  one rule pair.
- `GainControlEffect { controller: ActivePlayerReference, object: ActivePermanent }`. The
  controller is **not** optional, unlike `PreventDamageEffect`'s two participants: a control
  change always has a new controller, and the imperative names "you" by leaving it out. That is
  the elided subject `rules/deed/draw.rs` writes back as an empty
  `player::You { span: span.empty_at_start() }`, so "gain control of X" and "<player> gains
  control of X" are two rules over one node rather than two nodes.
- The object is an `ActivePermanent`, the subject every rule in `rules/object_mods/` takes, so
  "target creature", "target artifact", "target legendary permanent", "all creatures", "it" and
  "that creature" all reach the rule without a single rule of their own.
- **First node in the tree built with `#[derive(Node)]` on a struct.** AGENT.md flagged that path
  as supported but untested; it works, and it generates exactly the shape the hand-written
  siblings have -- `"gain control:"` then one labelled branch per field, the field names as
  labels, `span` skipped by name, and the `Spanned` impl behind the feature. 254 struct nodes
  are still hand-written; this is evidence the migration is safe for the plain
  children-only ones.
- Evidence: "gain control of target artifact.", "gain control of target sliver.", "gain control
  of target artifact until end of turn.", "target opponent gains control of this creature.",
  "gain control of it until end of turn.", "gain control of that creature until end of turn.",
  "gain control of target creature an opponent controls until end of turn." and the whole of Act
  of Treason all parse end to end and none did before. Corpus 9594 -> 9639 cards (+45), 28421 ->
  28478 abilities (+57).
- Iteration: 91

## D-104 · gain life has an imperative form, like every other deed
- Why: `rules/deed/gain_life.rs` had five rules and every one of them began with a player
  reference, so "you gain 1 life." parsed and "gain 1 life." did not. That is the clause inside
  every `you may <imperative>` wrapper -- `rules/statement/may_ability.rs` reads
  `<player> may <imperative list>`, and the imperative it wants names no player because the
  wrapper already supplied one. Measured: "may gain <n> life" 48 printings, "and gain <n> life"
  16, sentence-initial "Gain <n> life" 5, plus "then"/comma-led singles.
- Two rules, `"gain <number> life"` and the mirrored `"gain life equal to <number>"`, both
  producing `DeedGainLifeActive` with the subject written back as an empty `player::You` at the
  start of the verb -- the shape `rules/deed/draw.rs` uses for "draw a card". No new node and no
  change to an existing one: the implicit subject was always representable, it was simply never
  built here.
- Evidence: "gain 3 life.", "you may gain 1 life.", "whenever a land enters, you may gain 1
  life.", "you draw three cards and gain 3 life." (Voyage Home) and "you may gain life equal to
  the number of creatures you control." all parse end to end and none did before; "you gain 1
  life." and "target player gains 2 life." still do. Corpus 9639 -> 9670 cards (+31), 28478 ->
  28517 abilities (+39).
- Iteration: 91

## D-105 · "and" over two object references is its own node, not a one among
- Why: the `And` group was 553 failing abilities and `--group And 30` showed half of its
  shortest members are one construction — a coordinated subject or object. "artifacts and
  enchantments you control have shroud." (Fountain Watch), "goblins you control and elementals
  you control have menace." (Caterwauling Boggart), "white creatures and blue creatures can't
  block." (Magistrate's Veto), "return target creature and target land to their owners' hands."
  (Churning Eddy), "instant and sorcery spells you cast cost {1} less to cast." (the Banneret
  cycle, 18+ printings). Every one of them has a *singular* form that already parses
  ("artifacts you control have shroud.", "white creatures can't block.", "kithkin spells you
  cast cost {1} less to cast."), so the whole gap was the conjunction between two references.
- `object::AllOf<T>`, a new node with the same shape as `object::OneAmong<T>` — a
  `HeapArrayVec` of references of its own family — and a new `NodeKind::AllOf`. It is **not**
  `OneAmong` reused. "target creature or target land" names one of two and only the chosen one
  is affected; "target creature and target land" names two and both are. A coordinated subject
  in a static ability ("artifacts and lands enter tapped") is the union of two sets, an
  alternative is a choice, and collapsing them would lose that silently — the same argument
  that keeps `OneAmong` out of the sequential-deed node.
- The variant is added to the four families that already carry a reference-level `OneAmong` of
  themselves: `Permanent`, `Creature`, `Card` and `Spell`. Artifacts, enchantments and lands
  are deliberately left out, because they upscale into a permanent before the conjunction is
  read, exactly as they do for the alternative reading — so "artifacts and lands" coordinates
  as two permanents and needs no rule of its own. `Permanent::to_card` and
  `Creature::to_permanent` grew the matching upscale arm.
- Eight rules in `rules/object/all_of.rs`, one module named after the node rather than one
  per family, because the splicing is the same code four times over: a local `Coordinated`
  trait gives the generic helper a way to look inside the left hand side and put the list
  back, so "<a> and <b> and <c>" flattens instead of nesting, the way
  `one_among_permanents` does for "or". Nothing above the reference changes: a predicate rule
  still sees one reference of the family it expects, which is why this buys every
  subject position at once instead of needing a second subject slot per rule.
- No kind-level rule was needed. "instant and sorcery spells you cast" parses off the
  reference-level `Spell` rule, because "instant" on its own already reduces to a spell
  reference — so the `and` inside the noun phrase was never a separate construction, and
  `PermanentKind`/`SpellKind`/`CardKind` were left alone.
- Evidence: Fountain Watch, Magistrate's Veto, Caterwauling Boggart, Churning Eddy, Reduce to
  Dreams ("return all artifacts and enchantments to their owners' hands."), Ballyrush Banneret,
  Mocking Sprite and Arcane Melee all parse end to end and none did before. Corpus 9670 -> 9736
  cards (+66), 28517 -> 28622 abilities (+105), frontier +9415.
- Iteration: 92

## D-106 · the protection quality is a node the grammar builds, not a colour specifier a rule reads
- Why: "protection from black and from red" is 31 printings (Auriok Champion, Great Sable Stag,
  Mirran Crusader, Phyrexian Crusader, Sabertooth Nishoba, Animar) and all of them failed on the
  `and`. The obvious rule — "<keyword ability> and from <quality>" over the finished ability —
  cannot be written: `ParserNode::KeywordAbility`'s id ignores its payload, so the rule would
  match every keyword ability and have to `Err` on the ones that are not protection, which
  fails the whole card (the lesson recorded under D-102's damage-receiver work).
- So the argument of "protection from ..." is lifted into a `ParserNode::ProtectionQuality` of
  its own, built by a one-element rule from a colour specifier, and the keyword rule now reads
  `"protection" "from" <quality>` instead of `"protection" "from" <color specifier>`. The
  coordination is then one rule *between two qualities*, `<quality> "and" "from" <quality>`,
  and nothing about the keyword ability is involved.
- `ProtectionQuality::AllOf(object::AllOf<Self>)`, the same coordination node D-105 added for
  object references, flattened to the left the same way: CR 702.16g reads "protection from
  black and from red" as two protection abilities at once, which is exactly "all of", not
  "one among". `object::AllOf` is generic over any `Node`, and `OneAmong` is already used
  outside the object families (`deed::Deed::OneAmong`), so reusing it here is in keeping.
- The payoff is in what comes next rather than in these 31 printings: every other quality CR
  702.16b allows — a card type ("protection from creatures", "from artifacts"), a subtype
  ("from dragons"), a card name, "everything" — now joins by adding one lifting rule and one
  `ProtectionQuality` variant, and gets the coordination for free instead of needing its own
  "and" rule.
- Evidence: "protection from black and from red", "protection from blue and from black",
  "double strike, protection from black and from green" and the three-way "protection from
  white and from blue and from black" all parse end to end and none did before; "protection
  from red" still does, and still comes out as a bare `Color` rather than a one-element
  coordination. Corpus 9736 -> 9748 cards (+12), 28622 -> 28649 abilities (+27).
- Iteration: 92

## D-107 · a card type is a protection quality
- Why: with the quality lifted into its own node (D-106), the next quality CR 702.16b allows
  costs one lifting rule. The card-type reading is ~24 printings — "protection from artifacts"
  11, "protection from creatures" 6, "protection from enchantments" 4, "protection from
  instants" 3 — and three of the six shortest abilities in the `Creature` group (263 abilities)
  were "protection from creatures" on its own line (Beloved Chaplain, Commander Eesha, Teysa).
- `ProtectionQuality::CardType(boseiju_lexer::terminal::CardType)`: the type word itself, not a
  specifier wrapping it, because there is no object here to specify — "protection from
  creatures" names a characteristic a *source* may have [CR 702.16b], the way the colour
  reading names a colour. The text writes the plural of the type word and the lexer already
  folds that to the same `Token::CardType`, so no lexer work was needed.
- One rule per card type, generated over `terminal::CardType::all()` with a shared reduction,
  because the id a rule is keyed on is the id of the value inside the token rather than of the
  token family — the pattern `object_specifiers/type_specifiers.rs` uses for the same token.
- Coordination came free, which was the point of D-106: "protection from artifacts and from
  enchantments" and the mixed "protection from black and from creatures" both parse off the one
  `<quality> "and" "from" <quality>` rule, with no rule of their own.
- Evidence: "protection from creatures", "flying, protection from creatures", "vigilance,
  protection from creatures", "protection from artifacts", "protection from artifacts and from
  enchantments" and "protection from black and from creatures" all parse end to end and none
  did before. Corpus 9748 -> 9769 cards (+21), 28649 -> 28674 abilities (+25).
- Iteration: 92

## D-108 · "on <player>'s turn" names the owner of a recurrent instant, not a condition on it
- Why: "at the beginning of combat on your turn" is **342 printings**, the single biggest wording
  left in the corpus, and the `BeginningOfCombat` group (262 abilities) is almost entirely it.
  None of it parsed, because the five rules in `rules/instant.rs` all spell the owner *before*
  the step — "the beginning of your upkeep", "the beginning of each end step" — and
  "beginning of combat" is a single `Token::Step`, so there is nowhere in front of it to put
  the owner. The text has to say whose turn it is afterwards instead.
- So "on your turn" is read as the instant's `owner`, the same field "your" fills in "the
  beginning of your upkeep", and not as a separate condition on the trigger. The two wordings
  name the same instant — a step that comes round once per turn, on the turns of one player —
  so they build the same `RecurrentInstant` and no new node was needed. The alternative,
  attaching a `ConditionThisIsYourTurn` the way `rules/triggered_condition.rs` does for
  "<event> during your turn", would spell one meaning two ways and leave the owner field empty
  on the commonest instant in the game.
- Two rules, both generated over `terminal::Step::all`-style step list already in the module:
  `"the" <step> "on" "your" "turn"` and `"the" <step> "on" <passive player> "'s" "turn"`.
  The second reaches "on an opponent's turn" and "on that player's turn".
- What it does not reach, and why: "on **each** opponent's turn" (5 printings) and "on each
  player's turn" (1). "each opponent" reduces to a `PlayerActive`, whose quantifier is
  `ActiveQuantifier::All`, and `RecurrentInstant::owner` is a `PassivePlayerReference`, which
  has no "all" — only `Any` and `Count`. Mapping `All` to `Any` is what the sibling "the
  beginning of each <step>" rule does with the bare token, but a rule over a whole
  `PlayerActive` would also have to accept `Target`, which has no passive reading at all, and
  would then `Err` and fail the whole card. Six printings is not worth a conversion that
  cannot be total.
- Evidence: "at the beginning of combat on your turn, create a treasure token.", "... populate.",
  "... untap target creature.", "at the beginning of combat on an opponent's turn, draw a card."
  and "... on that player's turn, ..." all parse end to end and none did before. Corpus
  9769 -> 9804 cards (+35), 28674 -> 28730 abilities (+56), frontier +16286.
- Iteration: 93

## D-109 · the counters on an object are a specifier of their own, not a characteristic
- Why: "<object> with a <kind> counter on it" is ~190 printings read as a specifier — 90 of them
  "creature you control with a ... counter on it", plus ~56 bare "creature with a ... counter on
  it" and ~15 on permanents — and none of it parsed. It is the head of the `A` group (519
  abilities), where "each creature you control with a +1/+1 counter on it gets +2/+2."
  (Time of Heroes), "{1}{u}: untap target creature with a +1/+1 counter on it." (Vigean
  Graftmage) and "each creature you control with a +1/+1 counter on it has flying."
  (Sapphire Drake) all died on the article in front of the counter.
- `CounterSpecifier { amount: Number, counter: terminal::Counter }`, a new shared specifier next
  to `ColorSpecifier` and `ControlSpecifier`, with a `Counter(..)` variant on `CreatureSpecifier`,
  `PermanentSpecifier` and `CardSpecifier` — the three families the corpus writes it on.
  Deliberately *not* a variant of the `*CharacteristicSpecifier` enums: counters are not a
  characteristic [CR 109.3], they are game state sitting on the object, and the sibling
  characteristic specifiers (power, mana value, keyword ability) are all things the card
  prints.
- The amount is a whole `Number` rather than a flag for "a". "put a +1/+1 counter on target
  creature" already reads the article through `ParserNode::Number`, so taking a number here
  makes "with a +1/+1 counter on it", "with two time counters on it" and "with three or more
  +1/+1 counters on it" one rule shape instead of three, and the plural forms came for free.
- The trailing "on it" / "on them" is consumed and not recorded: a specifier already applies to
  the noun it is written on, so the pronoun carries only number agreement. Both are generated,
  because the text agrees it with the noun.
- What it does not reach: "with a counter on it" with no kind named (~26 printings) lexes the
  bare word as `AmbiguousToken::Counter` rather than `Token::Counter`, so it needs the counter
  side of the node to have an any kind reading; and "with counters on them" with no count at
  all (~13) needs an elided amount. Both are one more variant each, on the same node.
- Evidence: "each creature you control with a +1/+1 counter on it has flying.", "{1}{u}: untap
  target creature with a +1/+1 counter on it.", "destroy target creature with a finality counter
  on it." and "destroy target permanent with a time counter on it." all parse end to end and
  none did before; "put a +1/+1 counter on target creature." and "untap target creature with
  flying." still do. Corpus 9804 -> 9854 cards (+50), 28730 -> 28807 abilities (+77).
- Iteration: 93

## D-110 · a supertype written as a bare noun is an object with the noun elided, and the elided noun is read off the sentence
- Why: Oracle text writes a supertype as the noun itself — "tokens you control have flying."
  (Starry-Eyed Skyrider), "whenever a token you control enters", "attacking tokens you control have
  deathtouch." (Bone-Cairn Butcher), "tokens you control get +1/+1." (Jaheira) — and the grammar
  only had the attributive reading, `SupertypeSpecifier`, which needs a noun after it to modify.
  So "nontoken creatures you control have flying." parsed and "tokens you control have flying."
  did not, for every verb at once: nothing consumed a bare supertype in a noun position, so the
  word blocked triggers, p/t modifications and ability grants alike. It is the third head of the
  `Have` group (517 abilities), behind the two that P-005 blocks.
- The word stands in for a *card type*, not for a whole object: "tokens you control" means "token
  permanents you control" [CR 205.4a], so the tree is the one the spelled-out wording builds —
  the elided noun is the family's bare kind (`PermanentKind::Permanent`, `CreatureKind::Creature`)
  and the supertype joins the specifiers around it as `Supertype(..)`, the variant every specifier
  enum already has. **No tree change at all**; both kinds and both specifier variants already
  existed, and `specifiers_creature_specifiers.rs` already does precisely this for a *sub*type
  ("goblins you control" is an elided "creature" plus `CreatureSpecifier::Subtype`), so this is the
  same construction one row up the type line.
- **Two readings, not one, and which one applies is decided by the other specifiers.** Nothing in
  "tokens you control" narrows the type, so that is a permanent; but only a creature attacks or
  blocks [CR 506.3] and only a creature has power and toughness [CR 208.1], so "attacking tokens"
  and "tokens ... get +1/+1" are creatures. The creature reading is not reachable from the
  permanent one — `CreatureStateSpecifier` lifts into no other family and
  `rules/object_mods/creature_get_p_t*` is keyed on `CreatureActive` by design — so both families
  get the rules: `rules/specified_object/specified_permanent.rs` and the new
  `rules/specified_object/specified_creature/supertype_creature.rs`. A wording that admits both
  ("tokens you control have flying.") therefore has two derivations; that is ordinary grammar
  ambiguity, and both reductions are total, so neither can fail a card.
- Four rules per family, one per specifier placement, mirroring the four the spelled-out noun
  already has in each module ("<supertype>", "<supertype> <specifiers>", "<specifiers>
  <supertype>", "<specifiers> <supertype> <specifiers>"). The rules are keyed on
  `ParserNode::SupertypeSpecifier`, whose id does not depend on which supertype it holds, so all
  seven supertypes are covered by the eight rules rather than needing one rule each. Only "token"
  is written this way in the corpus today; the rule is about the word class, as the attributive
  reading in `supertype_specifiers.rs` is.
- Evidence: "tokens you control have flying.", "attacking tokens you control have deathtouch.",
  "tokens you control get +1/+1.", "whenever a token you control enters, draw a card." and
  "tokens you control have \"{t}: add {g}.\"" all parse end to end and none did before;
  "nontoken creatures you control have flying.", "goblins you control have haste.", "destroy target
  legendary creature." and "search your library for a basic land card." still do.
  Corpus 9854 -> 9871 cards (+17), 28807 -> 28839 abilities (+32), frontier +1671. The permanent
  reading alone was +14 cards and +26 abilities; the creature reading added the other +3 and +6.
- Iteration: 94

## D-111 · a land type an object is said to become is an object modification, and "in addition to its other types" is part of it
- Why: "<land> is/becomes a <basic land type>" is ~35 printings and none of them parsed — "enchanted
  land is a swamp." (Evil Presence), "target land becomes a swamp until end of turn." (Slimy Kavu,
  Kavu Recluse), "each land is a swamp in addition to its other land types." (Urborg, Tomb of
  Yawgmoth), "each land is a forest in addition to its other types." (Yavimaya, Cradle of Growth),
  "enchanted land becomes an island." (Convincing Mirage). All of them died on the article in front
  of the type, in the `A` group. The same sentence with a *color* complement has parsed since
  `object_set_colors.rs`: "enchanted land is black." is fine. Changing an object's types is the
  layer right above its colors [CR 613.1d, layers 4 and 5], so this is one more
  `ObjectMod` variant and one more rule module beside that one, not new plumbing.
- `ObjectMod::SetLandType(ObjectSetLandType)`, appended last for the reason `SetColors` was, plus
  `NodeKind::ObjectSetLandType` appended at the end of `NodeKind`, so no exported node kind id
  moves. Additive on both counts.
- **The node is an enum of two variants, `Replacing` and `InAdditionToOtherTypes`, because the
  phrase changes the game action and not just the prose.** A land type written on its own replaces
  the land types the object had and takes away the mana abilities that came with them [CR 305.7] —
  that is the whole point of Evil Presence — while "in addition to its other land types" says the
  object keeps them, which is the whole point of Urborg. A single node with the phrase consumed
  and dropped would read the first as the second, so the distinction is in the tree.
- The land-type phrase ("a swamp", "an island") is its own `ParserNode::ObjectSetLandType` rather
  than inlined into the verb rules. The id a rule is keyed on is the id of the *value* in the
  token, so one rule per land type is unavoidable; building the phrase once keeps that count from
  being multiplied by the four verbs and the three tail shapes, and gives "in addition to its other
  types" one place to attach. Two tails are generated, with and without the "land" that names the
  type line row, because the corpus writes both and they say the same thing.
- `in_addition_to_other_types()` is idempotent rather than a checked conversion: a reduction that
  can return `Err` fails the whole card, and applying the phrase to a modification that already
  carries it means no more than applying it once.
- Keyed on `ParserNode::PermanentActive` and the duration deliberately not consumed, both exactly
  as in `object_set_colors.rs`: "enchanted land", "each land" and "target land" all reduce to a
  permanent already, and "until end of turn" is closed above this node by
  `rules/player_action/generate_continuous_effect.rs`.
- What it does not reach: "becomes a plains or an island until end of turn." (1 printing) needs a
  disjunction over the type phrase, and "is the land type of your choice." / "is the chosen type"
  (the `The` group) is a different complement entirely — a chosen characteristic, not a named type.
- Evidence: the five cards above all parse end to end and none did before; "enchanted land is
  black.", "target land becomes black until end of turn." and "each land is black." still do.
  Corpus 9871 -> 9884 cards (+13), 28839 -> 28855 abilities (+16).
- Iteration: 94

## D-112 · a stack object state names a completed action, so "is" and "was" are one copula for it
- Why: "<spell> was <state>" is the single largest wording left in the `Be` group — "was kicked"
  alone is 261 printings (114 "this spell was kicked", 94 "it was kicked", 43 "this creature was
  kicked"), plus 20 "was bargained" and 3 "spell was foretold" — and none of it parsed. Three
  separate gaps held it: `rules/conditional/stack_object_has_state.rs` was one hand-written rule
  keyed on `CardState::Countered` alone, so the `Kicked` token (which already lexes, and whose
  `KickedState` node already exists) had no rule; the copula list only held the present tense;
  and "it" had no spell reading at all, only the permanent/creature/card/artifact/land/enchantment
  ones in `rules/object/*/previously_mentionned`-style rules.
- **The copula split is the design point.** `past_copula_id()` is declared next to `copula_ids()`
  in `rules/conditional.rs` but deliberately *not* folded into it: a `Condition*HasState` node
  carries no tense, so for a permanent state "is tapped" and "was tapped" would reduce to the same
  tree while describing two different moments, and the ones that matter ("return target creature
  to its owner's hand. if it was tapped, …") genuinely mean the earlier one. Only the stack object
  states may read the two copulas as one, and the reason is in the states themselves: `countered`,
  `kicked`, `bargained` and `foretold` each name an action already taken on the spell, so "this
  spell is countered" and "if this spell was kicked" assert the same thing — that the spell carries
  that state — whichever copula the text picks. The reduction therefore matches `Be { .. }` with
  the tense left free, and the rule table is what decides which tenses reach it.
- The module is now table-driven over (state × copula), the shape
  `conditional/permanent_has_state.rs` already uses, so a new stack object state is one arm of
  `stack_object_state()` plus one entry in `states`.
- **Additive tree change**: `StackObjectState` gains `Bargained(BargainedState)` and
  `Foretold(ForetoldState)`, appended after `Kicked`, with `NodeKind::StackObjectStateBargained`
  and `StackObjectStateForetold` appended at the very end of `NodeKind` so no exported node kind id
  moves. Bargain and foretell are additional casting costs asked after exactly the way kicker is
  ("if this spell was bargained, …"), so they belong in the same enum rather than in a node of
  their own. Both are hand-written like their two siblings rather than derived, to stay uniform
  with `CounteredState` and `KickedState`.
- **"it" gets the passive spell reading only.** `rules/object/spell.rs` grows one rule turning the
  pronoun into `Spell::PreviouslyMentionned` as a `SpellPassive`, matching what "that spell" and
  "those spells" already do. The active reading is not given: a spell the text acts upon is always
  named by a noun in the corpus ("counter that spell"), and every extra reading of a pronoun that
  common is paid for in table size on every card that writes "it".
- What it does not reach: **"if this creature was kicked" (43 printings)**, where the subject is
  the permanent rather than the spell — "this creature" reduces to a permanent and the state is a
  stack object state, so it needs either a permanent-subject arm whose meaning is "the spell that
  became this permanent", or P-005's wider object union. Also "if the kicker cost was paid",
  "for each time it was kicked" (8) and "the number of times ~ was kicked", which are counts rather
  than conditions.
- Evidence: "destroy target creature. if this spell was kicked, draw a card.", "when this creature
  enters, if it was kicked, destroy target land.", "counter target spell if it was kicked.",
  "if this spell was bargained, scry 2." and "if this spell was foretold, scry 2." all parse end to
  end and none did before; "if this spell is countered, draw a card." still does.
  Corpus 9884 -> 9958 cards (+74), 28855 -> 28946 abilities (+91) for the rule and the anaphor;
  the two new states are measured on top of that.
- Iteration: 95

## D-113 · "<player> control(s) <permanent>" states a control change and reduces to the same effect "gain control of" does
- Why: "you control enchanted <X>." is 41 printings (Annex, Spirit Away, Domineer, Control Magic's
  modern wording) and all of them failed in the `Dot` group, with the parse reaching the end of the
  ability and having nothing to close it with. The reason is instructive: the token sequence
  already *had* a reading — "you control enchanted land" reduces to a `PermanentActive`, the noun
  phrase "land you control" with the control specifier written in front — so the ability ended on a
  bare object with no statement around it. What was missing is the *sentence* reading, where "you"
  is the subject and "control" the verb.
- The rule goes in `rules/continuous_effect_kind/gain_control.rs`, whose module doc already named
  this wording as "the same statement by another route": a control change is a continuous effect
  [CR 613.1b, layer 2], and an aura that reads "you control enchanted creature" does nothing a
  "gain control of enchanted creature" wording would not. So it reduces to the same
  `GainControlEffect` and reaches a static ability through the same path, rather than getting a
  node of its own.
- Two rules, one per tense, because the subject decides which the text writes: "you control" is
  `Tense::BaseForm` and "the monarch controls" is `ThirdPersonSingularPresent`. That is the same
  pair `rules/conditional/player_control_permanent.rs` declares for the *condition* reading of the
  identical words ("as long as you control a Dragon"); the two never compete, because the condition
  is keyed on `PlayerPassive`/`PermanentPassive` and the effect on the active nodes.
- Neither the duration nor a "for as long as" tail is consumed, exactly as in the two
  "gain control of" rules above it.
- What it does not reach: "the monarch controls enchanted creature." (1 printing), where the
  subject is not a player reference the parser builds yet.
- Evidence: "you control enchanted land.", "you control enchanted creature." and "you control
  enchanted permanent." all parse end to end and none did before; "creatures you control get
  +1/+1.", "destroy all creatures you control.", "as long as you control a dragon, this creature
  gets +1/+1.", "gain control of target creature until end of turn." and "target player gains
  control of target creature." still do.
  Corpus 9964 -> 9984 cards (+20), 28952 -> 28988 abilities (+36).
- Iteration: 95

## D-114 · a characteristic the sentence names rather than spells out is still an object modification
- Why: "<object> is/becomes the chosen <characteristic>" and "<object> is/becomes the
  <characteristic> of your choice" are ~50 printings between them and none parsed — "this land is
  the chosen type." (Multiversal Passage), "this creature is the chosen color." (Alloy Golem),
  "enchanted land is the chosen color." (Shimmerwilds Growth), "{t}: target creature becomes the
  color of your choice until end of turn." (Tidal Visionary), "{t}: target land becomes the basic
  land type of your choice until end of turn." (Reef Shaman, Sea Snidd), "{1}: this creature
  becomes the creature type of your choice." All of them died on the article in the `The` group,
  which is where D-111 left off: that entry fixed the complement that *names* a type ("a swamp")
  and said in as many words that the chosen one was a different complement still missing.
- It is the same sentence `object_set_colors.rs` and `object_set_land_type.rs` read, so it reduces
  to one more `ObjectMod` variant rather than new plumbing, and the new module borrows their shape
  wholesale: keyed on `ParserNode::PermanentActive`, four verbs ("is"/"are" state the effect,
  "becomes"/"become" generate it), the complement built once as its own `ParserNode` so the four
  verbs share it, and the duration deliberately not consumed.
- **Additive tree change**: `ObjectMod::SetChosenCharacteristic(ObjectSetChosenCharacteristic)`,
  appended last for the reason `SetColors` and `SetLandType` were, plus
  `NodeKind::ObjectSetChosenCharacteristic` appended at the very end of `NodeKind`.
- **Only the characteristic reaches the tree, and that is not a loss.** Which color or which type
  the object becomes is not written on the card at all — the choice is made at the table — so a
  node holding `Characteristic` holds everything the text says.
- **The two determiners are two variants, because they say different things.** "the chosen color"
  points back at a choice an earlier ability already made ("as this creature enters, choose a
  color."), so the characteristic is fixed before the modification applies; "the color of your
  choice" makes the choice as the effect applies, which is why the same activated ability can be
  used twice for two different colors. One node with the determiner dropped would read Alloy Golem
  as Tidal Visionary. Hence `PreviouslyChosen` and `OfYourChoice`.
- The complement reading and the *specifier* reading of the same three words ("creatures of the
  chosen type", `chosen_characteristic_specifiers.rs`) are kept apart by the preposition: the
  specifier is introduced by "of" or "with" and the complement by nothing at all.
- `color_setting_verbs()` and `type_setting_verbs()` were byte-identical and a third copy would
  have been worse, so the list is hoisted to `rules/object_mods.rs` as
  `characteristic_setting_verbs()` and all three modules call it. No rule changes shape.
- What it does not reach: "becomes the color **or colors** of your choice" (7 printings), which
  needs a plural complement phrase; "is the chosen type **in addition to** its other types"
  (8 printings), which needs the tail `ObjectSetLandType` carries; and the activated-ability form
  with no duration at all ("{1}: this creature becomes the creature type of your choice.") — that
  one fails for a reason that predates this entry, since "{1}: this creature becomes blue." and
  "{1}: this creature becomes a swamp." fail the same way, on a generated continuous effect with
  no duration to close it.
- Evidence: the six wordings above parse end to end where a duration is present and none did
  before; "enchanted creature is black.", "target land becomes a swamp until end of turn.",
  "creatures you control of the chosen type get +1/+1.", "each land is a swamp in addition to its
  other land types." and "target creature becomes blue until end of turn." still do.
  Corpus 9984 -> 10008 cards (+24), 28988 -> 29019 abilities (+31).
- Iteration: 95

## D-115 · a keyword ability that gates an ability writes that ability after an em-dash

- Why: "boast", "exhaust" and "max speed" grant nothing on their own. Each one restricts when the
  ability the card then spells out may be used -- boast only after this creature attacked, exhaust
  only once, max speed only while the vehicle's speed is maxed [CR 702.142, 702.179, 702.184] --
  so the keyword and the ability it gates are one ability, written with an em-dash between them.
  100 printings between them (max speed 40, exhaust 42, boast 18) and every one of them died on
  the dash in the `LongDash` group, because the only rule any of those three keywords had was the
  generated "<keyword>" rule that reads the bare word and stops.
- The node was already there: `ability::KeywordAbility` carries both a `keyword` and an `ability`,
  and `standalone::keyword_to_abilities` fills the second with an empty spell ability and a
  `/* Fixme */` beside it, which every other keyword rule inherits. This is the first rule that
  puts a real ability in it, which is what that child is for. **No tree change.**
- The em-dash is the same separator `rules/ability.rs` already reads between a saga's chapters and
  its ability and between an ability word and its ability, so the new rule is their third sibling
  in shape; it lives under `rules/keyword_ability/` rather than beside them because what it
  produces is a `KeywordAbility`, not an `Ability`.
- One rule per keyword, generated over a written-down list, for the two reasons
  `keyword_ability/cost.rs` gives for `COST_KEYWORD_ABILITIES`: the Earley table keys a terminal
  on `Idris::id()` so "boast" and "exhaust" are two different terminals, and `mtg_data` carries no
  "gates an ability" metadata, so the set is vocabulary that has to be spelled out. Keying the
  rule on every standalone keyword instead would have read "flying — draw a card." as an ability,
  a shape no card writes.
- What it does not reach: "visit — …" (49 printings), which is an Attraction's ability word and
  does not lex at all yet; "start your engines!" (the line that usually precedes "max speed"),
  which is a keyword ability with a trailing exclamation mark and no rule; and the flavour words
  some cards write in the same position ("intangibility — …", "fear gas — …"), which are not
  keywords at all.
- Evidence: "max speed — {t}: add {r}{r}.", "max speed — this creature gets +1/+2.",
  "exhaust — {3}: put a double strike counter on ~.", "boast — {1}{r}: this creature deals 1
  damage to any target." and "boast — draw a card." all parse end to end and none did before;
  "flying", "exhaust" on its own, "landfall — draw a card." and "i, ii — create a treasure token."
  still do.
  Corpus 10228 -> 10247 cards (+19), 29355 -> 29407 abilities (+52).
- Iteration: 96

## D-116 · an em-dash introduces a keyword ability's cost when that cost is not purely mana

- Why: Oracle text writes the cost of a keyword ability right after the keyword when it is mana
  ("equip {2}", "cumulative upkeep {1}", "flashback {1}{u}") and after an em-dash when it is
  anything else ("equip—pay 3 life.", "cumulative upkeep—sacrifice a creature.",
  "buyback—sacrifice a land.", "escalate—discard a card.", "madness—discard a card."). The cost
  phrase itself already parsed -- "equip pay 3 life." and "cumulative upkeep sacrifice a creature."
  both reduced end to end before this entry -- so the *only* thing between those ~115 printings
  and a parse was the dash. They are the second of the two families in the `LongDash` group.
- The dash is punctuation: it separates the keyword from the cost and says nothing neither of
  them already says. So it is read as the head of the cost phrase it introduces, one rule
  "—<cost>" is that cost, in a new `rules/cost/dashed_cost.rs`. **No tree change.**
- **Why one rule at the cost level rather than a dashed twin per keyword.** Twenty-four modules
  under `rules/keyword_ability/` consume a general `ParserNode::Cost`, and
  `keyword_ability/cost.rs` generates the same shape over thirty more keywords; a dashed variant
  of each is fifty-four near-identical rules, and the keyword node each of them builds would have
  to be rebuilt in the twin. Reading the dash into the cost leaves every one of those rules and
  every node they build exactly as it was. `ward.rs`, `reinforce.rs` and `suspend.rs` are the
  proof of the alternative: each hand-writes a second dashed copy of its own rule, and those three
  were the only keywords whose dashed spelling parsed.
- Those three hand-written rules are **left where they are**. They now have a second derivation of
  the same node, which the Earley table may pick either way; both reductions are total so neither
  can fail a card, and the two trees differ only in whether the `Cost`'s span covers the dash.
  Deleting them is tidier and is not a tree change, but it is a change with nothing to gain.
- **What this over-generates, and why it is harmless.** A leading em-dash is now allowed anywhere
  a cost is: "— {t}: draw a card." would read as an activated ability. No card writes a cost after
  a dash except after a keyword, and where a dash does precede something costlike the extra
  derivation is a `Cost` node with nothing above it to consume it -- a saga's "I, II — Create a
  Treasure token." and an ability word's "landfall — draw a card." both still parse as they did,
  because neither rule reads a cost. The price is table entries, not wrong readings.
- What it does not reach: the dashed wordings whose *cost* has no reading yet, which is most of
  what is left in the family -- "cumulative upkeep—put a -1/-1 counter on this creature." (the
  cost dies on `Put`), "escape—{1}{r}, exile two other cards from your graveyard." (32 printings;
  `Escape` is not in `COST_KEYWORD_ABILITIES` *and* "exile <n> cards from <zone>" is not a cost),
  "morph—return a bird you control to its owner's hand.", "squad—exile four cards from your
  graveyard.". Those are the `Exile` and `Put` groups, not this one.
- Evidence: "equip—pay 3 life.", "equip—sacrifice a creature.", "equip—{2}, pay 2 life.",
  "buyback—sacrifice a land.", "flashback—{1}{u}, pay 3 life.", "kicker—sacrifice a land.",
  "madness—discard a card.", "echo—discard a card." and "escalate—discard a card." all parse end
  to end and none did before; "equip {2}", "morph {2}{u}", "ward {2}", "ward—discard a card.",
  "suspend 4—{1}{u}", "reinforce 2—{1}{g}", "{t}, pay 3 life: draw a card.",
  "i, ii — create a treasure token." and "landfall — draw a card." still do.
  Corpus 10247 -> 10280 cards (+33), 29407 -> 29467 abilities (+60).
- Iteration: 96

---

## D-117 · a "can't" clause is a node of its own, so a shared subject can forbid several deeds at once

- Why: "this creature can't attack or block." (Pacifism, Mogg Flunkies, Vigean Hydropon, Arrest,
  Bound in Silence, Luminous Bonds, …) writes the subject once and the modal once, then
  enumerates the verbs they govern. Both halves already parsed on their own -- "this creature
  can't attack." and "enchanted creature can't block." reduce end to end -- so the only thing
  missing was the enumeration. It is the head of the `Or` error group: 39 printings of
  "can't attack or block." exactly, plus "… this turn." (6), "… until your next turn." (4),
  "… alone." (8) and ~30 "… unless <condition>" tails that need their own readings.
- The shape copied is the one the trigger side already uses for the same English.
  `rules/deed/shared_subject.rs` reads "whenever ~ blocks or becomes blocked" by giving the
  second alternative no subject of its own: it names the anaphoric "previously mentionned"
  creature, and `one_among_deeds` splices the alternatives into a single `Deed::OneAmong`. The
  "can't" side now does exactly that, in the active voice:
  `rules/deed/active_shared_subject.rs` builds the bare "attack", "block" and "be blocked" as
  `DeedActiveFormSharedSubject`, and `one_among_deeds` -- made generic over the deed form, since
  the splicing never looked at the voice -- is reused rather than copied.
- **Two new `ParserNode` variants, no tree change.** `DeedActiveFormSharedSubject` is the
  active-form twin of the existing `DeedPassiveFormSharedSubject`. `DeedCantHappen` is the
  clause itself: the three "<active creature> can't <verb>" rules now merge into it, one rule
  wraps it into the `DeedCantHappenEffect` that was built inline before, and one rule reads
  "<forbidden deed> or <shared subject deed>". Naming the clause is what makes the enumeration
  **one** rule over every verb instead of one rule per pair of verbs, and it is why adding a
  fourth "can't <verb>" later gets the "or" form for free.
- **Why not at the effect level.** A rule keyed on `[ContinuousEffectKind, Or, …]` would match
  every continuous effect, and its reduction would have to return `Err` for the ones that are
  not a forbidden deed -- which fails the whole card, not just that derivation. Keying on
  `DeedCantHappen` makes the restriction part of the rule's id, so no reduction can fail.
- `DeedActiveFormSharedSubject` is consumed by that one rule only, so a bare "block" can never
  stand as a deed on its own, the same guarantee the passive twin's doc comment states.
- "<active creature> can't attack" is new here: it existed only in `modify_rules_effects.rs` on
  the `CreaturePassive` subject, which cannot feed the enumeration. "this creature can't attack."
  therefore now has two derivations of the same meaning, as "this creature can't block." already
  did between that module and this one; both reductions are total, so neither can fail a card.
- What it does not reach: "can't attack or block **alone**." (8), the "**unless** …" tails (~30),
  and "can't attack or block**, and** its activated abilities can't be activated." (31) -- all
  three fail after the enumeration, on `Alone`, `Unless` and `And`, which are separate readings.
- Evidence: "this creature can't attack or block.", "enchanted creature can't attack or block.",
  "this creature can't block or attack.", "this creature can't attack or be blocked.",
  "this creature can't attack or block this turn." and "creatures you control can't attack or
  block." all parse end to end and none did before; "this creature can't block.",
  "this creature can't attack.", "enchanted creature can't attack.",
  "this creature can't be blocked." and "whenever ~ attacks or blocks, draw a card." still do.
  Pacifism and Vigean Hydropon now parse whole.
- Iteration: 97

---

## D-118 · a player can be named without a count, so it can be an alternative under a shared "target"

- Why: "~ deals 2 damage to target player or planeswalker." is 137 printings, "… to target
  opponent or planeswalker." another 42, and "… to target creature or player." the 2 pre-modern
  ones P-004 left as residue -- 181 printings of one construction, and the biggest measured head
  of the `Or` error group. "target creature or planeswalker" and "any target" already parsed end
  to end; the *only* difference in the ones that failed is that one alternative is a player.
- Why they failed. `rules/object_kind/damage_receiver_kind.rs` already had the one among
  (`[DamageReceiverKind, Or, DamageReceiverKind]`), and its own comment states the design: "the
  alternatives sit below the quantifier, because 'target creature or planeswalker' picks one
  target among two kinds, not one target per kind". `SpecifiedCreature` and
  `SpecifiedPlaneswalker` are kinds that carry **no count**, which is what lets one "target"
  govern both. The player alternative had nothing to be: `DamageReceiverKind::Player` holds a
  whole `ActivePlayerReference`, which carries its own count, so a bare "player" under a shared
  "target" had no node at all and the parse died on `Or`.
- The change, which is **additive**: a new node `player::PlayerKind<Q> { specifiers:
  Option<Specifiers<PlayerSpecifier<Q>>> }` -- it is `player::SpecifiedPlayer` minus the `count`
  -- plus `NodeKind::PlayerKind` and a `DamageReceiverKind::PlayerKind(ActivePlayerKind)`
  variant, both **appended last** so that no existing exported id moves. Two rules in the new
  `rules/player_kind.rs` read the bare nouns ("player" with no specifier, "opponent" with the
  same `OpponentSpecifier` the counted `rules/player.rs` reading builds), and one
  `[PlayerKind] => DamageReceiverKind` in `damage_receiver_kind.rs` lets them into the
  enumeration.
- **Hand-written, not `#[derive(Node)]`.** The derive's struct path emits
  `children.push(&self.field as &dyn Node)` for every field, and `Option<Specifiers<…>>` is not
  a `Node`: it needs the `none_node()` arm that `SpecifiedPlayer::children` already writes. The
  derive cannot express an optional child, so `specified_player.rs` was copied instead -- which
  is also the model for the manual `Idris` impl a generic node needs.
- **Why not distribute the quantifier** (`DamageReceiver::OneAmong([target player, target
  planeswalker])`): it would need no new node and it would parse, but it contradicts the design
  the one among rule's own comment states, and extracting the count back out of a
  `PlayerReference` would mean a reduction that returns `Err` on every variant but
  `SpecifiedPlayer` -- which fails the whole card, not just that derivation.
- `PlayerKind` is produced only from the two bare nouns and consumed only by the damage receiver
  kind, so a bare "player" can never stand as a player reference on its own: the counted wordings
  keep going through `PlayerActive`. "target player" does now have a second derivation (the
  quantifier plus kind rule of `rules/object/damage_receiver.rs`, next to that module's
  `[PlayerActive] => DamageReceiver`), but both reductions are total, so that is ambiguity, not a
  regression.
- Evidence: "~ deals 2 damage to target player or planeswalker.", "~ deals 3 damage to target
  opponent or planeswalker." and "~ deals 1 damage to target creature or player." all parse end
  to end and none did before; "~ deals 2 damage to target creature or planeswalker.",
  "~ deals 2 damage to any target.", "~ deals 3 damage to target player." and "~ deals 2 damage
  to target opponent." still do. Corpus 10315 -> 10387 cards (+72), 29514 -> 29601 abilities
  (+87); the `Or` group fell from 364 to 252 abilities.
- Iteration: 98

---

## D-119 · a step and a phase are one node, so every instant reading is written once over both

- Why: `rules/instant.rs` keyed all seven of its readings on `Token::Step`, which forced them to
  be *generated once per step* -- and left `Token::Phase` with no rule at any level. So "at the
  beginning of your upkeep" (1243 printings) parsed and "at the beginning of your first main
  phase" (65) died on `PrecombatMain`, along with "your second main phase" (32), "your next main
  phase" (6) and "your precombat <phase>" (3). Nothing about the sentence changes between the
  two: a step and a phase are the same kind of thing to everything that reads a time, one
  discrete slice of a turn.
- The change: a new `ParserNode::StepOrPhase`, built from either token family by the two
  generated rules of the new `rules/time/step_or_phase.rs`, and consumed by every rule in
  `rules/instant.rs`, which is now a flat list of eight rules instead of seven families
  generated over `all_steps`. No tree change at all -- `RecurrentInstant.step_or_phase` and
  `IncomingNextStepOrPhase.step_or_phase` were already
  `boseiju_tree::ability_tree::time::StepOrPhase`, which is exactly the union the parser was
  missing; the rules had been writing `StepOrPhase::Step(...)` by hand and the `Phase` variant
  of that enum had no producer.
- The eighth rule is what the lift was for: "the beginning of **<player>'s** <step or phase>" --
  "at the beginning of each player's upkeep, that player mills a card." It is the head of the
  `Player` error group at 85 printings, with "each opponent's upkeep" (42), "each player's end
  step" (23), "each player's draw step" (13), "each opponent's end step" (7) and "each player's
  first main phase" (5) behind it. The owner is written out in front of the step instead of
  being the "your" or the "each" the other rules read, so the player reference goes straight
  into the instant's owner -- the same shape the "the <step> on <player>'s turn" rule in the
  same module already used for the same possessive.
- `StepOrPhase` is produced only from the two bare terminals and consumed only by the instant
  rules, so nothing else in the grammar changes shape; the rules that read `Token::Step` outside
  this module still see the token, since lifting a token into a node does not remove it from the
  stream.
- What it does not reach: "each player's" does not yet reduce to a `PlayerPassive`, because
  `rules/quantifier.rs` gives `CountSpecifier::All` an *active* reading only -- so "that
  player's upkeep" parses and "each player's upkeep" still dies on `ApostropheS`, which is the
  next step and is a quantifier gap rather than an instant one. The 58 printings of "the
  beginning of the next **turn's** upkeep" are a turn possessive, not a player one, and need
  their own reading.
- Evidence: "at the beginning of your first main phase, draw a card.", "… your second main
  phase …" and "at the beginning of that player's upkeep, draw a card." all parse end to end and
  none did before; "at the beginning of your upkeep, …", "… of your end step, …", "… of each
  upkeep, …", "… of the end step, …", "… of your next upkeep, …", "at the beginning of combat on
  your turn, …" and "… on each opponent's turn, …" still do. Corpus 10387 -> 10398 cards (+11),
  29601 -> 29619 abilities (+18).
- Iteration: 98

---

## D-120 · "each" has a passive reading too, so a described set can be the subject of a trigger

- Why: `rules/quantifier.rs` gave `CountSpecifier::All` -- the token "each" and "all" lex to --
  an **active** reading only, so every rule that reads a described rather than acted-upon set
  stopped dead in front of it. With D-119 in place that was the one thing standing between the
  `Player` group's head and a parse: "at the beginning of **that** player's upkeep, draw a
  card." worked and "at the beginning of **each** player's upkeep, …" died on `ApostropheS`,
  because the instant's owner is a `PassivePlayerReference` and "each player" could only ever
  reduce to a `PlayerActive`. "at the beginning of combat on each opponent's turn, …" -- the
  example in that module's own doc comment -- was failing for exactly the same reason.
- **One new variant, `PassiveQuantifier::All(All)`**, appended last so no existing quantifier id
  moves, plus the one rule that builds it. The variant rather than a reuse of
  `PassiveQuantifier::Any`: "each player's upkeep" is every player's upkeep taken one at a time,
  which is what `ActiveQuantifier::All` already means on the active side, and collapsing it into
  "any" would throw that away in the one place the tree can still record it. The elided owner of
  "the beginning of **the** end step" stays `Any` -- there the text names no set at all, which
  is a different thing (D-074).
- Why it is not narrower: the gap is in the quantifier, not in the instant. Spelling it inside
  the possessive-instant rule instead would have hidden a general grammar fact in one wording,
  and the corpus shows the same word doing passive duty elsewhere -- "each opponent's turn",
  "each player's end step", "each player's draw step". Both readings of the token now exist side
  by side, which gives "each <noun>" two derivations wherever both an active and a passive
  quantifier fit; both reductions are total, so that is ambiguity, not a regression.
- Evidence: "at the beginning of each player's upkeep, …", "… each opponent's upkeep, …",
  "… each player's end step, …", "… each player's first main phase, …" and "at the beginning of
  combat on each opponent's turn, …" all parse end to end and none did before; "destroy each
  creature.", "at the beginning of each upkeep, …", "at the beginning of your upkeep, …" and
  "whenever a creature dies, draw a card." still do. Corpus 10398 -> 10408 cards (+10), 29619 ->
  29642 abilities (+23), and the parse frontier moved 6758 further than D-119 alone.
- Iteration: 98

---

## D-121 · an article-less plural is a grammar fact of every object family, in both voices

- Why: MTG writes a described set either with a determiner ("each creature", "a wall", "target
  player") or with a bare plural and no determiner at all ("creatures you control", "walls",
  "players"). The parser had the bare-plural reading for six object families -- permanent,
  creature, artifact, enchantment, land, spell -- in the **active** voice only, none at all for
  cards, and none at all for players. The asymmetry was not recorded anywhere and reads as an
  accident of order: each family's implicit-"all" rule was written when some rule needed the
  acted-upon reading, and nothing had yet needed the described one. The same accident is the one
  D-120 found one level down, in `PassiveQuantifier` itself.
- The change: each family's `[<SpecifiedX>] => XActive` rule now has a `[<SpecifiedX>] => XPassive`
  twin, cards get both twins (they had neither), and `rules/player.rs` gets the pair for the bare
  "players". All eight carry the count the same way the active ones already did: `All` on a span
  empty at the start of the noun, because no word in the text carries the count. No tree change --
  `PassiveQuantifier::All` is D-120's variant and every `XReference` is already generic over the
  quantifier.
- Why it is general and not per-wording: the bare plural is the *subject* in "players can't gain
  life." and "cards in graveyards lose all abilities.", the *object* of a preposition in "can't be
  blocked by walls." and "can't be blocked by creatures with flying.", and the thing a trigger
  describes in "whenever players finish voting". One rule per family covers all three positions,
  which is what a determiner-less noun phrase means; spelling it into any one of those rules would
  have hidden the same fact eight times.
- What it costs: a bare noun now has two derivations wherever both voices fit, so the grammar is
  measurably more ambiguous -- "creature" alone is both an `XActive` and an `XPassive`. Every one
  of the reductions is total, so that is ambiguity and not a regression (AGENT.md's rule: only a
  reduction that can return `Err` fails a card). Corpus time did not change noticeably.
- Evidence: "this creature can't be blocked by walls.", "… by creatures with flying.", "… by
  white creatures.", "… by artifact creatures." and "players can't gain life." all parse end to
  end and none did before; "cards in graveyards lose all abilities." now reaches "graveyards",
  the article-less plural *zone*, instead of dying at the first word. Corpus 10431 -> 10566 cards
  (+135), 29695 -> 29903 abilities (+208).
- Iteration: 99

## D-122 · a copied permanent is a kind of created token, the way a predefined subtype is

- Why: `CreatedTokenKind` had exactly two readings -- `NewToken`, a token the text describes in
  full ("create a 2/2 red warrior token"), and `PredefinedToken`, a token the *rules* describe and
  the text names by subtype alone ("create a treasure token"). "create a token that's a copy of
  target creature" is the third way MTG describes a token and the parser had no node for it at
  all: the effect spells out no power and toughness, no colour and no type line, because [CR
  707.2] says a copy takes its copiable values from the object it copies. So the reference to the
  copied permanent *is* the whole description, exactly as the subtype is for a predefined token --
  the same shape, one level of indirection further out.
- The change: a new `CopiedPermanentToken { copied: ActivePermanent }` struct node, a
  `CreatedTokenKind::CopiedPermanent` variant holding it, and a `NodeKind::CopiedPermanentToken`
  appended last so no existing id moves. Both are additive; `CreatedTokenKind` is `derive(Node)`,
  so the variant needed no `children`/`display`/`Spanned` arm.
- Why the copied object is a *permanent* and not a card or a generic object: every wording in the
  corpus copies something on the battlefield -- "a copy of target creature", "a copy of this
  creature", "a copy of target artifact or creature", "a copy of target creature you control".
  `Permanent<Q>` already carries `OneAmong` for the "artifact or creature" alternatives,
  `SelfReferencing` for "this creature" and "~", and `PreviouslyMentionned` for "it", so one child
  of that type covers all of them with no further rule.
- What it costs: the copied reference is active-voice only. A passive reading ("a token that's a
  copy of a creature you control" would need one) does not occur in the corpus, and adding it
  later is the same additive move D-121 made for the object families.
- Evidence: "create a token that's a copy of target creature." (Spitting Image, Quasiduplicate,
  Rally the Galadhrim and 100-odd printings), "{3}, {t}: create a token that's a copy of ~."
  (Myr Propagator) and "create a token that's a copy of target artifact or creature." (Stolen
  Identity) all parse end to end and none did before. "create a token that's a copy of target
  artifact, creature, or land." (Relm's Sketching) now reaches the comma, which is the separate
  three-way `OneAmong` gap. Corpus 10566 -> 10593 cards (+27), 29903 -> 29943 abilities (+40).
- Iteration: 100

## D-123 · exiling a zone is exiling every card it holds, so it reuses the move the text can spell out

- Why: "exile target player's graveyard." puts a *zone* where the deed's grammar expects an
  object. A zone is not a game object and nothing can move it [CR 400.1], so the sentence is an
  abbreviation: what moves is every card the zone holds. The parser already had the long form --
  "exile all cards in target player's graveyard." parses end to end and builds
  `MoveCard { card: all cards with a zone specifier, from: anywhere, to: exile }` -- so the
  question was whether the short form gets a node of its own or rebuilds the long form's.
- The change: no tree change at all. One rule in `rules/deed/move_card.rs`,
  `"exile" <ZoneReference> => DeedMoveCardActive`, whose reduction assembles the same
  `CardReference` the long wording produces: count `All`, kind `CardKind::Card` with no
  qualification, and the zone turned into the `ZoneSpecifier` that "in <zone>" would have made.
  Both elided nodes span nothing at the start of the zone phrase, because no word in the text
  carries either. `from` is the zone itself rather than `Anywhere`: unlike "exile that card.",
  this wording does say where the cards come from.
- Why rebuilding beats a new node: a consumer that wants to know what a card does should not have
  to learn two spellings of one effect. Ravenous Trap and "exile all cards in target player's
  graveyard" are the same effect, and a `DeedExileZone` node would have made them two shapes that
  every later reader has to unify again. The abbreviation is a fact about the *English*, not about
  the game, so it belongs in the reduction.
- What it costs: the rule is active-voice only, which is all the corpus writes -- a zone is never
  the described subject of an exile. And "exile" now predicts a `ZoneReference` as well as a card
  and a permanent, so the grammar is more ambiguous at that position; the reduction is total, so
  that is ambiguity and not a regression.
- Evidence: "exile target player's graveyard." (Ravenous Trap, Tormod's Crypt, Angel of Finality,
  Remorseful Cleric), "exile that player's graveyard." (Go Blank), "exile target opponent's
  graveyard." (Elspeth's Nightmare), "exile all opponents' graveyards." (Phyrexian Scriptures) and
  "exile each opponent's graveyard." all parse end to end and none did before. Corpus 10593 ->
  10603 cards (+10), 29943 -> 29962 abilities (+19).
- Iteration: 100

## D-124 · "that's ..." is the postfix spelling of a specifier set, so the clause is transparent

- Why: Magic writes a quality either in front of the noun ("target black or red creature") or
  behind it as a contracted relative clause ("target creature that's black or red"). The two say
  the same thing, and every object family already reads the postfix position -- "<kind>
  <specifiers>" is the shape that gives "target creature you control" and "target card in your
  graveyard", and "destroy target creature black or red." already parses today. What was missing
  was only the clause's opening words, so the whole `that's` half of the `ApostropheS` group
  (134 of the 246 abilities in it) died at the apostrophe on a construction whose body the
  grammar could already read.
- The change: no tree change. One rule per family in each family's own `*_specifiers.rs` --
  artifact, card, creature, enchantment, land, permanent, spell -- reducing "that's
  <specifiers>" to the same specifiers node. The three words carry no quality of their own, so
  the rule is transparent and the reduction just hands the child back.
- Where the shared part lives: `rules/object_specifiers/relative_clause.rs`, which declares **no
  `rules()`** and is therefore not a rule module -- it only hands out the left-hand side. That
  keeps the invariant that a rule lives in the module named after the node it produces (seven
  different nodes here, so there is no one module that could own them) without writing the token
  sequence seven times. `non_specifiers.rs` is the precedent for the split: one module for the
  shared piece, the lifting written per family.
- Why three openers and not one: a predicate noun takes an article -- "that's a wolf", "that's an
  artifact" -- while a predicate adjective or participle does not -- "that's black or red",
  "that's attacking", "that's tapped". So `RelativeClauseOpener` has `Bare`, `WithA` and `WithAn`,
  and the article is swallowed with the rest of the scaffolding.
- What it costs: the result's span is the specifiers' span, not the clause's. `Specifiers` takes
  its span from the specifiers it holds, so recording the three extra words would mean rebuilding
  every specifier underneath; the existing transparent rules ("<creature specifier>" ->
  `Specifiers::Single`) already do the same.
- Evidence: "destroy target creature that's black or red.", "… that's a wolf.", "… that's
  attacking.", "… that's a fungus or saproling.", "… that's an artifact.", "sacrifice a permanent
  that's tapped.", "exile target card that's in your graveyard." and "exile target creature or
  planeswalker that's black or red. scry 1." (Devout Decree) all parse end to end and none did
  before. The rest of the group now dies *past* the clause, on an unrelated gap each time: "one
  or more colors" (`Color`), "costs {1} less to cast" (`Cost`), "not historic" (`Not`), "the
  second spell cast this turn" (`Ordinal`). Corpus 10603 -> 10606 cards (+3), 29962 -> 29965
  abilities (+3), frontier +704 -- a frontier move, which is the shape of a fix that lands one
  step short of the end of its sentences.
- Iteration: 100

## D-125 · a forbidden deed can name the slice of the turn it is forbidden in

- Why: "~ doesn't untap during your untap step." is 212 of the 255 abilities in the `DoNot`
  group, and it has three parts the grammar had none of. Two were plain gaps -- "doesn't" had no
  rule anywhere, and untap was not among the verbs `deed_cant_happen.rs` could forbid -- but the
  third is a design question: the "during ..." tail is not decoration. "Doesn't untap during your
  untap step" forbids *one* untap per turn and lets every other untap through, which is the whole
  difference between Grim Monolith and a permanent that can never untap at all, so a tree that
  dropped the clause would be saying something false.
- The change, additive: `DeedCantHappenEffect` gains a second child,
  `restricted_to: Option<Instant>`, `None` for every wording that names no slice of the turn
  ("target creature can't block this turn."). The node drops `derive(Node)` and hand-writes its
  `Node` impl, because the derive has no reading for an `Option<T>` child -- `Blocks`,
  `TriggerCondition` and every other node with an optional child is hand-written for the same
  reason, and they are the shape this one copies (a `none_node()` dummy terminal in `children`,
  " none" in `display`).
- Why `Instant` and not a new "time window" node: `RecurrentInstant` already records a step or
  phase and whose it is and nothing else -- the "beginning of" in "at the beginning of your
  upkeep" is scaffolding the node never kept -- so "your untap step" was already expressible, and
  `IncomingInstant::NextStepOrPhase` is already the one-shot "your next untap step". Inventing a
  second family for the same two facts would have made every later reader unify them again. What
  it costs is that the tree does not distinguish the *instant* a step begins from the *window* it
  spans; nothing in the corpus turns on that today, and `Instant` was already carrying both
  readings before this entry.
- The phrase itself: six rules in `rules/instant.rs`, which is the module that builds both
  instant nodes. They are the possessive phrase the five "the beginning of ..." rules already
  read *inside* themselves, with nothing around it -- "your <step>", "their <step>",
  "<player>'s <step>" and the three "next" variants. `PlayerPassive` covers every owner the
  corpus writes ("its controller's", "their controllers'", "that player's"), so the three
  possessive forms are all of them. Bare "their" gets a `PlayerReference::Them` owner, the same
  reference `rules/player.rs` gives the pronoun "them": the possessive names no noun because the
  subject of the sentence already settled whose steps they are.
- Where the tail is read: over the *finished* `DeedCantHappen`, one rule per instant family,
  the way `deed/move_card.rs` writes "under <player>'s control" over a finished move. So every
  "can't" and "doesn't" wording takes the clause for free rather than needing a variant each.
- The auxiliary: "can't" and "doesn't" differ only in whether the deed was a choice to begin
  with -- a creature *can't* attack because a restriction forbids declaring it, a permanent
  *doesn't* untap because the untap step's turn-based action skips it. Neither distinction
  reaches the tree, so `deed_cant_happen.rs` is now generated once per auxiliary
  (`Cant`, `DoNot` base form for plural subjects, `DoNot` third person singular) instead of
  growing a parallel "doesn't" family. The cost is a handful of rules for combinations English
  never writes ("doesn't be blocked"); they are unreachable rather than wrong, and the gain is
  that any future "doesn't <verb>" wording works the day its verb does.
- The verb: "<active permanent> doesn't untap" builds the same `Untap` deed "untap target land."
  builds, seen from the untapped permanent's side. The subject is a permanent and not a creature
  because the corpus forbids untapping to lands, artifacts and the enchanted permanent alike, and
  every one of those already reduces to `PermanentActive`.
- Evidence: "this artifact doesn't untap during your untap step." (Grim Monolith, Battered Golem,
  Phyrexian Ironfoot), "islands don't untap during their controllers' untap steps." (Choke, Back
  to Basics, Root Cage), "enchanted creature doesn't untap during its controller's untap step."
  (Paralyzing Grasp, Dehydration, Inertia Bubble), "lands you control don't untap during your
  next untap step." (Bontu's Last Reckoning), "lands target player controls don't untap during
  their next untap step." (Mana Vapors, Exhaustion) and "creatures target player controls don't
  untap during that player's next untap step." (Misstep) all parse end to end and none did
  before. The `DoNot` group is empty afterwards. Corpus 10606 -> 10729 cards (+123), 29965 ->
  30138 abilities (+173), frontier +12771.
- Iteration: 101

## D-126 · "leaves the battlefield" is its own deed, mirroring "enters the battlefield"

- Why: 171 of the 248 abilities in the `Left` group say "leave(s) the battlefield" -- "when this
  creature leaves the battlefield, create a food token.", "whenever another permanent leaves the
  battlefield, put a +1/+1 counter on ~." -- and the grammar had no reading for it at all, while
  "enters the battlefield" has had its own deed since the beginning.
- The change, additive: new node `deed::ltb::LeavesTheBattlefield`, a new `Deed::Ltb` variant, a
  `DeedNodeKind::LeavesTheBattlefield` appended last so no existing deed kind id moves, a
  `ParserNode::DeedLtb`, the rule module `rules/deed/ltb.rs` and the two lifts every passive deed
  needs (`passive_deeds.rs` into `DeedPassiveForm`, `shared_subject.rs` for the subjectless
  "enters **or leaves the battlefield**").
- Why not a `MoveCard`: a leave-the-battlefield wording never says where the permanent went, and
  that is the point of it -- "when ~ leaves the battlefield" fires whether the permanent was
  destroyed, exiled, bounced or sacrificed [CR 603.6c], which is exactly what distinguishes it
  from "when ~ dies" and "when ~ is put into a graveyard". A `MoveCard` with an unsaid
  destination would have recorded a fact the text does not state. So the node is the mirror of
  `EntersTheBattlefield` down to its single `PassivePermanent` child: nothing makes a permanent
  leave on purpose, so there is no active voice to carry.
- What the lexer gave for free: "leave", "leaves", "leaving" and the past "left" are one untensed
  `AmbiguousToken::Left`, shared with the direction of "choose left or right". So the rule needs
  no per-tense generation, unlike "enters", and the zone is what keeps the two readings apart --
  a direction is never followed by "the battlefield". There is no bare "<permanent> leaves" to
  match the bare "<permanent> enters", because the corpus writes the zone every time.
- What it costs: "one or more cards leave your graveyard" (Stonebound Mentor) is the same verb
  over a *card* and a non-battlefield zone, and is not covered -- the subject is a card reference
  and the destination is a `ZoneReference`, which is a second node rather than a second rule. It
  is a handful of printings; the battlefield is where the wording lives.
- Evidence: "when this creature leaves the battlefield, sacrifice a land." (Goblin Firebug,
  Servant of Volrath, Zoo Escapees), "whenever another permanent leaves the battlefield, put a
  +1/+1 counter on ~." (Super Shredder), "whenever one or more permanents you control leave the
  battlefield, scry 1." (Nefarious Imp), "when this creature enters or leaves the battlefield,
  create a food token." (Brandywine Farmer) and "when enchanted creature leaves the battlefield,
  draw a card." all parse end to end and none did before. Corpus 10729 -> 10770 cards (+41),
  30138 -> 30196 abilities (+58), frontier +5966.
- Iteration: 101

## D-127 · the equip keyword ability can name the quality it attaches to

- Why: 13 abilities in the `ManaSymbol` group are "equip <quality> <cost>" -- "equip elf {2}",
  "equip human {1}", "equip legendary creature {3}", "equip creature token {1}", "equip
  planeswalker {1}", "equip soldier {w}" -- and the grammar had exactly one equip rule, `Equip
  Cost`, so every one of them died on the mana symbol after the noun. CR 702.6e makes the quality
  part of the keyword: "equip [quality] [cost]" means "[cost]: attach this permanent to target
  creature that has [quality] you control", so the noun is a parameter of the keyword, not a
  separate clause.
- The change, additive: one new child on `EquipKeywordAbility`, `quality:
  Option<SpecifiedPermanent>`, appended after `cost` so the existing child keeps its index, plus
  the rule `Equip SpecifiedPermanent Cost` in `rules/keyword_ability/equip.rs`.
- Why `SpecifiedPermanent`: it is the same node `rules/keyword_ability/enchant.rs` reads for the
  subject of an aura, and for the same reason -- the quality is written as a bare noun with no
  quantifier of its own. One node covers a subtype ("elf"), a supertype and type together
  ("legendary creature"), a card type alone ("planeswalker") and a token ("creature token")
  without a rule per wording.
- Why `Option` rather than a second node: most equipment names no quality at all ("equip {3}" is
  the overwhelming majority), and an `EquipWithQuality` node would have duplicated the cost child
  and the `ExpandedKeywordAbility` variant to say one word more. The optional child is the shape
  `deed::blocks::Blocks` already uses for its optional blocked creature, down to the
  `TreeNodeDummyTerminal::none_node()` in `children` and the `" none"` in `display`.
- What is deliberately not in the node: the implicit "target ... you control" of CR 702.6e.
  `enchant` builds the implicit target because the aura's subject *is* the object it attaches to;
  equip's quality is a restriction on an object the written text never names, and the activated
  ability that would own that target is the `ability:` placeholder every keyword rule still
  leaves. Recording "you control" would have been a fact the text does not state.
- What it does not cover: "equip shaman, warlock, or wizard {1}" (Robe of the Archmagi) still
  fails, on the comma -- a disjunction of three subtypes does not reduce to a `SpecifiedPermanent`
  yet. That is the `Comma` group's problem, not equip's, and the rule picks it up for free once
  the disjunction reduces.
- Evidence: "equip elf {2}", "equip human {1}", "equip legendary creature {3}" and "equip {0}"
  all parse; corpus numbers in the iteration-102 NOTES entry.
- Iteration: 102

## D-128 · "<keyword> <number>—<cost>" is one node shape, not one node per keyword

- Why: 20 abilities in the `NumberLiteral` group are a keyword followed by a number, a long dash
  and a cost -- "awaken 3—{4}{u}{u}" (15), "impending 4—{1}{u}{u}" (5) -- and the grammar had no
  reading for the shape except the one `rules/keyword_ability/reinforce.rs` hard-codes for
  reinforce alone. A scan of the corpus for `<word> <digit>—{` finds exactly four keywords in it:
  suspend, reinforce, awaken and impending, so the shape is small and closed.
- The change, additive: new node `keyword_ability::NumericCostKeywordAbility`, a
  `KeywordAbilityNodeKind::NumericCost` and an `ExpandedKeywordAbility::NumericCost` variant both
  appended last so no existing id moves, and the rule module
  `rules/keyword_ability/numeric_cost.rs` registered in its parent's `mod` list and `rules()`.
- Why one node for the family rather than `AwakenKeywordAbility` and `ImpendingKeywordAbility`:
  the node keeps the keyword itself as data, which is what `NumericKeywordAbility` and
  `CostKeywordAbility` already do for the one-parameter shapes. Those two are the siblings this
  completes: number only, cost only, and now both. A keyword-specific node would have been three
  files to say what the keyword token already says.
- What the node does not record: what the number *means*. Awaken's counts the +1/+1 counters the
  awakened land gets, impending's counts the time counters the permanent enters with; neither
  reading is on the card, so the node holds the number the text wrote and nothing more -- the
  same line `NumericKeywordAbility` draws for "modular 2" and "dredge 3".
- Why reinforce and suspend stay out of the keyword list: each owns a rule module already, and a
  second rule over the same token sequence would give those cards two complete parses. The same
  exclusion `numeric.rs` and `cost.rs` document.
- Evidence: "awaken 3—{4}{u}{u}" (Scatter to the Winds), "awaken 6—{6}{u}{u}{u}" (Part the
  Waterveil) and "impending 4—{1}{u}{u}" (Overlord of the Floodpits) all parse and none did
  before. Corpus numbers in the iteration-102 NOTES entry.
- Iteration: 102

## D-129 · a card in a zone gaining an ability is its own continuous effect, `CardGainsAbilitiesEffect`

- Why: "each creature card in your graveyard has unearth {2}{b}." (Sedris, the Traitor King),
  "land cards in your graveyard have dredge 2." (The Necrobloom) and "each land card in your hand
  has cycling {r}." (Tectonic Reformation) had no node to land in. The subject parses on its own
  already -- `rules/object/card.rs` reduces every one of them to a `ParserNode::CardActive` -- and
  the verb is the same "has/have/gains" `rules/object_mods/creature_has_ab.rs` has always parsed.
  What stopped them is that those rules build an `ObjectModsEffect`, whose `object` field is an
  `object::ActivePermanent`, and a card in a graveyard, a hand or a library is not a permanent.
- P-005 asked to *widen* that field to a union of permanent, card and spell. That is structural
  and needs the user, it has been open and unanswered since iteration 94, and four iterations in
  a row deferred the whole `Have` group on it. It is also not necessary: the same wall was hit
  three times before (D-062, D-066, D-067) and the answer every time was a **sibling node**, which
  is additive and is the worker's to make. This is the fourth instance of that answer and the
  second one in the same family as D-067, so it is now the house pattern rather than a judgement
  call: an existing node's field is never widened to admit a new subject; the new subject gets its
  own node next to it.
- What, all additive: `ability_tree::card_mods::CardGainsAbilitiesEffect { card: ActiveCard,
  abilities: AbilityTree }`, a `NodeKind::CardGainsAbilitiesEffect` appended last, a
  `ContinuousEffectKind::CardGainsAbilities` variant appended last, a
  `ParserNode::CardGainsAbilitiesEffect`, `rules/card_mods.rs` (three rules, one per verb)
  registered in `rules.rs`'s `mod` list and its `rules()` vec, and the one-element lift to
  `ContinuousEffectKind` in `rules/continuous_effect_kind.rs`. Nothing existing changed type.
- The node holds only the gained abilities, not a `HeapArrayVec<ObjectMod>`, for the reason D-067
  gives for the player one: the other modifications an object can take -- power and toughness,
  colors, types -- are characteristic changes over a permanent on the battlefield [CR 613.1,
  layers 4 to 7], and a card in a graveyard has none of them to change. Reusing `ObjectMod` would
  have let the tree say "cards in your graveyard get +1/+1".
- **Known ambiguity, deliberately accepted.** `rules/object/card.rs` lifts every `PermanentActive`
  to a `CardActive`, so "creatures you control have flying." now has two derivations: the
  `ObjectModsEffect` it has always had, and a `CardGainsAbilitiesEffect` over the lifted subject.
  Both are valid readings of the sentence -- a permanent is represented by a card -- so neither
  reduction can fail, and AGENT.md's rule applies: an overlapping rule is not a regression, only a
  reduction that can return `Err` is. The alternative was to key the rule on a "card in a zone"
  node that does not exist, which would have meant inventing a second card subject to say what the
  zone specifier already says. If the ambiguity ever needs settling, the place to settle it is the
  lift in `object/card.rs`, not here.
- Evidence: Sedris, the Traitor King, The Necrobloom, Tectonic Reformation, Molecule Man,
  Rhet-Tomb Mystic and Deeproot Historian all parse end to end and none did before; "creatures you
  control have flying." and "you have shroud." still parse. Corpus: 10874 -> 10884 cards,
  30350 -> 30363 abilities, frontier 1828473 -> 1829340.
- Iteration: 103
- Second half, same decision, second commit: `spell_mods::SpellGainsAbilitiesEffect { spell:
  ActiveSpell, abilities: AbilityTree }`, with its own `NodeKind` and `ContinuousEffectKind`
  variant appended last and `rules/spell_mods.rs` keyed on `ParserNode::SpellActive`. "spells you
  cast have ripple 4." is the same sentence over the third subject family, and
  `rules/object/spell.rs` already reduces both the bare plural and the specified form to a
  `SpellActive`. Unlike the card one this adds **no** ambiguity: nothing lifts a permanent or a
  card to a spell, so `SpellActive` is reachable only from spell grammar.
- Why two nodes rather than one node over a `Permanent | Card | Spell` subject enum, which is what
  P-005 floated: the subject is not the only thing that differs. `ObjectModsEffect` carries a list
  of `ObjectMod`s because a permanent can be modified several ways at once; these two carry an
  ability tree and nothing else. A shared node would have had to carry the union of both, which is
  the `HeapArrayVec<ObjectMod>` objection above with an extra variant on top. Three small nodes --
  card, spell, player -- say exactly what each subject can be given.
- The three verbs are now generated from one `rules::ability_gaining_verbs()` on the `rules`
  module rather than a fourth copy of the array. `player_mods.rs` reads it from there too;
  `object_mods/creature_has_ab.rs` keeps its own, which predates it and which its own doc comment
  points at.
- Evidence for the spell half: Thrumming Stone, Chief Engineer, The First Sliver, Silverquill
  Lecturer, Cast Through Time, Hunting Velociraptor and Teval, Arbiter of Virtue all parse end to
  end and none did before. Corpus after both halves: 10874 -> 10898 cards, 30350 -> 30384
  abilities, frontier 1828473 -> 1830291.

## D-130 · counters sitting on a permanent are a condition of their own, `ConditionPermanentHasCounters`

- Additive tree change: a new `Condition` variant, a new `NodeKind`, and the node behind them.
- `Condition` had eight variants and none of them could say "it has a +1/+1 counter on it".
  `ConditionPermanentHasState` is the closest, but its `state` is a
  `state::PermanentState` -- the tapped/untapped family -- and the counters on a permanent are
  not one of its states: they are a piece of game state of their own [CR 122.1]. That is the
  same call D-109 already made one level down, where "creature with a +1/+1 counter on it"
  became a `CounterSpecifier` rather than a variant of the `*CharacteristicSpecifier` enums.
  This node is the predicative form of that specifier, and it is spelled the same way:
  `ConditionPermanentHasCounters { permanent: PassivePermanent, amount: Number, counter }`.
- The amount is a whole `Number` for the reason the specifier gives: the article in "has a
  +1/+1 counter on it" is the same "one" the rest of the grammar reads, so "has two +1/+1
  counters on it" and "has three or more time counters on it" are one condition with a
  different count instead of three shapes. `rules/number/english_numbers.rs` already turns "a"
  and "an" into `FlatNumber { number: 1 }`, and `bounded_numbers.rs` already turns "three or
  more" into an `OrMoreNumber`, so the count side needed no new rule at all.
- `rules/conditional/permanent_has_counters.rs` generates the rule over every
  `terminal::Counter`, both tail pronouns ("on it" / "on them") and both present tenses of "to
  have" ("has" / "have"), the way `counter_specifiers.rs` generates over counters and pronouns.
  The tense is part of the token's id, hence one rule per tense rather than an or-pattern.
- **"had" is deliberately left out.** `conditional.rs`'s own `past_copula_id` says why: a
  condition node carries no tense, so reading `Tense::SimplePast` into the same node would make
  "if it had a +1/+1 counter on it" (a dies-trigger, evaluated on last known information) and
  "if it has a +1/+1 counter on it" the same tree. That is ~8 abilities left on the table; the
  honest fix is a tense on the condition, which is a change to existing nodes and so not mine.
- Also left out: "has no +1/+1 counters on it" and bare "has counters on it". Neither is about
  this node -- "no" does not reduce to a `Number` anywhere in the grammar and neither does the
  absent article, so both fail identically in the *specifier* position too ("destroy target
  creature with no +1/+1 counters on it" does not parse either). Whoever makes "no" a number
  gets both for free.
- Evidence: Lightwalker, Ainok Artillerist, Sigiled Contender, Baloth Pup and Promising
  Duskmage's siblings all parse end to end and none did before; the fronted form ("as long as
  it has a +1/+1 counter on it, this creature has flying.") and the if-form ("destroy target
  creature if it has three or more -1/-1 counters on it.") parse too. Corpus:
  10898 -> 10921 cards, 30384 -> 30436 abilities, frontier 1830291 -> 1834427.
- Iteration: 104

## D-131 · "more than <number>" is its own number node, `MoreThanNumber`

- Additive tree change: a new `Number` variant, a new `NodeKind`, and the node behind them.
- "more than one" lexes as `EnglishComparison::More`, `EnglishComparison::Than` and a number
  literal, and no rule read that sequence, so 91 printings of "can't be blocked by more than one
  creature" / "can't cast more than one spell each turn" / "no more than two creatures can
  attack" had no number to count with.
- Why not `OrMoreNumber { minimum: n + 1 }`, which would have needed no new node: the increment
  is arithmetic the text does not write, and it is not always writable -- the bound can be an
  `XNumber` ("more than X"), where there is no literal to add one to. "one or more" admits one
  and "more than one" does not, so they are two numbers, the way "up to three" and "three or
  more" are. The field is named `exceeded` rather than `minimum` to say that the bound itself is
  out.
- The rule goes in `rules/number/bounded_numbers.rs`, next to "up to <number>", "<number> or
  less" and "<number> or more", which are the other three ways the grammar bounds a count. It is
  the first `rule!` in that file; the four rules around it are still written the long way.
- Not done, and the reason: "no more than two creatures" is the same bound read from above
  ("up to two"), but every ability that uses it is a combat restriction -- "no more than one
  creature can attack each combat" (Silent Arbiter, Dueling Grounds, Crawlspace) -- and that
  sentence has no parse with any count in it: "up to two creatures can attack each combat."
  fails on `Can` too. The number is not what is blocking those eight abilities. Likewise
  "fewer than three" / "less than seven" exist (about 30 printings between them) but most of
  their occurrences are characteristic comparisons ("if its mana value is less than X"), not
  counts of a noun, so the mirror node wants measuring before it is written.
- Evidence: Bristling Boar, Charging Rhino, Norwood Riders, Stalking Tiger, Huang Zhong,
  Familiar Ground and Challenger Troll all parse end to end and none did before. Corpus, on top
  of D-130: 10921 -> 10937 cards, 30436 -> 30458 abilities, frontier 1834427 -> 1835744.
- Iteration: 104

## D-132 · a disjunction of more than two permanent kinds is the comma list oracle text writes

- No tree change: `PermanentKind::OneAmong` already holds a `HeapArrayVec` of alternatives, and
  the two-way "<kind> or <kind>" rule already built it. What was missing is the only way oracle
  text writes *three* alternatives: a comma list closed by a serial comma and "or" -- "destroy
  target artifact, enchantment, or land.", "tap target artifact, creature, or land.", "enchant
  artifact, creature, or planeswalker". Two rules in
  `rules/object_kind/permanent_kind.rs` cover it: "<kind>, <kind>" for the inner separators and
  "<kind>, or <kind>" for the last one, where the comma is glue on the conjunction.
- The existing "or" reduction pushed its two sides into a fresh `OneAmong` unconditionally, which
  would have made "artifact, enchantment, or land" the nested `OneAmong[OneAmong[artifact,
  enchantment], land]` -- a two-way choice whose left branch is a two-way choice, which is not
  what the sentence says. All three rules now go through one `one_among_permanent_kinds` helper
  that appends to a list already open on the left, so the three alternatives come out flat. The
  helper is `rules/object/creature/one_among.rs`'s `one_among_creatures` applied to the kind
  enum, overflow error included -- twelve alternatives is `MAX_CHILDREN_PER_NODE`, and the
  longest list in the corpus is four.
- The comma rule does overlap the comma that separates clauses, so an ability that writes two
  permanent kinds either side of one ("sacrifice a creature, destroy target land") now has a
  second derivation. Both reductions succeed on any input the rule matches, so by AGENT.md's
  test this is an ambiguity and not a regression; the corpus run agrees.
- Evidence: Mind Games, Reclaiming Vines, Planar Disruption, Orim's Thunder and the rest of the
  "target artifact, creature, or land" family parse end to end and none did before. Corpus, on
  top of D-130 and D-131: 10937 -> 10996 cards, 30458 -> 30534 abilities, frontier
  1835744 -> 1842164 -- the largest of the three fixes this session.
- Iteration: 104

## D-133 · "it's a land card" is a condition of its own, `ConditionCardIsOfKind`

- Additive tree change: a new `Condition` variant (appended last), a new `NodeKind`, and the
  node behind them, `conditional::ConditionCardIsOfKind { card: PassiveCard, kind: SpecifiedCard }`.
- The sentence is the one that follows every "reveal the top card of your library": "if it's a
  land card, put it onto the battlefield" (Explorer's Scope), "if it's a creature card, put it
  onto the battlefield" (Call of the Wild, Zoologist), "if it's a nonland card, you may pay 2
  life" (Wand of Denial). **55 abilities of the `Comma` group** are that wording and none of
  them had any parse: the parse died on the comma that closes the conditional clause, because
  the clause itself had no rule.
- Why not the existing `ConditionCreatureMatchSpecifier`, which reads the same words: that node
  tests a `PassiveCreature` against a bare `CreatureSpecifier`, and it has to -- "if it's a
  Goblin" writes its predicate with no noun at all, so the only thing the grammar can build
  there is the subtype specifier. A card predicate always names a type ("a **land** card", "a
  **nonland** card", "a **creature** card"), which is a whole `SpecifiedCard`: kind and
  specifiers together, and the same noun phrase the sentence writes. Squeezing it into the
  creature node would have meant either widening `CreatureSpecifier` or losing the kind, and
  the two conditions say different things about different objects.
- The rule consumes the article itself rather than leaving it to the quantifier rules. "a land
  card" on its own already reduces to a counted `CardPassive`, so reading the predicate that way
  would have made the condition "<card> is <one card>" -- a comparison of two card references
  rather than a test of kind. Both articles are generated over ("a land card" but "an artifact
  card") and both copulas ("is" and the "'s" contraction oracle text actually uses), which is
  four rules in `rules/conditional/card_is_of_kind.rs`.
- Not done, and the next thing in the same sentences: **"otherwise, ..."**. 12 of the 55 are
  "reveal the top card of your library. if it's a land card, put it onto the battlefield.
  otherwise, put it into your graveyard." -- one ability, three sentences -- and the third has
  no rule, so those twelve still fail, now on `Otherwise` instead of `Comma`. The other 43 are
  reachable.
- Evidence: "reveal the top card of your library. if it's a land card, put it onto the
  battlefield.", "if it's a creature card, you gain 1 life.", "if it's an artifact card, ...",
  "if it is a nonland card, ..." and "if that card is a land card, ..." all parse and none did
  before; "destroy target creature. if it's a goblin, you gain 1 life." still parses through the
  creature condition. Corpus: see the NOTES entry for iteration 105.
- Iteration: 105

## D-134 · a subtype in front of "permanent" is a specifier, `PermanentSubtypeSpecifier`

- Additive tree change: a new node type,
  `object::specified_object::PermanentSubtypeSpecifier`, a new `NodeKind` variant for it, and a
  new `PermanentSpecifier::Subtype(..)` variant that holds it. Nothing was removed or reordered
  beyond the alphabetical insert in `NodeKind`, whose ids are computed and never written down.
- The wording is the one every Mercenary and Rebel tutor uses: "search your library for a
  **Mercenary permanent card** with mana value 2 or less, put it onto the battlefield, then
  shuffle." (ten Cateran/Mercenary cards, ten Ramosian/Rebel cards, plus "dragon permanent card",
  "spirit permanent card", "merfolk/goblin/elf/snow permanent card" and "aura permanent"). The
  same sentence with "artifact permanent card" parses end to end, and has for a long time:
  `PermanentSpecifier` has `Supertype` ("legendary permanent"), `Color` ("red permanent") and
  `Type` ("artifact permanent"), and had no subtype variant at all. That one missing variant was
  the whole gap -- **26 abilities**, nearly all of them whole abilities that complete once it is
  there.
- Why a specifier and not a kind. "destroy target Mercenary" reads the subtype *as* the noun:
  `specified_creature::creature_specifiers` turns the bare subtype token into a
  `SpecifiedCreature` with an elided "creature" kind. That reading cannot be reused here, because
  "Mercenary permanent" already has its noun -- "permanent" -- and a reference carries one kind.
  So the subtype has to attach as a specifier, in exactly the position English puts it: in front
  of the noun, where the existing "<specifiers> <kind>" rules already look for one.
- Why the new node keeps the family rather than flattening. A subtype belongs to exactly one card
  type, so naming one says two things at once: this permanent has that subtype, and therefore it
  also has that card type. Which of the five families the word came from is what carries the
  second half, so `PermanentSubtypeSpecifier` is an enum over the five per-family structs the rest
  of the tree already uses (`ArtifactSubtypeSpecifier`, `CreatureSubtypeSpecifier`,
  `EnchantmentSubtypeSpecifier`, `LandSubtypeSpecifier`, `PlaneswalkerSubtypeSpecifier`) -- one
  unnamed child each, so `#[derive(Node)]` takes it with no hand-written `children` or `display`.
- Cost, measured because the previous handover asked for it: the rules are generated one per
  subtype per family, because the id a rule is keyed on is the id of the *value* in the token and
  not of the token family -- about 400 new rules in
  `rules/object_specifiers/permanent_subtype_specifiers.rs`, the same shape `type_specifiers.rs`
  uses for card types. **It does not cost corpus time.** `dev/harness/check.sh` takes 4m45s with
  these rules and 4m51s with the commit reverted out of the working tree, measured back to back
  on the same machine; AGENT.md's "~1 minute" is simply not what the harness costs here.
- Evidence: "destroy target Mercenary permanent.", "destroy target Aura permanent.", "destroy
  target Equipment permanent." and the whole Cateran Overlord ability parse end to end and none
  did before; "destroy target artifact permanent." and "search your library for a legendary
  permanent card, ..." still parse. Corpus: 11059 -> 11084 cards, 30620 -> 30649 abilities.
- Iteration: 106

## D-135 · a zone change can be an ability cost, `AtomicCost::MoveCard`

- Additive tree change: one new variant, `cost::AtomicCost::MoveCard(MoveCardPassive)`, holding
  the move deed the tree already has. Nothing removed, nothing reordered; the derived `Node` gives
  it its child and the only hand-written line is its `display_node` arm, like its seven siblings.
- The wording is a third of the `Exile` error group: "{1}{g}, exile two cards from your graveyard:
  create a 2/2 green bear creature token." (Bearscape), "{t}, exile a card from your graveyard: add
  one mana of any color." (Molt Tender), "{4}{u/r}, exile this card from your graveyard: draw two
  cards, then discard a card." (Maestros Initiate), "{t}, exile this artifact: ..." (Aeon Engine,
  Sentinel Totem, The Stasis Coffin), and the Elemental Incarnation cycle's
  "evoke—exile a red card from your hand." (Fury, Grief, Solitude, Subtlety, Endurance).
- Why a cost variant and not a reuse of an existing one. `AtomicCost` is the gate between costs
  and imperatives -- its own doc comment says so -- and it names each cost by the deed that pays
  it: `Discard`, `Sacrifice`, `Tap`, `RemoveCounters`. A zone change is a deed in that same family
  and had no variant, which is why `DeedMoveCardPassive` existed as a `ParserNode` with nothing
  building it and nothing consuming it but the generic `DeedPassiveForm` reduction.
- Why `MoveCard` and not `Exile`. Exile is where these costs happen to send the card, but it is
  the deed's `to` zone and the deed already carries it. "Put a card from your hand on the bottom
  of your library" is the same cost with another destination, so naming the variant after the
  destination would need a second variant for every zone. The variant is named after the deed.
- The two rules that build the deed, in `rules/deed/move_card.rs`, are the passive twins of the
  two active exile rules next to them, and follow `sacrifice.rs`'s split exactly: the cost and the
  imperative are spelled the same, the passive reading is the one that reduces to an `AtomicCost`
  and the active one the one that reduces to a player action, and the surroundings pick.
  "exile <passive card>" takes `from: Anywhere` because the source zone is written inside the card
  phrase; "exile <passive permanent>" takes `from: TheBattlefield` because that is the only zone a
  permanent is in, both for the reasons the active rules already give.
- Evidence: Fury, Bearscape, Molt Tender, Vault Robber and Maestros Initiate parse end to end and
  none did before; Aeon Engine now fails on "reverse the game's turn order", past its cost.
- Iteration: 108

## D-136 · "other" inside a quantifier is carried by a parser-local node, `OtherActiveQuantifier`

- No tree change: nothing was added to `boseiju_tree`. The decision is about where the parser
  records a word that contributes to two different places in the tree at once.
- The wording. "another target creature" (405 in the corpus) and "two other target creatures"
  (~150) both say two things with one phrase: how many objects the sentence acts on, and that
  the source of the ability is not one of them. The count belongs on the object *reference*
  (`ActiveQuantifier::Target`) and the "other" belongs on the *noun* the reference wraps, as the
  `AnotherObjectSpecifier` the bare word "other" already builds in "other creatures you control
  get +1/+1."
- Why neither existing level could hold it. The quantifier rules see the words but produce a
  `QuantifierActive`, which has no room for a specifier. The object rules own the specifier list
  but it sits in front of the noun, and both wordings put "other" *before* the count -- so a
  specifier list can never reach it. The word order is the whole of the problem.
- What was done. `ParserNode::QuantifierActiveOther` holds an `OtherActiveQuantifier`, a
  parser-local pair of the active quantifier and the `Another` specifier. Two rules in
  `rules/quantifier.rs` build it, one per wording -- "another <quantifier active>" and
  "<number> other target" -- and one rule per object family consumes it and puts each half where
  it goes. That is 2 + 7 rules for two wordings over seven families, rather than 14 rules each
  repeating the same two decisions.
- Why parser-local and not a tree node, which is the precedent `SameModeAllowance` and
  `PlayerActionsInModal` set: both halves already have their place in the tree, and this node is
  only the pair on its way there. Nothing in the finished tree distinguishes "another target
  creature" from "one other target creature", which is right -- they are the same reference.
- Why "another" with a written count keeps the written count. "another" is "an" plus "other", and
  "target" is the only count the corpus writes after it; when the count is written the "an" has
  nothing left to say, so the determiner contributes only the "other". The uncounted reading,
  where "another" is the whole quantifier, is the older per-family rule and is untouched.
- Evidence: error group `Another`, 205 abilities, nearly all "<verb> another target <kind>", plus
  the "<n> other target" examples the `Target` group showed. "{t}: untap another target
  permanent.", "{1}, {t}: untap another target artifact.", "{g}: regenerate another target elf.",
  "untap two other target legendary creatures.", "destroy one other target creature." and
  "when this creature dies, return another target creature card from your graveyard to your hand."
  all parse end to end and none did before; "other creatures you control get +1/+1.",
  "whenever another creature enters, you gain 1 life." and "untap two target creatures." still do.
  Corpus: 11433 -> 11589 cards, 31048 -> 31257 abilities.
- Iteration: 109

## D-137 · "that targets <object>" is a spell specifier, `SpellSpecifier::Target(SpellTargetSpecifier)`

- The wording. Magic describes a spell by what it is aimed at with a relative clause behind the
  noun: "counter target spell that targets a creature." (Intervene, Confound), "counter target
  spell that targets a permanent you control." (Turn Aside, Rebuff the Wicked, Keep Safe),
  "whenever you cast a spell that targets ~, draw a card." (Gnarlback Rhino, Triton Fortune
  Hunter), "spells that target ~ cost {2} less to cast." (Spellwild Ouphe). The corpus writes
  "that targets"/"that target" about 110 times.
- Why a new specifier and not a reuse. Every other `SpellSpecifier` names a *characteristic* of
  the spell -- its colour, its mana value, its caster, its controller, a type it is not. What a
  spell targets is none of those: it is a relation to another object, and the only node that
  could have carried it, `CasterSpecifier`, holds a player and means the opposite relation.
  Squeezing "targets a creature" into `Caster` would say Intervene counters a spell *cast by* a
  creature.
- Why the specifier holds an enum over two references rather than one. The clause names either a
  permanent ("this creature" 53 in the corpus, "a creature" 18, "a creature you control" 8,
  "a permanent you control" 7) or a player ("you", "a player", 5 between them), and nothing else.
  `SpellTargetSpecifier` is an enum with one unnamed child per alternative -- `Permanent` and
  `Player` -- which is the shape `#[derive(Node)]` takes as is, so there is no hand-written
  `children`, `display` or `Spanned`.
- Why both alternatives are *passive* references. The object the clause names is only mentioned;
  the ability that reads the clause does not target it. Intervene targets the spell, not the
  creature the spell targets. `PermanentPassive` already subsumes the creature and artifact
  families (`rules/object/permanent.rs`), so one rule reads "this creature", "a creature",
  "a creature you control" and "a permanent you control" alike.
- Why two rules and not four. The lexer gives "target" and "targets" as the same token,
  `CountSpecifier(Target { span })`, with no tense and no plural marker. So "a spell that targets
  this creature" and "spells that target this creature" are token for token the same clause, and
  one rule per alternative covers the singular and the plural at once.
- Where the span comes from. The specifier takes its span from the reference it holds; "that
  targets" is scaffolding with nothing of its own to record, which is the same choice
  `rules/object_specifiers/relative_clause.rs` states for "that's <specifiers>".
- Evidence: error group `Target`, of which `--group Target` showed twelve of the first fourteen
  abilities were this one construction. Intervene, Outwit, Mistfolk, Turn Aside, Spellwild Ouphe
  and Gnarlback Rhino all parse end to end and none did before; "destroy target artifact or
  enchantment.", "whenever another creature enters, you gain 1 life." and "{t}: add {g}." still
  do. Corpus: 11589 -> 11653 cards, 31257 -> 31338 abilities.
- Not covered, and left for later: "counter target spell that targets you or a permanent you
  control." (Hindering Light) puts an or-list *across families* -- a player and a permanent --
  inside the clause, which no node in the specifier family can hold today.
- Iteration: 110

## D-138 · "that many"/"that much" is a number of its own, `Number::ThatMany(ThatManyNumber)`

- The wording. "whenever you gain life, draw that many cards." (Marina Vendrell's Grimoire),
  "whenever an opponent loses life, you gain that much life." (Exquisite Blood), "whenever an
  opponent loses life, that player mills that many cards." (Mindcrank), "whenever you gain life,
  put that many +1/+1 counters on ~." (Ageless Entity), "+1: discard up to three cards, then draw
  that many cards." (Jaya Ballard). The corpus writes the two spellings 830 times.
- It was a pure parser gap, not a lexer one. `boseiju_lexer` already gives both spellings as one
  token, `intermediate::Number::ThatMany`, because they are the same amount written for a count
  noun ("that many cards") and for a mass noun ("that much life"). Nothing in the parser
  consumed it and nothing in the tree could hold it.
- Why a new `Number` variant and not a reuse. `Number`'s variants each say *how the amount is
  computed*: a literal, a player's free choice, a count read off the board, X, a bound. This one
  says the amount is not computed here at all -- it is the one an earlier clause of the same
  ability named. `AnyNumber` is the closest in shape, and means the opposite in content.
- Why the node has no children. The amount it stands for is not written again where the words
  appear: it is the amount of the triggering event ("whenever you gain life") or of the clause
  before it ("discard up to three cards, then draw that many"). So there is nothing underneath
  to hold, exactly as for `AnyNumber`, and what it refers back to is read from the ability
  around it. Making it hold a copy of the earlier amount would be wrong as well as impossible:
  "that many" is the amount that *actually happened*, which "up to three" does not fix.
- Why one rule covers the whole group. Every deed that reads an amount already takes a
  `Number` -- "draw <n> cards", "you gain <n> life", "<player> mills <n> cards", "put <n> +1/+1
  counters on <permanent>", "~ deals <n> damage to <receiver>", "<player> loses <n> life" -- so
  reducing the token to a `Number` lets all of them read this wording with no rule of their own.
  That is why the group was 203 abilities flat across a dozen verbs and is answered by one rule
  in `rules/number/that_many_numbers.rs`.
- Evidence: error group `ThatMany`. Exquisite Blood, Vilis, Ageless Entity, Mindcrank, Sanguine
  Bond, Jackal Pup and Jaya Ballard all parse end to end and none did before; "{t}: add {g}." and
  "whenever another creature enters, you gain 1 life." still do. Corpus, over this iteration's two
  fixes together: 11589 -> 11763 cards, 31257 -> 31487 abilities.
- Not covered, and left for later: "twice that many" / "twice as much" / "three times as much"
  are their own tokens (`TwiceThatMany`, `ThriceThatMany`, 41 in the corpus) and still have no
  rule -- they are this number with a multiplier, and the honest shape is a multiplier on the
  node rather than three sibling variants. "sacrifice any number of lands, then add that much
  {c}." (Mana Seism) now gets past "that much" and fails on the mana symbol instead: an added
  amount of mana is not read as a `Number`.
- Iteration: 110

## D-139 · "<object> loses <ability>" is an object modification, `ObjectMod::LoseAbility` / `LoseAllAbilities`

- The wording. "all creatures lose flying." (Gravity Sphere), "enchanted creature loses flying."
  (Grounded), "{4}: ~ loses defender until end of turn." (Tidewater Minion), "target creature
  loses protection from black until end of turn." (Cephalid Snitch), "creatures lose all
  abilities." (Dress Down). The corpus writes "loses <keyword>" about 85 times and "lose(s) all
  abilities" 86.
- Why a modification and not a deed. Taking an ability away is a continuous effect over the
  object in the same layer as granting one [CR 613.1f], so it belongs where granting already
  lives: `ObjectModsEffect { object, modifications }`, whose `GainAbility` variant this mirrors.
  Nothing else had to change -- the duration wrapper ("until end of turn"), the activated-ability
  cost in front of it and the enchanted/target/all subjects were all already built by the rules
  around `creature_has_ab.rs`, which is why one rule completes five different sentence shapes.
- Why two variants and not one over a list. "loses all abilities" names no ability: it names the
  whole set, including abilities the object is granted later while the effect is on it. A
  `LoseAbility` holding an ability tree cannot say that, and a sentinel "empty list means all"
  would read "loses flying" and "loses all abilities" as the same tree with different contents.
  `ObjectLoseAllAbilities` therefore has no children, and `ObjectLoseAbility` carries the named
  one exactly as `ObjectGainAbility` does.
- Why two rules where `creature_has_ab.rs` needs three per shape. "lose" and "loses" are the same
  token, `AmbiguousToken::Lose`, with no tense, so a plural subject and a singular one read one
  rule. The gaining side needs one rule each for "have", "has" and "gains" because those are
  three tokens.
- Both new nodes are the first in the tree built through `#[derive(Node)]`'s **struct** path,
  which the agent guide flags as supported but untested. It works: `ObjectLoseAbility` gets
  `children`, `display` and `Spanned` from the declaration, and the no-child
  `ObjectLoseAllAbilities` renders as its bare label the way `AnyNumber` does by hand. The one
  thing to know is that the derive appends the colon to `label` itself, so the attribute must not
  carry one.
- Not covered, and left for later: the compound sentences in the same group mix a loss with
  something else and need the and-list, not another variant -- "this creature loses defender and
  gains flying." (Gargoyle Sentinel), "until end of turn, target creature loses all abilities and
  has base power and toughness 0/1." (Humble, Ovinize), "equipped creature gets +10/+10 and loses
  flying." (Colossus Hammer). "target creature loses all \"bands with other\" abilities"
  (Shelkin Brownie) is a third complement again, a *named class* of abilities.
- Evidence: error group `Lose`, whose whole visible remainder after this iteration's lose-life
  fix was this one construction. Gravity Sphere, Dress Down, Grounded, Tidewater Minion, Canopy
  Claws and Cephalid Snitch all parse end to end and none did before; "creatures you control get
  +1/+1.", "flying, vigilance" and "whenever another creature enters, you gain 1 life." still do.
  Corpus: 11790 -> 11818 cards, 31527 -> 31560 abilities.
- Iteration: 110

## D-140 · "<player> has <count>" is two conditions, `Condition::PlayerHasCards` / `PlayerHasLife`, over a new `ZoneReference::ImplicitOwnerZone`

- The wording. "{2}: draw a card if you have no cards in hand." (Idle Thoughts), "{2}, {t}: draw
  a card if you have seven or more cards in hand." (Scroll of Origins), "this creature gets +1/+2
  as long as you have one or fewer cards in hand." (Thresher Lizard), "this creature can't attack
  or block unless a player has no cards in hand." (Lupine Prototype), "this creature gets +2/+1 as
  long as an opponent has 10 or less life." (Ruthless Cullblade). The corpus writes "has/have
  <count> cards in <zone>" about 140 times and "has/have <count> life" about 60.
- **Why two conditions and not one.** They are the same sentence in English and two different
  things in the game. Cards somewhere are a countable set of objects, so the count that qualifies
  them is the noun phrase's own quantifier -- "no cards in hand" is the same phrase shape as "no
  creatures" in "you control no creatures". A life total is a single number on the player
  [CR 118.1] with no object to quantify, so there the amount has to be a child of its own.
  Forcing them into one node would mean either giving life a fake card reference or stripping the
  card reference down to a bare count and losing "four or more **creature** cards in your
  graveyard".
- **Why `ConditionPlayerHasCards` holds a whole `PassiveCard`** and no amount child. It is the
  card sibling of `ConditionPlayerControlsPermanent`, which holds a `PassivePermanent` and reads
  its count off the quantifier the same way. That is what makes the group one rule per tense
  rather than one rule per count: "no cards", "seven or more cards", "one or fewer cards", "a
  card", "four or more creature cards" and "no land cards" are all quantified card references the
  grammar already builds, and `rules/number/bounded_numbers.rs` already turns "or more" / "or
  fewer" into the bound.
- **Why a new `ZoneReference::ImplicitOwnerZone`.** Four fifths of the card wordings write the
  zone bare -- "cards in hand", not "cards in your hand" -- and nothing could read a bare
  `OwnableZone` as a zone reference, which is the whole reason the group was stuck: "cards in your
  hand" already reached the end of the ability and "cards in hand" died on the zone. `OwnedZone`
  cannot hold it, because its owner is an `ActivePlayerReference` and there is no owner written to
  put there. `AnyOwnerZone` is the wrong one even though its name fits: it means "a graveyard" /
  "any graveyard", where *which* zone is left to the rules and there is no owner to recover,
  whereas "in hand" has a definite owner that the clause around it supplies. So the honest shape
  is a third way of writing an ownable zone, with the zone named and the owner deliberately
  absent -- the same call `ThatManyNumber` (D-138) makes for an amount that is written elsewhere.
  The rule sits in `rules/zone.rs` next to the "a graveyard" and "any graveyard" rules and is
  generated over the same three zones.
- One consequence worth noting: the bare-zone rule reaches every zone reference, not only the
  ones under "in", so "hand" alone is now a zone reference anywhere a zone reference is expected.
  That adds derivations but cannot add failures -- no reduction in the family can return `Err` --
  and the corpus run shows a straight gain.
- **Not covered, and left for later.** "exactly seven cards in hand" and "at least 10 life" need
  `exactly` and `at least` as number tokens, which do not exist (3 and 8 abilities). "has more
  cards in hand than" and "has the most life" are comparisons between two players, a different
  node again (about 40 abilities). And "when you have 20 or more life, you lose the game."
  (Transcendence) still fails, on "have": a bare condition is not yet a *trigger* condition, which
  is the same wall "when you control no artifacts, sacrifice this creature." (Covetous Dragon)
  hits in the `Artifact` group.
- Evidence: error group `Have`. Idle Thoughts, Scroll of Origins, Ruthless Cullblade, Thresher
  Lizard, Lupine Prototype and Fool's Tome all parse end to end and none did before; "{t}: add
  {g}.", "whenever another creature enters, you gain 1 life." and "draw a card if you control no
  creatures." still do. Corpus: 11818 -> 11896 cards, 31560 -> 31653 abilities.
- Iteration: 111

## D-141 · "of their choice" names the chooser, `ChoiceSpecifier` on six specifier families

- The wording. "each player sacrifices a land of their choice." (Tremble), "each player
  sacrifices a creature of their choice." (Innocent Blood), "target player sacrifices a permanent
  of their choice." (Misguided Rage), "each opponent sacrifices a creature of their choice with
  flying." (Clip Wings), "each opponent sacrifices an artifact or enchantment of their choice."
  (Tribute to the Wild). The corpus writes "of their choice" 369 times, "of your choice" 241 and
  "of an opponent's choice" 14.
- Why a specifier, even though it restricts nothing. A creature of their choice is any creature:
  the clause does not narrow the set, it says whose pick the passive quantifier in front of the
  noun stands for. It is a specifier anyway because that is where the oracle text puts it -- it
  sits in the specifier list with the rest ("a creature of their choice **with flying**"), it
  conjoins with the noun's own or-list ("a creature or enchantment of their choice"), and the
  alternative, a chooser child on every deed whose object is picked, would have to be added deed
  by deed and still could not be written after the noun. The doc comment on the node says this
  outright so the next reader does not take it for a restriction.
- Why it carries a player reference rather than nothing. The chooser is nearly always the subject
  of the clause, written as the anaphoric "their", and is then the player the deed already names;
  "of an opponent's choice" is the wording that makes it worth recording, so the node holds a
  `PassivePlayerReference` and the two rules build the same two anaphors the zone rules read,
  `PlayerReference::Them` for "their" and `PlayerReference::You` for "your".
- Why six families. It follows `ZoneSpecifier` exactly: built once in
  `rules/object_specifiers/common_specifiers.rs`, then a one-element mapping rule per family into
  `CreatureSpecifier`, `PermanentSpecifier`, `LandSpecifier`, `ArtifactSpecifier`,
  `EnchantmentSpecifier` and `CardSpecifier`, each gaining a `Choice` variant appended last. Those
  are the six families the corpus writes the phrase on.
- Not covered, and left for later: "of an opponent's choice" (14) needs `<player passive> 's`
  in front of "choice", which is a third rule in the same file. "the color of your choice", "a
  creature type of your choice" and "a source of your choice" (about 150 together) are the same
  phrase on things that are not objects and have no specifier list to join.
- Evidence: error group `Their`, which `--group Their` showed to be this one construction all the
  way down -- every one of its first 24 abilities is "<player> sacrifices <object> of their
  choice". Tremble, Innocent Blood, Diabolic Edict, Crack the Earth, Simplify and Clip Wings all
  parse end to end and none did before; "{t}: add {g}." still does. Corpus: 11896 -> 11985 cards,
  31653 -> 31764 abilities.
- Iteration: 111

## D-142 · "when <condition>" is a state triggered ability, `TriggerConditionKind::State`

- The wording. "when you control no artifacts, sacrifice this creature." (Covetous Dragon), "when
  there are no cards in your graveyard, you lose the game." (Immortal Coil), "when this creature
  has flying, sacrifice it." (Floodgate), "when you have 20 or more life, you lose the game."
  (Transcendence), "when there is no monarch, you become the monarch." (The Spear of Bashenga).
  The clause after "when" is a *state* of the game, not something that happens.
- Why a new variant rather than an `Event`. CR 603.8 calls these state triggered abilities and
  gives them their own firing rule: the ability triggers as soon as the condition is true and does
  **not** trigger again until the condition has been false in between. An event fires once per
  occurrence. Flattening a state into `TriggerConditionKind::Event` would record the two as the
  same thing and lose the only fact a consumer needs to schedule them, so `State(Condition)` is
  its own variant, appended last so no existing variant id moves, with the rule quoted in its doc
  comment.
- Why it reuses `Condition` whole. Every one of these clauses is a sentence the conditional family
  already builds after "if": `ConditionPlayerControlsPermanent`, `ConditionPlayerHasLife`,
  `ConditionCreatureHasState` and the rest. The only thing missing was the reading of "when" in
  front of one, so the rule is a single `When` + `Condition` -> `TriggerCondition` in
  `rules/triggered_condition.rs`, next to the `When` + `Event` rule it mirrors, and the trailing
  comma is left to `rules/triggered_ability.rs` as it already is for every other trigger
  condition.
- The ambiguity it introduces, and why it is harmless. `rules/conditional/event_happens.rs`
  reduces a bare `Event` to a `Condition`, so every ordinary "when <event>, …" now has a second
  derivation of its trigger condition as a state. No reduction in either family can return `Err`,
  so this changes only which of two valid trees is rebuilt; the corpus run cost no measurable
  extra wall clock. Narrowing the rule to the condition kinds unreachable from `Event` would take
  one rule per kind and was not worth it.
- Evidence: the construction is spread across the `Artifact`, `There`, `Have` and `Dot` groups
  rather than being a group of its own. Covetous Dragon parses end to end and did not before.
  Corpus: 11985 -> 11998 cards, 31764 -> 31782 abilities.
- Iteration: 112

## D-143 · "there is/are <card>" is `Condition::CardExists`, the subject-less sibling of `PlayerHasCards`

- The wording. "this creature can't attack unless there is a mountain on the battlefield."
  (Glacial Crasher), "this creature gets +2/+2 as long as there are seven or more cards in your
  graveyard." (every threshold card), "~ can't attack if there's another creature on the
  battlefield." (Shauku, Endbringer), "when there are no cards in your graveyard, you lose the
  game." (Immortal Coil). `--group There` shows the group is this one construction essentially all
  the way down: of its first 24 abilities, every failing one is "there is/are <card reference>".
- Why it holds a whole `PassiveCard` and nothing else. The count and the place both already belong
  to the card reference -- the count is its quantifier ("no", "a", "five or more", "seven or more")
  and the place is its zone specifier ("in your graveyard", "on the battlefield"). The corpus
  confirms the reference is the same one the rest of the grammar reads: "if you have a mountain on
  the battlefield", "if you have five or more islands on the battlefield" and "if you have no cards
  in your graveyard" all already parse through `ConditionPlayerHasCards`, which is this node with a
  player in front of it. So a count child or a zone child would duplicate what the child says, and
  one rule per copula reads every wording in the group.
- Why a new condition rather than `PlayerHasCards` with an elided player. "there" names nobody. A
  mountain on the battlefield belongs to whoever controls it and the sentence does not care; faking
  a `PlayerReference::You` would state a restriction the card does not make. Appended last on
  `Condition` so no existing variant id moves.
- Three copulas, not the two of `conditional.rs`'s `copula_ids`. "there" agrees in number with what
  follows it, so the plural "there are" (`Be`/`BaseForm`) is needed alongside the singular "there
  is" (`Be`/`ThirdPersonSingularPresent`) and the "there's" contraction, which lexes as
  `EnglishPronoun::There` + `AmbiguousToken::ApostropheS` and not as a verb at all.
- What it does not cover, and why that is a different fix: "there is no monarch" (The Spear of
  Bashenga) -- the monarch is not a card and has no reference to quantify; "there are seven or more
  cards in exile" (Ketramose) -- "in exile" is not yet a zone specifier on a card reference, which
  fails one token earlier and independently of this rule; "a lesson card in your graveyard" -- a
  subtype-restricted card reference, which fails on the subtype.
- Evidence: Glacial Crasher, Shauku and the threshold cards parse end to end and none did before.
  Corpus: 11998 -> 12076 cards, 31782 -> 31870 abilities.
- Iteration: 112

## D-144 · "the sacrificed creature" is `object::AffectedByDeed`, the anaphor that names an object by what was just done to it

- The wording. "{3}, {t}, sacrifice a creature: you gain life equal to the sacrificed creature's
  toughness." (Worthy Cause and Fallen Angel's many cousins), "~ deals damage equal to the
  sacrificed creature's power to any target." (Fling, Thud, Barrage Tyrant, Brion Stoutarm),
  "{3}{r}, sacrifice an artifact: ~ deals damage equal to the sacrificed artifact's mana value to
  any target.", "you may play the exiled card", "put the milled cards into your hand". The corpus
  writes the family about 550 times: "the exiled card" 160 and "the exiled cards" 104, "the
  sacrificed creature" 106, "the revealed cards" 41 and "the revealed card" 18, "the discarded
  card" 27, "the milled cards" 17 and "the milled card" 10, "the sacrificed artifact" 15, "the
  sacrificed permanent" 12, "the exiled creature" 8.
- Why a new node and not `PreviouslyMentionned`. The identical sentence with "that" instead --
  "you gain life equal to that creature's toughness." -- already parses to
  `object's characteristic -> permanent -> previously mentionned`, so the *referent* has a node.
  What the participle adds is **which clause the anaphor points back through**, and that is not
  decoration: on "{1}{r}, sacrifice a goblin creature: this creature deals damage equal to the
  sacrificed creature's power to any target." the two readings pick different creatures -- "that
  creature" would be read as the one the ability is on, "the sacrificed creature" is the one the
  cost ate. Reducing the participle to `PreviouslyMentionned` would record the two as the same
  reference and lose the only fact that tells them apart.
- Why it carries a `mtg_data::KeywordAction` rather than one variant per deed. The node is a
  struct with a single `deed` field, so one rule generated over a list of participle tokens reads
  every deed the corpus writes this way, and a sixth deed is one entry in that list rather than a
  new variant plus five match arms. It is the `CounterKind`-style enum of span-only variants
  turned inside out, and the reason to turn it inside out is that the deed vocabulary is
  `mtg_data`'s, not ours (D-045).
- Why per-family variants rather than a child naming the noun. `PreviouslyMentionned` records the
  noun the same way -- "that creature" and "that permanent" are both bare `PreviouslyMentionned`,
  distinguished only by the object family they sit in -- so `AffectedByDeed` is appended last on
  `Creature`, `Artifact`, `Permanent` and `Card`, which are the four the corpus writes the anaphor
  on, plus a `to_permanent`/`to_card` arm each so the existing upscale rules carry it. "the
  sacrificed land" (2) and "the sacrificed enchantment" (3) are the two families left out: they
  are five abilities between them and two more rules each whenever they are wanted.
- Two token families spell one thing, which is why the generated list is a list of whole `Token`s.
  "sacrificed", "discarded" and "milled" lex as the keyword action in `Tense::SimplePast`;
  "exiled" and "revealed", which the rules also use as adjectives of a card, lex as
  `intermediate::CardState` and carry no tense at all. `named_deed` maps the second family onto
  `KeywordAction::Exile` and `::Reveal`; its fallback is as unreachable as the `_ => Err(...)`
  arm every reduction ends on, because `expanded` is keyed on one of the listed tokens.
- Both voices, as every other anaphor module writes them: the active one for
  "<object>'s <characteristic>" and "exile the sacrificed creature", the passive one for "if the
  sacrificed creature was red".
- What it does not reach, and why that is a different fix: "destroy the exiled card." still dies
  on the closing `Dot` because `destroy` wants a permanent; "if a saproling was sacrificed this
  way" is a condition over a *kind*, not an anaphor; "the encoded card" (15) is cipher's own
  vocabulary and "the amassed Army" (4) names a token, neither of which is a past participle the
  lexer tenses.
- Evidence: Worthy Cause, Fling, Thud, Barrage Tyrant and Brion Stoutarm parse end to end and none
  did before. Corpus: 12126 -> 12152 cards, 31947 -> 31980 abilities, frontier
  1964234 -> 1966475.
- Iteration: 113

## D-145 · "<creature> attacks each combat if able" is a requirement continuous effect, `CreatureMustDoAction` and `DeedMustHappenEffect`

- The wording. "this creature attacks each combat if able." (Berserkers of Blood Ridge and about
  sixty cousins), "all creatures attack each combat if able." (Grand Melee), "creatures you control
  attack each combat if able." (Hellraiser Goblin), "enchanted creature attacks each combat if
  able.", "this creature blocks each combat if able.", "target creature attacks this turn if able."
  (Into the Fray, Heckling Fiends), "target creature blocks this turn if able." The corpus writes
  the family about 190 times outside reminder text; every "that creature attacks each combat if
  able" hit is goad's reminder text, which `preprocess` strips, so the goad cards are not in it.
- Why two nodes and not one. The prohibition side already splits the same way and for the same
  reason: `CreatureCantDoAction` holds a `CreatureAction`, whose participants are *passive*
  creatures ("this creature", "all creatures", "creatures you control", "enchanted creature"), and
  `DeedCantHappenEffect` holds an `ActiveFormDeed` for the "target creature" wordings a
  `PassiveCreature` cannot express. The quantifier families do not correspond -- "all" has no
  active form and "target" no passive one -- so the requirement needs both twins or it reads four
  fifths of the family and stops. `CreatureMustDoAction` is the passive one (~165 abilities),
  `DeedMustHappenEffect` the active one (~25).
- Why the duration is a child and not the outer `GenerateContinuousEffect` duration. "target
  creature can't block this turn." puts the duration *after* the whole effect, which is why
  `<continuous effect> <forward duration>` closes it with no help. The requirement puts it inside
  the clause -- "attacks **this turn** if able" -- with "if able" after it, so there is no suffix
  for the existing rule to read. Hence `duration: ForwardDuration` on both new nodes.
- Why "each combat" is `ForwardDuration::Forever`. It names no end: a static requirement applies
  in every combat for as long as whatever generated it lasts, which is exactly what
  `rules/player_action/generate_continuous_effect.rs` already writes back as `Forever` for an
  effect whose text names no end. The span is the span of "each combat", so the two readings are
  told apart by the node and nothing is silently dropped.
- Why "if able" is not recorded. Every requirement in the corpus is qualified by it, and a
  requirement that cannot be met is simply ignored (CR 509.1a/508.1a), so it restates the rules
  rather than restricting the effect -- the same reason "can't" is not a node of its own on the
  prohibition side (D-117).
- No subject-verb agreement problem here, unlike D-112's `sacrifice`: `"attack" | "attacks" |
  "attacked"` are one arm of `intermediate::AmbiguousToken`, carrying no tense at all, so "all
  creatures attack" and "this creature attacks" are the same token and one rule reads both. The
  previous handover budgeted for this and it was not needed.
- What it does not reach, and why that is a different fix: "enchanted creature gets +2/+2 and
  attacks each combat if able." and "all creatures have double strike and attack each combat if
  able." (about 20 together) want a conjunction of two continuous effects, which is one layer up;
  "this creature attacks or blocks each combat if able." (3) wants a disjunction of two actions;
  "that creature attacks this combat if able" (3) wants "this combat" as a duration, which the
  grammar does not build.
- Evidence: Berserkers of Blood Ridge, Ashen Monstrosity, Grand Melee, Into the Fray and Heckling
  Fiends parse end to end and none did before. Corpus after both twins: 12152 -> 12223 cards,
  31980 -> 32078 abilities.
- Iteration: 114

## D-146 · "whenever this Vehicle attacks" is `deed::attack::PermanentAttack`, an attacker named by a type that is not Creature

- The wording. "whenever this vehicle attacks, put a +1/+1 counter on it." (36 Vehicles),
  "whenever this token attacks, ..." (15), "whenever this land attacks, scry 1." (Restless Spire
  and 9 other manlands), "whenever this spacecraft attacks" (3), "whenever this artifact attacks"
  (1) -- 65 abilities, all of them trigger conditions.
- Why a new participant on `Attack<Q>` rather than a widening of `CreatureAttack`. Only creatures
  attack, but the *reference* names the object by the type it is printed with: the Vehicle was
  crewed, the land animated, and neither reduces to a creature reference.
  `Attack<Q>::CreatureAttack` holds a `Creature<Q>` and there is nowhere to put a `Permanent<Q>`,
  so the deed grows a third participant beside `CreatureAttack` and `PlayerAttack` -- appended
  last so no existing variant id moves. It is the same split "<permanent> enters" and "<creature>
  enters" already have.
- Both voices, as every other deed in `rules/deed/` writes them, even though the corpus only
  needs the passive one today: a trigger condition reads a `DeedPassiveForm`, and the active form
  is what a "can't" or an imperative would read.
- **`rules/event/permanent_performs_action.rs` is a trap.** It looks like the place for this and
  it is not: it is one of the 30 modules with no `mod` line, so it is not compiled, and it is
  written against an `event::Event::PermanentPerformsAction` variant that no longer exists --
  today's `Event` is `{ deed: PassiveFormDeed }`. The same goes for `action::PermanentAction` and
  `action::PermanentEtbAction` in `boseiju_tree`, which only that dead module constructs. An hour
  went into a rule there before the registration check's count explained why nothing fired. The
  live path for every event is `rules/deed/*.rs` -> `DeedPassiveForm` -> `Event`.
- Evidence: Restless Spire and Untethered Express parse end to end and neither did before. Corpus:
  12223 -> 12237 cards, 32078 -> 32106 abilities.
- Iteration: 114

## D-147 · "and/or" coordinates object *kinds*, as the same `OneAmong` that "or" builds

- The wording. `EnglishConjunction::AndOr` lexed but had no rule at all: 176 abilities, and
  almost all of them coordinate what an object may *be* -- "exile up to two target artifacts
  and/or enchantments." (Sylvan Reclamation, Angel of the Ruins), "gain control of x target
  creatures and/or planeswalkers." (Mass Manipulation), "tap x target artifacts, creatures,
  and/or lands." (Malicious Advice), "untap up to four target artifacts and/or creatures."
  (Katara's Reversal), "return up to x target instant and/or sorcery cards from your graveyard to
  your hand." (Divergent Equation).
- Why the kind level and not a new node. "and/or" and "or" say the same thing about what a single
  object may be: "up to two target artifacts and/or enchantments" draws each of its two targets
  from the artifacts and the enchantments alike, exactly as "target artifact or enchantment" draws
  its one. What tells the two wordings apart in English is the *count* above the kind -- WotC
  writes "and/or" precisely when the count is plural, to deny the "one of each" reading -- and
  that count is already a node of its own, `PermanentReference::quantifier`. So the alternative
  goes where the "or" alternative already goes, `object::kind::*Kind::OneAmong`, and nothing has
  to re-state the count.
- Why not `object::AllOf`. That is the other coordination, built at the *reference* level by
  `rules/object/all_of.rs`, and it affects every member at once -- "destroy target artifact,
  target creature, target enchantment, and target land." is four targets, one per kind. That
  reading is what "and/or" exists to deny, so the two must not collapse. An `AnyOf` node between
  the two was considered and is not needed: a count over a `OneAmong` kind already is "any n of
  these".
- Scope. Four modules, two rules each (the bare "and/or" and its serial comma form
  ", and/or"): `permanent_kind`, `spell_kind`, `damage_receiver_kind` and `card_kind` -- the four
  that already carry an "or" joiner at the kind level. `card_kind` gets only the bare form,
  because its "or" rule nests rather than splices and there is no helper there to splice with.
- Not covered, and left for later: the *specifier* level, where the alternation is over a colour
  rather than a kind -- "~ deals 1 damage to each white and/or blue creature." (Evaporate), "this
  creature can't be blocked by black and/or red creatures." (Sacred Knight). The seven
  `object_specifiers/*` modules each carry their own "or" joiner over a `SpecifierOrList` and the
  same two rules would go in each.
## D-148 · a created token's type line may carry a second card type, and "tapped" wraps the whole description

Two additions to the token-creation family, both reached from the `Artifact` group (220
abilities) and the token half of the `Dot` group.

- **"<creature subtype> <card type> creature token" is a token type line.**
  `rules/token/token_type_line.rs` only had `<creature subtype> creature token`, so every token
  that is a creature *and* something else died on the extra card type: "create two 1/1 colorless
  myr artifact creature tokens." (Master's Call), "{4}, {t}: create a 1/1 colorless thopter
  artifact creature token with flying." (Whirlermaker), "create a 1/1 white spirit enchantment
  creature token." The subtype still comes first, exactly as in the single-card-type wording, so
  the extra card type is the only new thing between it and "creature".
  - It still produces a `CreatureTokenTypeLine`, because an artifact creature token *is* a
    creature token: everything above it in `custom_tokens.rs` -- the bare definition and the
    "with <ability>" one -- then works unchanged.
  - Generated over every `mtg_data::CardType` other than Creature itself, the way
    `created_token_kind`'s predefined-token rules are generated over every artifact subtype.
    Which card types the corpus combines with Creature is a fact about the corpus, not about the
    grammar, and a combination it never writes costs nothing but a rule nothing matches.
  - `TypeLine` grew one constructor, `creature_token_with_card_type`, beside `creature_token` and
    `artifact_token`. No node changed: a type line already holds a `card_types` bool array.

- **"tapped <token>" is a new `CreatedTokenKind` variant, `Tapped(TappedToken)`.**
  "create a tapped powerstone token." (many), "create two tapped treasure tokens.", "create a
  tapped 2/2 black zombie creature token." (Headless Rider).
  - Why a wrapper and not a field. A status is not a characteristic [CR 110.5], so "tapped"
    describes neither the type line nor the predefined subtype it stands in front of; it applies
    to whichever description follows. Wrapping the whole `CreatedTokenKind` lets the one rule
    reach a predefined token, a spelled-out one and a copy alike, and -- because it sits *below*
    the amount -- "create that many tapped treasure tokens" and "create x tapped powerstone
    tokens" come out of the existing `<amount> <token kind>` rule with no second spelling.
  - Why not a `tapped: bool` on `TokenCreation`. That node's `Node` impl is hand-written and its
    one `data()` slot is free, so it would have worked; but it would need a second rule in
    `deed/create_token.rs` for every amount wording, and it reads as "a creation that is tapped"
    rather than "a token that enters tapped".
  - `TappedToken.token` is boxed, because the description it wraps is a whole `CreatedTokenKind`
    and this struct is a variant of it. `NodeKind::TappedToken` is the new kind.

## D-149 · an object modification clause is a node of its own, so conjuncts have somewhere to attach

`ObjectModsEffect.modifications` has always been a list, but nothing could build a list longer
than one: each of the six families under `rules/object_mods/` reads
`<subject> <verb> <complement>` straight into a whole effect with a one-element list, so a second
conjunct has nowhere to go. "enchanted creature gets +3/-1 and is black." (Grave Servitude,
Sinister Strength), "equipped creature gets +3/+0 and is every creature type." (Amorphous Axe,
Runed Stalactite), "enchanted creature loses all abilities and becomes a Swamp.",
"enchanted creature gets +1/+1, is black, and has flying." all failed on the second verb. The one
pair that worked, "gets +n/+n and has <ability>", works because
`creature_get_p_t_and_has_ab.rs` spells that single pair out over four verb pairs -- and writing
the other fifteen pairs out that way is fifteen files of the same shape, which is what this entry
is instead of.

- **Two new `ParserNode` variants, both parser-local.** `ObjectModClause { modification }` is one
  subject-less `<verb> <complement>`, reduced to the same `object_mod::ObjectMod` its family's
  direct rule builds. `ObjectModClauses { modifications }` is two or more of them, waiting for a
  subject. Nothing in `boseiju_tree` changed: the effect node already holds a list, so the tree a
  conjoined sentence builds is the tree a hand-written pair rule would have built.
- **The clause node's bound is the effect's bound.** `MAX_OBJECT_MODIFICATIONS` went `pub` in
  `boseiju_tree::ability_tree::object_mods` so the carrier can declare the same capacity as the
  destination. The joiner pushes with `try_push` and returns `Err` when full rather than letting
  `collect` panic; no sentence conjoins eleven clauses, so that arm is a backstop, not a path.
- **A single clause never becomes `ObjectModClauses`.** The one-clause sentences already have a
  derivation through each family's direct rule, and the grammar is ambiguous enough already: the
  joiners take a clause on each side, so the shortest thing this file can produce is a pair. The
  direct rules therefore keep every wording they had and gain no competitor, and the only
  overlap this file introduces is with `creature_get_p_t_and_has_ab.rs`, over the one pair that
  file already covers.
- **The subject is `PermanentActive`, not `CreatureActive`.** That is the subject every family
  but the power-and-toughness one already takes, for the reason `creature_has_ab.rs` documents:
  the sentence is the same whatever the subject is a permanent of, and
  `rules/object/permanent.rs` lifts a `CreatureActive` with the same `to_permanent()` the direct
  power-and-toughness rules call. So "creatures you control get +1/+1 and are black." reads the
  same subject as "all artifacts have shroud.".
- **Four joiners, and why the list is unambiguous.** `<clause> and <clause>`,
  `<clauses> and <clause>`, `<clause>, <clause>` / `<clauses>, <clause>` for the non-final items
  of a serial list, and `<clause>, and <clause>` / `<clauses>, and <clause>` for its last. Only
  the final comma may be followed by "and", and every rule takes a single clause on its right, so
  a list of a given length has exactly one derivation -- the same reasoning `creature_has_ab.rs`
  gives for writing its ability arities out one by one.
- **"has <ability> and <ability>" stays one clause.** An ability list is not an ability, so the
  two-ability shape is a clause rule of its own: "has flying and vigilance, and is black."
  coordinates two *abilities* inside the first conjunct and two *clauses* around the comma, and
  only the second of those is a clause conjunction.
- What this does not reach, and knowingly: a conjunct that is not an object modification at all.
  "gets +2/+2, has flying, and attacks each combat if able" and "has menace, and is a Pirate in
  addition to its other creature types" cross into other `ContinuousEffectKind`s or into a
  creature-subtype change, neither of which is an `ObjectMod` today. They are the bulk of what is
  left in the serial-comma wordings.

## D-150 · "is a Zombie in addition to its other types" is `ObjectMod::SetCreatureType`, the creature-subtype mirror of `ObjectSetLandType`

`object_set_land_type.rs` reads "<permanent> is/are/becomes/become a <land type>" with or without
"in addition to its other (land) types". The same sentence with a *creature* subtype had no rule
at all, so "enchanted creature is a Zombie in addition to its other types." died on the subtype.
The corpus writes "in addition to its other types" 281 times and "in addition to its other
creature types" 9 more; the land readings are a few dozen of those, so the creature readings are
the bulk of the phrase.

- **A new `ObjectMod::SetCreatureType(ObjectSetCreatureType)`**, appended last, plus
  `NodeKind::ObjectSetCreatureType`, also appended last so no exported id moves. The enum is
  `ObjectSetLandType`'s shape -- `Replacing` and `InAdditionToOtherTypes` -- because the two
  readings are the two readings there: a type written bare replaces the object's subtypes, and the
  phrase says it is added to them.
- **Not one shared subtype node for lands and creatures.** A land type brings mana abilities with
  it [CR 305.7] -- which is the whole point of Evil Presence -- and a creature type brings nothing,
  so what `Replacing` *does* to the object differs between them. One node would make that
  unreadable from the tree, and merging them later is cheaper than splitting them later.
- **The rules are that file's mirror image**: the complement is its own node so the
  one-rule-per-subtype cost is paid once rather than multiplied by four verbs and two tails; the
  four verb forms come from the shared `characteristic_setting_verbs()`; and the duration is
  deliberately not consumed, so "until end of turn" is still closed above this node.
- **One clause rule in `object_mod_clauses.rs`** (D-149), which is what makes this reach the
  serial-comma wordings: "equipped creature gets +2/+1, has ward {1}, and is a Knight in addition
  to its other types." is the single commonest shape of that family, and it needed both entries.
- Still out of reach, and named here so the next reader does not rediscover it: the same sentence
  with a *card* type ("becomes an artifact in addition to its other types", 20 occurrences) and
  with every creature type at once ("is every creature type", 78). Both are the same layer-4
  change with a third and fourth complement vocabulary; neither has a modification variant yet.

## D-151 · "becomes an artifact in addition to its other types" is `ObjectMod::SetCardType`, the card-type third of the type-change family

`object_set_land_type.rs` and `object_set_creature_type.rs` (D-150) read the same layer-4 sentence
with a land subtype and a creature subtype as the complement. The third complement is a *card*
type -- a row of the type line rather than a subtype of it -- and it had no rule at all, so
"target noncreature permanent becomes an artifact in addition to its other types until end of
turn." (Liquimetal Coating) died on `Artifact`. The corpus writes it about thirty times:
"becomes an artifact in addition to its other types" 16, "is an artifact ..." 4,
"is a creature ..." 4, "becomes/is an enchantment ..." 3, "becomes a creature ..." 1,
"is a planeswalker ..." 1, plus the article-less plural "all permanents are artifacts in addition
to their other types." (Mycosynth Lattice).

- **A new `ObjectMod::SetCardType(ObjectSetCardType)`**, appended last, plus
  `NodeKind::ObjectSetCardType`, also appended last so no exported id moves. The enum carries
  `boseiju_lexer::terminal::CardType`, which already implements `Node`, and has the `Replacing` /
  `InAdditionToOtherTypes` pair its two siblings have.
- **Not merged with the two subtype nodes.** Becoming an artifact adds a type-line row and changes
  which spells can affect the object; becoming a Zombie changes a subtype and nothing else. That
  is the same argument D-150 gives for keeping land types and creature types apart, and it applies
  more strongly here, since a card type is not a subtype at all.
- **The whole phrase is one rule, the tail included -- unlike both siblings.** They build the bare
  complement ("a Swamp", "a Zombie") and let a second rule add "in addition to its other types" on
  top. Doing the same here would put a rule behind "a creature" and "an artifact", which the
  corpus writes in tens of thousands of other constructions, for a reading it never writes in this
  one: every card-type change in the corpus carries the phrase. So the complement rules require
  the whole phrase and nothing new is derivable over a bare card type. `Replacing` therefore has
  no rule today and is kept only so the node reads as its siblings do and so a wording that does
  mean it has somewhere to go.
- **The article is optional and "their" is read as well as "its".** A plural subject drops the
  article and takes the plural possessive, and `terminal::CardType` lexes singular and plural to
  the same token, so "all permanents are artifacts in addition to their other types." is the same
  rule with two elements removed and one swapped. That is 6 rules per card type, generated over
  `terminal::CardType::all()`, which is the same generation the two sibling files do over their
  subtype tables.
- **One clause rule in `object_mod_clauses.rs`** (D-149), so the complement conjoins:
  "enchanted creature gets +1/+1 and is an artifact in addition to its other types."
- Still out of reach, and named here so the next reader does not rediscover it: the two
  occurrences of "becomes a Food artifact in addition to its other types", which name an artifact
  subtype *and* a card type in one complement, and the article-less plural of the two *subtype*
  files ("those creatures are Vampires in addition to their other types", ~20 occurrences), whose
  complements are frequently two words ("Rat Slivers", "Treefolk creatures", "Kindred Goblins")
  and so need more than dropping the article.

## D-152 · "you may pay {3}." — paying is a player action, not only a cost

The `Pay` group is 418 cards, and `--group Pay` says it is overwhelmingly one wording:
"you may pay {1}. if you do, draw a card." (Soul Net, Mind's Eye, Lunar Mystic, Merfolk Seer,
Lazotep Chancellor, Descendant of Storms …) and its life twin "as this land enters, you may pay
2 life. if you don't, it enters tapped." — the ten Ravnica shocklands verbatim. Every piece of
that sentence already existed: `statement/may_ability.rs` reads "you may <imperative list>" and
"you may <imperative list>. if you do, <statement>", and `rules/cost/mana_cost.rs` and
`rules/cost/life_cost.rs` read "pay {3}" and "pay 2 life". What was missing is the step between
them — a payment could be a *cost* and nothing else, so it could never be an imperative.

- **Two new `PlayerAction` variants**, `PayMana` and `PayLife`, appended last so no exported node
  kind id moves. `PlayerAction` is the tree's "barrier to prevent any deed from being a player
  action" (its own doc comment), so this is exactly the list a new imperative has to join.
- **They carry the existing `deed::pay_mana::PayMana` and `deed::pay_life::PayLife`**, not a new
  `…Active` node like every other variant does. Neither deed is parameterised by the deed form,
  because a payment names its payer with a bare noun phrase in every position it appears in and
  names none at all in the imperative: "you may" names the payer, so `PayMana.player` is `None`
  and `PayLife` has no player child to fill. Inventing `PayManaActive` would have been a second
  node with the same fields.
- **The mana imperative is a new rule, the life imperative is a lift.** `ParserNode::PayMana` is
  built both from "pay {3}" *and* from a bare mana cost with no verb — the "{2}{W}" an activation
  cost opens with — so lifting it to an imperative would make every activation cost an instruction
  to somebody. `deed/pay_mana.rs` therefore writes the two-token rule again against a new
  `DeedPayManaActive` node. `ParserNode::PayLife` has no such verbless reading, so
  `deed/pay_life.rs` lifts it directly and the three tokens are spelled out once.
- **Not wired into `deed/active_deeds.rs`.** `DeedActiveForm` is what a trigger condition matches
  on ("whenever you draw a card"), and no card triggers on a payment. Adding the lift would be one
  more derivation for nothing; the two nodes go to `PlayerAction` and stop there.
- Measured: Soul Net, Merfolk Seer, Mind's Eye, Lunar Mystic and Blood Crypt parse whole after
  this, five of the six shortest cards in the group; the sixth (Chaos Spewer) now fails on
  `Blight` instead. Still out of reach in the same group: "pay any amount of life." (Minion of the
  Wastes, Phyrexian Processor), which dies on `Any` because `Number` has no unbounded-amount
  reading, and "you may pay {1}{B} rather than pay this spell's mana cost." (the Mastery cycle),
  which is an alternative cost and not an imperative at all.

## D-153 · "when you do" is a reflexive triggered ability, not a third field on `MayAbility`

The corpus writes ". When you do," 420 times, against 1497 for ". If you do," — which
`statement/may_ability.rs` has read since long before this iteration, filling
`MayAbility.if_it_is_done`. The handover for iteration 119 offered two shapes for the reflexive
sibling: a fourth `Option<Box<Statement>>` field on `MayAbility`, or
`PlayerAction::GenerateDelayedTriggeredAbility`. Neither was taken; a new `Statement` variant was.

- **Not a field on `MayAbility`, because the two readings are not the same effect.** "you may pay
  {1}. if you do, draw a card." is one resolution: the payment and the draw are the same event.
  "you may pay {1}. when you do, draw a card." is two: paying triggers a *new* ability that goes
  on the stack, can be responded to, and may choose targets of its own [CR 603.11]. That last
  point is visible in the corpus and not a rules-lawyer's distinction — the reflexive wording
  writes "when you do, tap target creature.", "when you do, return target creature card from your
  graveyard to the battlefield", "when you do, copy this spell and you may choose a new target for
  the copy", and the conditional wording never names a target at all, because an effect that is
  part of the same resolution has nowhere to put one. A node that cannot tell the two apart would
  have to be un-told apart again by every consumer.
- **Not `GenerateDelayedTriggeredAbility`, because that node is keyed on an instant.** Its payload
  is `DelayedTriggerAbility { instant: IncomingInstant, effect }`, and an `IncomingInstant` is "the
  beginning of the next end step" — a moment on the turn structure. A reflexive trigger waits for
  an *event* (the player doing the thing just offered), not for a moment, so reusing the node
  would have meant growing `IncomingInstant` an event variant, which is a worse lie than a new
  statement.
- **`Statement::ReflexiveTrigger(ReflexiveTrigger { action, effect })`, both halves plain
  statements.** Taking a whole `Statement` on the left rather than a `may` statement is what makes
  this two rules instead of a family: two thirds of the occurrences follow "you may <deed>" ("you
  may pay {1}.", "you may sacrifice another creature.", "you may exert this creature as it
  attacks."), and the rest follow an imperative the player has just carried out — "{t}: add {c}.
  when you do, mill two cards." (Shaun & Rebecca), "when this land enters, sacrifice it. when you
  do, …", "at the beginning of combat on your turn, mill a card. when you do, …". Both are already
  `Statement`s, so one rule reads both, and the "<spell ability>. <statement>" rule in
  `spell_ability.rs` puts the result back into a multi-sentence ability for free.
- **The actor is not stored.** "you"/"they" in the trigger clause only points back at the player
  the action already names, exactly as the "if they do" rules in `may_ability.rs` take their
  player from the `MayAbility` rather than from the pronoun. Two rules, one per pronoun; the
  corpus writes "when you do" 400 times and "when they do" 5.
- **The effect is a `Statement`, not a `SpellAbility`.** The ability the reflexive trigger puts on
  the stack is strictly a spell ability, so `SpellAbility` is the more faithful type — but the
  clause is one sentence in every occurrence in the corpus, and `if_it_is_done` on the sibling
  node sets the precedent of holding a `Statement`. A trailing second sentence is still parsed, by
  `spell_ability.rs`'s continuation rule; it just lands beside the reflexive trigger rather than
  inside it. If a wording turns up that needs the distinction, the field's type is the change.
- Node added with `#[derive(Node)]` on the struct shape, which AGENT.md notes is supported but had
  never been exercised. It generated `children`, `display`, `node_tag` and `Spanned` as written,
  including the `Box<Statement>` indirection and the `#[cfg(feature = "spanned_tree")]` span; only
  `Default` is hand-written, as it is for every node here. `NodeKind::ReflexiveTrigger` appended
  last so no exported id moves.
- Measured: 12623 -> 12673 cards, 32627 -> 32701 abilities, frontier 2015804 -> 2025111.

## D-154 · "as an additional cost ... you may" is a second `CostModification` variant, not a flag

D-135 gave the corpus's 267 mandatory additional costs a rule
(`cost_modifications.rs`, `CostModification::AdditionalCost`). The optional form —
"as an additional cost to cast this spell, you may sacrifice any number of creatures." — is
written 91 times and differs by two words, and died on `May` because the rule goes straight from
the comma to a `Cost`.

- **A separate variant, `CostModification::OptionalAdditionalCost`, rather than a boolean on the
  existing one.** The difference is not cosmetic: a mandatory additional cost makes the spell
  uncastable when it cannot be paid, an optional one does not [CR 601.2b]. A consumer that has to
  read a flag to know which it is would get it wrong by default; a consumer that matches on the
  variant cannot.
- **No player child.** An additional cost is paid by the player casting the spell [CR 601.2h], so
  "you" in this wording names them rather than choosing them — the same reason the mandatory rule
  names nobody at all.
- **The rule is the D-135 rule with two tokens inserted.** Both take `ParserNode::Cost`, so every
  cost the mandatory form already reads is read here too: "you may pay {2}{R}", "you may sacrifice
  an artifact", "you may exile any number of red cards from your hand", "you may discard a card",
  "you may exile a creature card from your graveyard" all parse after this.
- **Most of the 91 are still blocked further in, and on things that are not this rule.** "you may
  pay {2} any number of times" (15) needs a repeatable cost, "you may tap any number of creatures
  you control with total power 2 or more" (17) needs the total-power quantifier, and "you may
  collect evidence 6" / "you may behold a Dragon" / "you may blight 1" / "you may waterbend {2}"
  (21 between them) are keyword-action costs with no cost rule. Measured gain was +4 abilities and
  no whole cards, which is what a rule at the head of a fragmented tail looks like.
- Node added with `#[derive(Node)]` on the struct shape, as D-153 did; `NodeKind`
  variant appended last.

## D-155 · a comma before "then" is a sentence break, at the spell-ability level

"mill three cards, then you may return a creature card from your graveyard to your hand." failed
on `May`, and "mill three cards, then draw a card." did not. The difference is which node joins
the clauses: `imperative_list.rs` has ", then <imperative>", and an `ImperativeList` holds
`Imperative`s, which a `may` statement is not. So the second clause of a ", then" could be any
deed but never a statement — and the corpus writes ", then you may" 142 times.

- **The fix is in `spell_ability.rs`, not `imperative_list.rs`.** `SpellAbility` already joins
  whole statements with ". then <statement>", and its doc comment gives the reason: "a sentence
  boundary joins whole statements, not imperatives". In front of "then" a comma means exactly what
  the dot means — one more thing, after the ones before it — so the rule is that rule with
  `Dot` swapped for `Comma`, and it reaches every statement kind instead of only the imperative
  ones.
- **Only the "then" form.** A bare "<spell ability>, <statement>" would read the comma of every
  trigger condition ("whenever this creature attacks, …") as a sentence break. "then" is the word
  that makes the comma a sequencer, so it stays in the rule.
- The overlap with the imperative-list rule is deliberate and harmless: "mill three cards, then
  draw a card." now has two derivations of the same shape, which the Earley table dedupes. Only a
  reduction that can return `Err` costs a card, and this one shares `append_statement` with the
  three rules already there.
- Measured: +5 cards, +8 abilities on its own. The tail is blocked elsewhere, not here — ", then
  you may cast it from exile on a later turn" (31) and ", then you may put a sticker on a nonland
  permanent you own" (24) are the two biggest, and ", then you may return a creature card from
  your graveyard to your hand" now dies on `Creature`, which is P-007's passive card move.

## D-156 · "if <condition>, you may <deed>" puts the condition on `MayAbility`

498 occurrences in the corpus, the largest single wording behind the `May` group, and
`--group May` shows it as the third of three families there: "if it's a land card, you may reveal
it and put it into your hand." (Dryad Greenseeker), "if it's a snow card, you may reveal it …"
(Frost Augur), "if it's a warrior, you may attach an equipment you control to it." (Resolute
Strike). `statement/conditional_imperative.rs` has read "if <condition>, <imperative list>" for a
long time, which is why the mandatory form parses; a `ConditionalImperative` holds
`ImperativeList`s, and a `may` is a `Statement`, so the optional form died on `May`.

Three shapes were on the table. The condition went on `MayAbility` as a fifth child:

- **Not a retype of `ConditionalImperative`'s two clause fields to `Statement`.** That is the
  general fix and the honest one — the node is a conditional *statement* and only its name says
  otherwise — but it changes the meaning of an existing node's children, which is subtractive.
  Filed as **P-009** instead.
- **Not a new `Statement::ConditionalStatement` holding `Box<Statement>` clauses.** Additive, and
  it would have covered every statement kind — but it would also have given *every* "if
  <condition>, <imperative list>" in the corpus a second derivation of the same shape, on one of
  the hottest paths in the grammar, for a reading that already parses. Doubling the derivation
  count of a construction this common to reach one statement kind is the wrong trade, and P-008
  already documents that extra ambiguity is not free.
- **So: `MayAbility.condition: Option<Conditional>`, appended last.** `may` is the only statement
  kind the conditional rule cannot hold, so one field covers the gap exactly, and the new rule is
  keyed on `May` — nothing that parses today gains a derivation. The node is already
  sentence-shaped rather than a bare "may" (it carries `if_it_is_done` and `if_not_done`), so a
  condition is not out of place on it.
- **The child is appended and the display gains a final "only if:" branch**, so no existing child
  index moves and the four rules that build an unconditional `MayAbility` pass `None`. Ten
  construction sites in `may_ability.rs`, all mechanical.
- If P-009 is ever accepted, this field becomes redundant and its removal is part of that change.
  It is written down here so that the next reader does not have to work out which of the two is
  the general one.
- Measured on top of D-153/D-154/D-155: 12678 -> 12686 cards, 32713 -> 32724 abilities.

## D-157 · "play" is a deed of its own, over a card, not the cast deed renamed

Error group `Play` (203 abilities before this change) is one missing verb. "Play" lexes already --
`mtg_data::KeywordAction::Play`, every tense -- and nothing in `rules/deed/` reads it, so every
wording built on it failed at the verb: "you can't play lands." (Aggressive Mining), "players can't
play lands." (Worms of the Earth), "whenever you play a card, draw a card." (Null Profusion),
"whenever a player plays a land, that player draws a card." (Horn of Greed), "target player can't
play lands this turn." (Turf Wound, Pardic Miner).

- **A new `Deed::Play` rather than a reading of `Deed::Cast`.** Playing is the game action that
  covers both halves of what a player may do with a card in hand -- casting it, or putting a land
  onto the battlefield -- and the corpus keeps the two apart wherever it means only one of them
  ("you may cast that card", "put that card onto the battlefield"). Folding "play" into `Cast`
  would make "you can't play lands." say that lands are cast, which is the one thing the rules are
  explicit that they are not.
- **The played object is a `PassiveCard`, not a land and not a spell.** What is played is always a
  card, and the corpus names it as one whether it writes "that card", "a card", "lands" or "a land
  card": "lands" reaches `CardKind::Permanent` through the specified permanent, which
  `object_kind/card_kind.rs` already lifts with no "card" word required. One field reads every
  wording, and "you can't play lands from your graveyard." comes for free because the zone
  specifier attaches to the card.
- **Four rules, both agreements and both quantifier forms**, as `deed/cast.rs` and `deed/draw.rs`
  write them: only the verb ending tells the finite clause of a trigger ("whenever a player *plays*
  a land") from the base form a plural or second-person subject takes ("whenever you *play* a
  card"), and the active and passive subject forms are different nodes.
- **No simple-past rule.** "If you played a land this turn" wants a past deed in a condition, and
  nothing in the grammar reads one -- "if you drew a card this turn" fails the same way -- so that
  is a separate gap and not this one.
- **"<player> can't play <card>" is one more rule in `deed_cant_happen.rs`**, not a negation of the
  deed: the auxiliary sits between the subject and the verb, so the clause is read whole (D-117).
  The "during <instant>" and "this turn" tails on that module then apply to it for free, which is
  what makes "target player can't play lands this turn." parse without another rule.
- `NodeKind::DeedKind(DeedNodeKind::Play)` and the `Deed::Play` variant are both appended last so
  no existing id moves.

## D-158 · a permission is a continuous effect, the third member of the can't/must family

"You may play lands from your graveyard." (Crucible of Worlds, Ramunap Excavator, Perennial
Behemoth) and "until end of turn, you may play that card." (Abbot of Keral Keep, Act on Impulse,
Reckless Impulse, Wrenn's Resolve, Commune with Lava and five more) are not instructions to
anybody. Nothing is asked of the player, and a permission that is never used has had no effect --
which is exactly what tells them apart from the "you may <deed>" of `MayAbility`, where declining
the choice is a step in the resolution of a spell or ability.

- **So `ModifyRuleEffect::DeedMayHappen(DeedMayHappenEffect)`**, beside `DeedCantHappen` and
  `DeedMustHappen`. It changes nothing *about* the land or the card: it is the game that is now
  allowed to let the deed happen, the same reading `DeedCantHappenEffect`'s doc comment gives for
  the negative. It holds a whole `Box<ActiveFormDeed>` for the same reason its two siblings do.
- **It carries no duration**, where `DeedMustHappenEffect` does. "Until end of turn, you may play
  that card." writes the duration in front of the whole clause and "you may play lands from your
  graveyard." writes none, so both readings are closed by the `GenerateContinuousEffect` that
  wraps the effect -- the fronted-duration rule and the bare-effect rule in
  `player_action/generate_continuous_effect.rs` were both already there. `DeedMustHappen` needs its
  own field only because nothing sits between its verb and "if able".
- **This is what makes the fronted-duration family parse**, which iteration 119's handover set as
  this session's target: "until end of turn, you may play that card." needed no duration rule at
  all, only a continuous effect for the clause after the comma. The duration prefix has worked
  since the `ForwardDuration, Comma, ContinuousEffect` rule was written; what was missing was a
  statement kind it could close over.
- **The clause is read whole**, subject, "may" and verb phrase, for the same reason every rule in
  `deed_cant_happen.rs` is (D-117). There is no `DeedMayHappen` parser node to hang an "or" chain
  or a "during" tail off, because the corpus writes neither on a permission.
- One rule so far, "<active player> may play <passive card>". "You may cast that card from exile."
  (Misthollow Griffin) is the obvious sibling and is *not* included: `Cast` holds a `PassiveSpell`
  and "that card" is a card, so that wording needs a cast deed over a card first.
- Measured with D-157: 12686 -> 12744 cards, 32724 -> 32818 abilities, frontier +4907.

## D-159 · "without paying its mana cost" is a tail on the cast/play deed, not a cost modification

"Without paying its mana cost" is written **624 times** in the corpus, and almost always in the
same place: directly after the object of a `cast` or a `play`. "When the last is removed, you may
cast it without paying its mana cost." (59), "...cast it as a sorcery on a later turn without
paying its mana cost." (38), "you may cast this card from exile without paying its mana cost."
(34), "you may cast spells from your hand without paying their mana costs." (Omniscience),
"until end of turn, you may play that card without paying its mana cost.". Before this change the
clause had no rule at all, so every one of them failed at the word "without".

- **It is not a `CostModification`.** `CostModificationEffect` is a static effect *about an
  object* -- "creature spells you cast cost {1} less to cast" changes what the spell costs for
  everybody, for as long as the effect lasts. CR 118.9's "without paying its mana cost" changes
  nothing about the card: this one performance of the deed skips one payment, every other cost is
  still paid, and the next time the same card is cast its mana cost is back. So the waiver belongs
  to the *deed*, and a `CostModification::WithoutPayingManaCost` variant (which the iteration-120
  handover offered as one option) would have put a per-event fact in a node whose other variants
  are all per-object.
- **So a new node `deed::mana_cost_waiver::ManaCostWaiver`**, held as
  `Option<ManaCostWaiver>` appended last on both `Cast<Q>` and `Play<Q>`. `None` is rendered the
  way `PlayerAttack::attack_with` renders it, through the dummy `none` terminal, so the child
  count is fixed and no existing index moves.
- **It is a marker with no data.** The corpus writes the clause in exactly two forms, "without
  paying its mana cost" and "without paying their mana costs", and the difference between them is
  number agreement with the object the deed has *already* read -- one spell for "its", any number
  for "their". There is nothing left to record, so the rule is generated once per possessive
  rather than read as two different things. ("mana cost", "mana costs", "mana value" and "mana
  values" are already one lexer token, `CardProperty::ManaValue`.)
- **The tail attaches to the finished deed**, as `[DeedCastActive, ManaCostWaiver] =>
  DeedCastActive` and its three siblings (both verbs x both agreements). That is what makes four
  rules cover every subject and every object wording the deeds already read, instead of
  re-spelling the clause inside each of the eight deed rules.
- **The two permission rules are the exception, and have to repeat it.** `deed_may_happen.rs`
  reads "<player> may cast <spell>" whole because the modal auxiliary sits between the subject and
  the verb (D-117), so there is no deed node between "may" and the waiver for the waiver to attach
  to. Those two wordings therefore get a second rule each, with the waiver read in the same go.
- A new `NodeKind::ManaCostWaiver`, appended last.
- **What still does not parse, and is the next thing here.** "You may cast that card without
  paying its mana cost." fails at "card", not at "without": `Cast.spell` is a `PassiveSpell` and
  "that card" / "this card from exile" is a `CardPassive`, so the ~45 "cast <card>" wordings need
  a cast deed over a card first (iteration 120 noted the same thing). "You may cast spells from
  your hand without paying their mana costs." fails for a second, unrelated reason: "spells from
  your hand" is not a `SpellPassive` -- a zone specifier on a spell has no rule, while the bare
  "you may cast spells without paying their mana costs." parses.

## D-160 · "creature without flying" is its own specifier node, not a flag on the positive one

"Without <keyword ability>" is the negation of the "with <keyword ability>" specifier that
`rules/object_specifiers/creature_specifiers.rs` and `card_specifiers.rs` already build, and the
corpus writes it **254 times**: "destroy target creature without flying." (Defenestrate),
"creatures without flying can't attack." (Magus of the Moat), "tap all creatures without flying."
(Deluge), "~ deals 1 damage to each creature without flying." (Tremor), "destroy target creature
without flanking.", "...without horsemanship.", "...without shadow.", "...without defender.".
Before this change the clause had no rule, so every one of them failed at the word "without".

- **It is not a `NonSpecifier`.** That node reads the "non" of "noncreature" and "nonblack" -- a
  card *type* or *color* negated inside the word, a fact about what the object **is**. "Without
  flying" is an ability the object happens to **lack**, which is a different fact about a
  different thing, and CR 702.9 (flanking) and friends are abilities, not types.
- **It is not a `Without` variant wrapping `KeywordAbilitySpecifier` either**, which is what the
  iteration-121 handover suggested. The specifier enums are plain `#[derive(Node)]` enums: their
  `display` writes the enum's own label and then the child, and never the variant name. So
  `CreatureSpecifier::WithoutCharacteristic(CreatureCharacteristicSpecifier::KeywordAbility(..))`
  would print byte-for-byte like the positive reading, and "creature with flying" and "creature
  without flying" would be indistinguishable in every consumer that walks the tree. **The
  negation has to be carried by a node, because a node is the only thing `display` shows.**
- **So a new struct node `WithoutKeywordAbilitySpecifier`**, beside `KeywordAbilitySpecifier` in
  `specifiers/common_specifier/characteristic_specifiers/`, with the same single boxed
  `KeywordAbility` child, plus a new `NodeKind::WithoutKeywordAbilitySpecifier` appended last.
- **It hangs directly off `CreatureSpecifier`, not off `CreatureCharacteristicSpecifier`.** The
  characteristic enum exists to group the *positive* "with <characteristic>" readings (power, mana
  value, keyword ability) under one `WithCharacteristic` variant; putting the negation inside it
  would give `WithCharacteristic(WithoutKeywordAbility(..))`, a contradiction in the path. A
  direct variant is also what `Counter`, `Non`, `State` and `CombatState` already are, so
  `CreatureSpecifier::WithoutKeywordAbility(..)` is the idiomatic place. Appended last, so no
  existing variant id moves.
- **Creature only.** Measured with `--group Without`: every wording in the corpus that negates a
  keyword ability negates it on a creature -- "creature(s) without flying" 92, and one each of
  flanking, first strike, horsemanship, shadow and defender. There is no "card without <keyword>",
  no "permanent without <keyword>" and no "spell without <keyword>", so `CardSpecifier` gets no
  mirrored variant: a variant no rule can reach is dead weight, and adding one is a one-line
  change the day a wording for it turns up.
- The rule reads "without" + `KeywordAbility` and so covers every keyword the lexer knows,
  including the parameterised ones -- "without protection from red" parses, because
  `ParserNode::KeywordAbility` has already read the whole ability.
- Noted while measuring: the first field label a `#[derive(Node)]` **struct** gets is written with
  a colon appended by the derive, so a struct's `label = "..."` must *not* end in one. (Enums
  carry their own colon in the label.) This is the first struct node in the tree built through the
  derive; `debug` on Defenestrate is the check that it renders.

## D-161 · "they" is the anaphoric "them" in the nominative, and builds the same node

`player.rs` has read "them" as `PlayerReference::Them` since the zone rules needed it ("target
opponent may have ~ deal 4 damage to them"), but the nominative "they" had no player rule at all.
That is the case the corpus writes whenever the player it points back at is the one *doing*
something, so the gap cost the whole `They` error group: "whenever an opponent draws a card, they
lose 2 life." (Sheoldred, the Apocalypse) failed on the pronoun while "...that player loses 2
life." parsed.

- **Grammatical case is a fact about the sentence, not about the game.** "They" and "them" pick
  out the same player for the same reason -- the surrounding text already chose them -- so one
  node is right and a `PlayerReference::They` beside `Them` would record English syntax in the
  ability tree. One rule, `They => PlayerActive`, building `Them`.
- **`PlayerActive` only.** "They" is nominative, so it appears as a subject; "them" keeps both its
  active and its passive rule because an object of a preposition can be either. A `PlayerPassive`
  rule for "they" would be a derivation no wording reaches, and every unreachable rule is one more
  ambiguity for the Earley table to dedupe.
- **It unblocks two families at once, because `ControllerReference` lifts a `PlayerActive`.**
  "Each creature they control" (49 abilities in the group) needed no control-specifier rule of its
  own: `PlayerActive -> ControllerReference::Active -> ControlSpecifier` was already the path "an
  opponent controls" takes, and only the pronoun was missing from the front of it. The other
  family is the deed subject -- "they gain", "they lose", "they discard", "they sacrifice", "they
  get", "they mill", "they put", "they add", about 66 abilities between them.
- What this does **not** cover, and is the next thing in that group: "destroy all creatures. they
  can't be regenerated." Here "they" is the *creatures*, not a player, and the ability now fails
  one token later, on `Be`. Reading it needs an object anaphor for a plural the previous sentence
  established, which is a different node (`object::PreviouslyMentionned`) and a different rule.

## D-162 · the discard deed carries the card it discards, as a `SpecifiedCard`

`Discard<Q>` held only `{ player, amount }`, and all six rules in `rules/deed/discard.rs` read
the noun as the bare lexer token `GameTerm::Card`. So "discard a card." parsed and "discard a
creature card" did not -- the type word had nowhere to go and no rule to consume it. That gap is
the shared root cause of two top-20 error groups: the `Creature` group's "{t}, discard a creature
card: draw a card." (Selhoff Entomber, Dralnu's Pet) and the `Land` group's "{1}, discard a land
card: draw a card." (Trade Routes, Soul of Windgrace) and "whenever you discard a land card, add
{b}{b}." (Bone Miser).

- **One new child on `Discard<Q>`: `card: SpecifiedCard`** (additive, 2 children of 12 before, 3
  after). Every other deed that takes an object already holds it -- `Sacrifice<Q>` holds a whole
  `PassivePermanent` -- so this brings `discard` in line rather than inventing a shape.
- **`SpecifiedCard`, not `PassiveCard`.** A `PassiveCard` is quantifier-plus-noun and `amount`
  already holds the count, so a `PassiveCard` would carry a second copy of the "a".
  `SpecifiedCard` is exactly kind-plus-specifiers, the part that varies.
- **Not an `Option`.** "card" on its own is already `CardKind::Card`, so the plain wording has a
  perfectly good kind to record and every rule can fill the field. An `Option` would make
  "discard a card" and "discard a creature card" two shapes where they are one construction with
  one noun phrase in it.
- **The six rules now read `SpecifiedCard` instead of `GameTerm::Card`, they were not duplicated
  alongside the old ones.** `GameTerm::Card -> CardKind::Card -> SpecifiedCard` is an existing
  two-step path, so the new element strictly subsumes the old one: keeping both would have given
  every bare "discard a card" two derivations of the same node over the same span, which the
  Earley table resolves by insertion order -- i.e. a tree that flips between runs for no gain.
- What this buys beyond the examples, because `SpecifiedCard` is the general noun phrase: "discard
  a nonland card", "discard an artifact card", "discard an instant or sorcery card" and
  "target player discards a creature card" all parse now, none of them written as a rule.
- Rewritten with `rule!`: 330 lines of longhand became 193 for the same six rules.

## D-163 · "at random" is a tail that wraps the finished clause, in one node generic over what it wraps

`AdverbialManner` is a lexer token that no rule in the grammar consumed: `grep -rn
"AdverbialManner" boseiju_parser/src/ability_tree/rules/` returned nothing, so every ability that
spelled one of its five words died on it. "At random" is the big member -- 292 occurrences over
277 cards -- and it is written the same way after every verb, always last: "discard a card at
random", "target player discards two cards at random", "target opponent reveals a card at
random", "return a creature card at random", "exile a nonland card from their library at random",
"whenever you discard one or more cards at random".

- **It is a modifier on the clause, not a property of the object.** The handover offered an
  `at_random: bool` on `Discard<Q>`; that would have put the same flag on a dozen deeds in turn,
  and it reads the adverbial as something about the card. What chance actually picks depends on
  the verb -- which card leaves the hand for `discard`, which player for `choose`, which card
  comes back for a return -- so there is nothing to record beyond "this performance was random",
  and the clause it qualifies is the whole deed.
- **So a wrapper node, `at_random::AtRandom<T>`, generic over what it wraps**, the way
  `object::OneAmong<T>` is. One node type, one `NodeKind::AtRandom` appended last, and two new
  enum variants: `PlayerAction::AtRandom` and `Deed<F>::AtRandom`. All additive.
- **Two variants and not one, because the two families an active clause can end up in are
  disjoint types.** `rules/player_action.rs` lifts each active deed *straight* into a
  `PlayerAction` -- `DeedActiveForm` is produced by `deed/active_deeds.rs` and then consumed by
  nothing but the shared-subject and "can't" machinery -- so there is no generic active deed
  between the verb and the sentence for a tail to sit on. An `AtRandom` on `DeedActiveForm` is
  therefore a dead end, which is what the first draft of this change was and why it changed
  nothing. A trigger condition, on the other hand, *is* a `DeedPassiveForm`, so the passive side
  needs the one rule for all of its verbs.
- **Two rules, in `rules/at_random.rs`**, named after the node they build rather than filed under
  one verb: `[PlayerAction, "at", "random"] => PlayerAction` and
  `[DeedPassiveForm, "at", "random"] => DeedPassiveForm`. That is what makes every subject and
  every object the verbs already read come along for free -- "target player discards two cards at
  random", "target opponent reveals a card at random" and "discard a creature card at random"
  are none of them written as a rule.
- **What this does not reach: the cost position.** `AtomicCost::Discard` takes the specific
  `DeedDiscardPassive`, not the generic `DeedPassiveForm` (and so does every other cost arm), so
  "{3}, Discard a card at random:" and "Ward—Discard a card at random" still fail. That is ~10
  abilities, and lifting the cost arms onto the generic node is a subtractive change, not this
  one.
- The other four `AdverbialManner` words stay unconsumed on purpose. "Divided evenly" attaches to
  damage and "this way" / "the same way" to a previously-mentioned object; they are different
  problems with different shapes and designing for them here would have guessed.

## D-164 · a put-counters deed is an atomic cost, the mirror of the remove-counters one

`AtomicCost` held `RemoveCounters(RemoveCountersPassive)` and no placement twin, so
"{t}, put a page counter on this artifact: scry 1." (Mazemind Tome) and "cumulative upkeep—put a
-1/-1 counter on this creature." (Aboroth) failed *at* the word "put". Nothing was missing from
the deed side: `rules/deed/put_counters.rs` already builds `DeedPutCountersPassive` and
`passive_deeds.rs` already reduces it to a `DeedPassiveForm`. What was missing was the lift into
a cost.

- **One new variant, `AtomicCost::PutCounters(PutCountersPassive)`** (additive), and one rule in
  `rules/cost/atomic_cost.rs` written exactly like the `RemoveCounters` one directly above it.
  `AtomicCost` is `#[derive(Node)]` with `custom_display`, so the variant costs one display arm
  and nothing else; no `NodeKind` variant, because the node id belongs to the enum.
- Paying by putting a counter on something you control is a real cost in the rules (CR 118.3),
  and it is what cumulative upkeep's age counters, Mazemind Tome's page counters and the
  "put a -1/-1 counter on this creature" upkeeps all are. Reading it as anything other than the
  deed the imperative position already builds would have been a second shape for one action.

## D-165 · choosing a player is its own deed, and the chosen player carries its own voice

"As ~ enters, choose an opponent.", "choose target player.", "each player chooses an opponent."
all died at the end of the clause: `deed/choose.rs` builds a `Choose<Q>` whose object is a
`Characteristic`, and a player is not a characteristic of a card. That node's own doc says so --
"a card that says 'choose a creature' names a creature reference and is an entirely different
sentence" -- so the fix is the different deed, not a wider `Characteristic`.

- **A new node, `deed::choose_player::ChoosePlayer<Q>`** (additive), with the two children the
  sentence has: `player`, the chooser, generic over the deed form exactly as `Choose<Q>` is, and
  `chosen`, the player picked. Plus `DeedNodeKind::ChoosePlayer`, `Deed<F>::ChoosePlayer`,
  `PlayerAction::ChoosePlayer`, and the `ParserNode` pair -- all appended last so that no
  exported id moves.
- **`chosen` is a `ChosenPlayer` enum, not a `PlayerReference<Q>`.** The chooser's voice and the
  chosen player's are independent: "choose target opponent." is an elided "you" choosing a
  *targeted* player, and "each player chooses an opponent." is a passively counted chooser
  picking an untargeted one. Both are in the corpus, so one quantifier parameter cannot carry
  both and the chosen player has to say which kind counted it. `ChosenPlayer::Active` /
  `::Passive` is the smallest honest shape; it is the first either-voice enum in the tree, which
  is why it is written down here.
- The deed's `Q` stays the *chooser's*, mirroring `Choose<Q>` next to it. That is also what makes
  the imperative reach a sentence at all: `PlayerAction::ChoosePlayer` takes the active form, and
  the imperative's elided "you" is active.
- Four rules, not six: implicit-"you" over each chosen voice, plus the two attested explicit
  choosers ("target player chooses an opponent", "each player chooses an opponent") over the
  passive voice. "Each player chooses target opponent" is not a wording, so it is not a rule.
- "Choose an opponent at random." comes free -- D-163's tail attaches to the finished
  `PlayerAction` without knowing what verb made it.

## D-166 · the two remaining readers of "the chosen <characteristic>" keep the characteristic

"the chosen type" and "the chosen name" already read back, as a
`ChosenCharacteristicSpecifier` after "of" and "with". Two other positions write the same
three words and had no rule: the mana a land adds (39 printings of "mana of the chosen color" --
the Gate cycle, Temple of the Dragon Queen, Unknown Shores) and the quality a protection ability
protects from (19 printings of "protection from the chosen color" -- Ward Sliver, Order of the
Stars -- plus Runed Halo's "protection from the chosen card name").

- **`ManaToAdd::ChosenCharacteristic(ManaToAddOfChosenCharacteristic)`** (additive), beside
  `AnyColor` and `AnyOneColor`, with `NodeKind::ManaToAddOfChosenCharacteristic`. One rule in
  `rules/deed/add_mana.rs` over the same `[Number, "mana", "of", ...]` prefix the any-color rules
  take. "add {W} or one mana of the chosen color." comes free -- the oxford-comma-or list already
  joins `ManaToAdd` nodes and does not care which kind each one is.
- **`ProtectionQuality::ChosenCharacteristic(Characteristic)`** (additive), which is exactly the
  growth the node's own doc anticipated: "every other reading needs a different child node", and
  one quality rule plus one variant is all it takes. Coordination comes free too -- the
  "and from <quality>" rule is between two qualities and is blind to their kind.
- **Both keep the `Characteristic` rather than assuming the colour**, even though colour is the
  only attested one for mana. Matching `ParserNode::Characteristic` and then `Err`-ing on the
  non-colour variants would fail the whole card, and the id side cannot discriminate them -- one
  `NodeKind::Characteristic` covers all seven. Keeping the child is both the safe reading and the
  true one: what the card says is "the chosen *color*", and that word is information.
- Protection's quality rule stops before "from", because the keyword rule above it already
  consumes the preposition; the specifier rules consume theirs because nothing else does. Same
  three words, two different places the preposition lands.

## D-167 · one end of an ordered zone is a `ZoneReference`, not a child of the deeds that use it

"put target artifact on the bottom of its owner's library", "exile cards from the top of your
library", "put the rest on top of your library in any order" -- the corpus writes "the bottom of
<zone>" about 590 times and "top of <zone>" about 270, and none of it parsed.

- **`ZoneReference::PositionInZone(PositionInZone)`** (additive), appended last so no existing
  zone-reference id moves. `PositionInZone` holds a `ZonePositionKind` (`Top` / `Bottom`) and a
  `Box<ZoneReference>`; `NodeKind::ZoneReferencePositionInZone`, plus the
  `ZonePositionKindIdMarker` / `ZonePositionKind(..)` pair the span-only enums use.
- **Why a `ZoneReference` and not a new child on `MoveCard`.** English puts the end of a zone
  exactly where a whole zone goes, so making it a zone reference is what makes every existing
  "put <card> into <zone>", "put <card> from <zone> ..." and "exile <card> from <zone>" rule reach
  it without being touched -- which is where most of the gain came from: "from the top of your
  library" is another ~250 printings and needed no rule of its own. A child on `MoveCard` would
  have been one deed's answer to a noun phrase that is not about that deed.
  The price is that a deed which can only take a whole zone will now accept an end of one. That
  is the same permissiveness `ZoneReference::Anywhere` already has, and the grammar is ambiguous
  on purpose; no reduction can return `Err` because of it.
- **The zone it qualifies is a full `ZoneReference`, not an `OwnedZone`.** "the bottom of its
  owner's library", "the top of that player's library" and "the bottom of their owners'
  libraries" are then one rule each, because `rules/zone.rs` already builds all three.
- **The preposition belongs to the verb, not to the position**, so the two rules stop at the noun
  phrase: "on"/"from"/"into" is supplied by whatever rule consumes the zone. The one thing that
  was missing on that side is that `rules/deed/move_card.rs` generated its put rules over "onto"
  and "into" only; "on" is now the third entry in that list, which is the whole of the change
  there.
- **The article is optional, as two rules rather than an `Option`.** English drops it after "on":
  the corpus writes "on top of your library" and "on the bottom of your library" and never "on
  the top of". A rule is keyed on a fixed sequence of ids, so an optional element is two rules.
- **`ZonePositionKind` has two variants where the lexer's `AdverbialPositional` has four.** "back"
  and "just beneath" are not positions *in a zone* -- "back" is where a card goes face down and
  "just beneath" counts from the top -- so they key no rule here, and the reduction's mapping
  function has an unreachable `Err` arm for them. The mapping is a free function because a
  reduction is a plain `fn` pointer and cannot capture the end its rule was generated for; it
  reads it back out of the token that matched, the same trick `rules/zone.rs` already uses for
  the three ownable zones.

## D-168 · an ability on the stack is a `SpellKind`, not a kind enum of its own

"counter target spell or ability", "counter up to four target spells and/or abilities", "spells
and abilities can't be countered" -- the corpus coordinates the two stack objects in one noun
phrase, and nothing on the ability side parsed.

- **`object::kind::StackAbilityKind`** (additive, new node), the five words a card uses for an
  ability on the stack: "ability", "activated ability", "triggered ability", "loyalty ability",
  "final chapter ability". A leaf with one dummy-terminal child per word, built exactly like
  `state::CreatureState`, because there is no family of specifiers behind those words the way
  there is behind a permanent. `NodeKind::StackAbilityKindIdMarker` and
  `NodeKind::StackAbilityKind(..)`, the pair the span-only enums use.
- **`SpellKind::Ability(StackAbilityKind)`** (additive), appended last so no existing spell-kind
  id moves. The variant goes *there* and not in a new kind enum because that is where the corpus
  puts it: `SpellKind`'s own `OneAmong` is what joins "spell" to "ability", and the "and/or" rule
  in `rules/object_kind/spell_kind.rs` was already written with
  "counter up to four target spells and/or abilities" as its stated example -- it simply had
  nothing to put on the right-hand side. All the coordination, the serial comma and the
  `target`/`up to four target` counts above it come free.
- **`SpellKind` is the stack-object kind in all but name**, and two `Fixme`s in the tree say so:
  `CounterKeywordAction.spell` carries `/* Fixme: spell or ability */` and
  `ConditionStackObjectHasState.stack_obj` carries `/* Fixme: stack object */`. Renaming the
  `Spell` family to `StackObject` is subtractive and not mine; widening its kind is additive and
  is the step in that direction. Nothing here makes the rename harder.
- Five words, five rules, generated over the lexer's `AbilityKind` the way the ownable zones are
  generated over `OwnableZone`, with a free function mapping the matched token back to the tree
  kind (a reduction is a `fn` pointer and cannot capture the word its rule was generated for).
  The match over the five words is total, so the function returns the kind rather than a
  `Result`: there is no arm that could fail the card.

## D-169 · "becomes the target of" is a deed of its own, the passive-only twin of `BecomesBlocked`

216 printings write "becomes the target of", 110 of them with "this creature" as the subject, and
none of it parsed.

- **`deed::becomes_the_target::BecomesTheTarget<Q>`** (additive, new node) with
  `NodeKind::DeedKind(DeedNodeKind::BecomesTheTarget)` and
  `Deed::BecomesTheTarget(..)` appended last. Two children: `object`, what becomes the target,
  and `stack_obj`, what targeted it.
- **Why a node and not two rules on an existing deed.** It is the exact shape of
  `BecomesBlocked` -- an object, and the thing that did it to it -- and the same argument applies:
  English writes this one in the *passive only*, so the participant the text names first is the
  one the deed happens to. There is no "<spell> targets <creature>" wording anywhere in the
  corpus to read an active voice off, which is why "the target of" is consumed as one piece rather
  than built out of a `CountSpecifier::Target` that means something else everywhere else.
- **`object` is a `Permanent<Q>`, not a `Creature<Q>`.** The corpus subjects are "this creature"
  (110), "equipped creature", "enchanted creature", "a permanent you control", "this
  enchantment", "this artifact". A creature reaches a permanent through the existing
  creature-to-permanent lifting rule in `rules/object/permanent.rs`, so typing the child as the
  wider of the two makes both spellings one rule instead of two. `BecomesBlocked` takes a creature
  because only a creature can be blocked; anything can be targeted.
- **`stack_obj` is required where `BecomesBlocked`'s blocker is optional**: every printing goes on
  to say "of <stack object>". It is a `PassiveSpell`, which is what D-168 made able to carry
  "a spell or ability" -- the two decisions are one fix in two halves, and the 125 printings of
  "becomes the target of a spell or ability an opponent controls" need both.
- Four rules: active and passive subject, each over the two tenses of "become" the corpus writes,
  generated the way `becomes_blocked.rs` generates its eight. The active form is lifted into
  `DeedActiveForm` and the passive into `DeedPassiveForm`, so a trigger condition reads it.

## D-170 · attaching one permanent to another is a deed, and an active deed reaches an imperative through `PlayerAction`

152 abilities write "attach <object> to <host>" and none of it parsed. The group is unusually
homogeneous -- one shape, varying only over the ordinary object vocabulary -- so it is one rule.

- **`deed::attach::Attach<Q>`** (additive, new node) with
  `NodeKind::DeedKind(DeedNodeKind::Attach)`, `Deed::Attach(..)` appended last, and
  `PlayerAction::Attach(..)` appended last. Two children: `object`, the Equipment/Aura/
  Fortification that moves, and `host`, what it ends up attached to.
- **Both children are `Permanent<Q>`, not narrower types.** The host is written as "target
  creature you control" most of the time but also "~", "it", "that creature", "another permanent
  of that type" and "a land of their choice"; the object as "target equipment", "this aura", "it",
  "all equipment you control", "any number of target equipment". Typing both as the widest object
  family makes the quantifiers, the anaphora and the relative clauses all come for free from the
  object rules, and leaves the object-vs-host distinction to the child order rather than to two
  narrower node types that would each need their own lifting rules.
- **Active-only.** Every printing is an instruction. The passive voice of this verb is not an
  event in the corpus -- it is the object specifier "target aura attached to a creature", which
  already lives on the object side -- so there is no `AttachPassive` rule and no
  `DeedAttachPassive` parser node. The `AttachPassive` type alias exists for symmetry because
  `Deed<F>` is generic over the form and names the type for both.
- **An active deed becomes an imperative through `rules/player_action.rs`, not through
  `DeedActiveForm`.** This is the whole reason iteration 127 wrote this deed, found the rule was
  never reached, and reverted it. `rules/deed/active_deeds.rs` lifts every `Deed<Active>` node
  into `ParserNode::DeedActiveForm`, which reads like the generic active-deed node and is the
  obvious thing to register a new deed in -- but `DeedActiveForm` is consumed by exactly one
  module, `deed/active_shared_subject.rs`, and nothing on the path from a bare imperative to
  `AbilityTree` ever expects it. The imperative path is
  `Deed<Verb>Active -> PlayerAction -> Imperative -> ...`, and `PlayerAction` is a deliberate
  barrier ("a sublist of the deeds in the active form, acting as a barrier to prevent any deed
  from being a player action"). So **a new active deed needs two lifting rules**: one in
  `rules/deed/active_deeds.rs` for the shared-subject and trigger-condition readings, and one in
  `rules/player_action.rs` plus a `PlayerAction` variant for the imperative reading. Registering
  only the first produces a rule the Earley predictor never reaches, which presents exactly like
  an unregistered module: the parse fails on the verb itself, at position 0.

## D-171 · "until your next turn" is a `ForwardDuration` of its own

70 abilities in the `Until` group say "until your next turn" and none of it lexed: the words came
through as `Until` + `Your` + `Next` + `Turn` and no rule reads that sequence.

- **`terminal::ForwardDuration::UntilYourNextTurn`** (additive, new variant on an existing node
  enum), appended last, with a text arm in the same `TryFrom<&LexerSpan>` table that already holds
  "until end of turn", "until the end of your next turn" and "for the rest of the game". This
  family has always been whole-phrase vocabulary rather than grammar, so the fix belongs in the
  lexer table and not in a rule that re-reads the four words.
- **It is not `UntilEndOfYourNextTurn`.** "until your next turn" ends at the *beginning* of your
  next turn and is the shorter of the two; folding them together would lose the distinction in
  every tree that carries a duration.
- One lifting rule in `rules/time.rs`, the same single-token rule the other two durations have.
  Both reading positions -- trailing ("it gains haste until your next turn") and sentence-initial
  ("until your next turn, creatures can't attack you") -- already go through
  `ParserNode::ForwardDuration`, so one rule covers both.
- **Not done: "until your next upkeep" (2 printings) and "until your next end step" (6).** Those
  want "until your next <step or phase>" read generically, which the current design cannot carry:
  `ParserNode::ForwardDuration` holds the *lexer*'s `ForwardDuration`, so a duration that names a
  step would need the lexer enum to reference `boseiju_tree`'s `StepOrPhase`, and the dependency
  runs the other way. The honest options are a recursive `UntilYourNextStep(terminal::Step)`
  variant with one text arm per step, or moving `ParserNode::ForwardDuration` onto a tree-side
  duration type; neither is worth 8 printings today.

## D-172 · "exile `<object>` until `<event>`" is a duration on the move, not a new deed

85 abilities in the `Until` group end with "until `<permanent>` leaves the battlefield" and 83 of
them are the same sentence: "when this `<kind>` enters, exile `<object>` until this `<kind>` leaves
the battlefield." (Banisher Priest, Banishing Light, Stasis Snare, Fairgrounds Warden, Temporary
Lockdown, Consulate Crackdown, …). The other two are "target land becomes a forest until this
creature leaves the battlefield", whose left-hand side does not parse for unrelated reasons.

- **A new sixth child `until` on `move_card::MoveCard<Q>`** (additive, a new child on an existing
  node, appended last so no existing child moves), typed
  `Option<Box<deed::Deed<deed::form::PassiveForm>>>`. `None` is "the text did not say", exactly as
  for the `controller` and `state` children beside it: an ordinary "exile target creature." is a
  move with no end. Boxed because `Deed<PassiveForm>` reaches back to `MoveCard<PassiveQuantifier>`
  and the crate would not compile with the cycle unbroken.
- **Not a new deed.** CR 610.3 reads "exile it until ~ leaves the battlefield" as one exile plus a
  delayed return, not as a different action from exiling: the object, the source zone and the
  destination are all the ones `MoveCard` already carries, and only *how long it stays there* is
  new. A second deed would have had to duplicate all five participants to add the sixth.
- **The event is a generic `Deed<PassiveForm>`, not a `LeavesTheBattlefield`.** An until-clause
  names an event, and `ParserNode::DeedPassiveForm` is already the grammar's node for "an event,
  written passively" -- the same barrier every trigger condition goes through. Keying the rule on
  it means the one rule reads "until this enchantment leaves the battlefield", "until ~ leaves the
  battlefield" and any passive event added later, where keying it on `DeedLtb` would have read one
  wording and needed a second rule per event afterwards.
- **It is not a `ForwardDuration`.** `ParserNode::ForwardDuration` carries the *lexer*'s
  `ForwardDuration` enum (D-171's last bullet), so a duration naming a permanent cannot live
  there: the lexer would have to reference `boseiju_tree` and the dependency runs the other way.
  Keeping the event duration on the deed that takes it avoids that wall entirely, at the cost of
  not sharing a node with "until end of turn" -- which no exile wording uses anyway.
- **One rule, written over the finished deed** in `rules/deed/move_card.rs`, next to the two
  "`<active move card deed>` under `<player>`'s control" rules that use the same shape. Every way
  of spelling the move takes the clause for free, and the quantifiers ("target", "all", "each",
  "up to one", "that") all come from the object rules.

## D-173 · "for each `<card>`" is the card sibling of "for each `<permanent>`", and needs its own count node

`rules/player_action/for_each.rs` reads "`<player action>` for each `<permanent>`" and
"`<player action>` for `<game state number>`", and nothing in between: "you gain 1 life for each
card in your hand.", "add {b} for each creature card in your graveyard." and the other ~75
abilities in the `Dot` group that count *cards* had no rule. A card in a hand or a graveyard is
not a permanent [CR 110.1], so "each card in your hand" reduces to `ParserNode::CardActive` and
nothing lifts it to `PermanentActive`.

- **`game_state_number::NumberOfActiveCards`** (additive, a new node type, a new
  `NodeKind::NumberOfActiveCards` appended last, and a new `GameStateNumber` variant appended
  last), holding one `object::ActiveCard`. It is to `NumberOfCards` exactly what
  `NumberOfActivePermanents` is to `NumberOfPermanents`: the bare-plural form ("the number of
  cards in your hand") carries no quantifier of its own, while this one counts a reference that
  brought its own "each".
- **Not a reuse of `NumberOfCards`.** That node holds a bare `SpecifiedCard` on purpose -- "the
  number of" *is* the quantification there -- so feeding it "each creature card in your graveyard"
  would have meant throwing the `All` quantifier away at the door. The permanent pair already
  settled this question the same way, and the two pairs now read alike.
- **One rule**, beside the permanent rule it mirrors, keyed on `PlayerAction + For + CardActive`.
  It overlaps the permanent rule for a phrase like "each creature you control", which is both a
  permanent reference and a card reference; that is an ambiguity, not a conflict -- neither
  reduction can fail, so the Earley table keeps whichever derivation it saw first and the card
  parses either way.

## D-174 · "for each `<player>`" is the player sibling of "for each `<permanent>`" and "for each `<card>`"

`rules/player_action/for_each.rs` read "`<player action>` for each `<permanent>`", "`<player
action>` for each `<card>`" (D-173) and "`<player action>` for `<game state number>`", and nothing
for players: "you gain 1 life for each player.", "you gain 1 life for each opponent.", "create a
treasure token for each opponent." had no rule. A player is neither a permanent nor a card
[CR 109.1], so "each opponent" reduces to `ParserNode::PlayerActive` and nothing lifts it to
either object reference the two existing rules read.

- **`game_state_number::NumberOfActivePlayers`** (additive: a new node type, a new
  `NodeKind::NumberOfActivePlayers` appended last, and a new `GameStateNumber` variant appended
  last), holding one `player::ActivePlayerReference`. It is the exact shape of
  `NumberOfActivePermanents` and `NumberOfActiveCards` beside it, down to the hand-written `Node`
  impl those two use, so the three counts read alike.
- **Named `NumberOfActivePlayers`, not `NumberOfPlayers`.** There is no passive
  "the number of players" count today, but the two existing pairs reserve the unprefixed name for
  the bare-plural form ("the number of cards in your hand"), so taking it here would have forced a
  rename when that form turns up.
- **One rule**, beside the two it mirrors, keyed on `PlayerAction + For + PlayerActive`. It reads
  the "each" off the reference, which already carries it as an active count specifier by the time
  "for" is read, so every specifier the player reference grows later is picked up for free.
- Measured in the corpus: "for each opponent" is written 128 times and "for each player" 24, and
  the commonest two specifier wordings on top of it -- "for each opponent other than defending
  player" (30) and "for each opponent you attacked this combat" (14) -- still fail *inside the
  player reference*, at `Other` and `You`, not at this rule. Those are player-specifier gaps and
  the next step on this family.

## D-175 · "for the first time each turn" is a child of the trigger condition, not one of its conditions

52 abilities append "for the first time each turn" to a trigger event -- "whenever you gain life
for the first time each turn, surveil 1.", "whenever this creature becomes the target of a spell
or ability for the first time each turn, counter that spell or ability." -- and had no rule; the
`For` group was the parse's resting place for all of them.

- **A new child `frequency: Option<TriggerFrequency>` on `TriggerCondition`** (additive, appended
  last so no existing child index moves), not a new `Condition` variant in the `condition` field
  beside it. CR 603.2 makes "for the first time each turn" part of the trigger event itself, while
  `TriggerCondition::condition` is where the intervening-if lives; and the two are written at once
  ("whenever an opponent loses life for the first time during each of their turns"), so sharing
  one field would have meant one of them silently losing its reading. `None` is the unlimited
  "whenever you gain life" every rule before this one built.
- **`TriggerFrequency { occurrence: FlatNumber, window: OccurrenceWindow }`** (a new node type, a
  new `NodeKind::TriggerFrequency`, and `NodeKind::OccurrenceWindow` for the window). The event is
  not repeated in it: the ability has exactly one, and it is the `kind` of the trigger condition
  the frequency hangs off. The ordinal is read off the text rather than fixed at one, so "for the
  second time each turn" would need no new node.
- **`OccurrenceWindow` names all three windows the corpus writes** -- "each turn",
  "during each of your turns", "during each of their turns" -- but **only the bare "each turn" has
  a rule**: it is 52 of the 55 printings, and the other two do not share a token shape with it or
  with each other ("your" reaches the parser as `AmbiguousToken::Your`, "their" as
  `EnglishPossessive::Their`), so they want a rule each rather than a generated family.
- **One rule, written over the *finished* trigger condition**, the same shape D-172 used for the
  until-clause: "when", "whenever", "at `<instant>`" and the two "during your turn" forms all take
  the clause for free and none of them needs a copy of the rule.
- "time" has no token of its own -- it reaches the parser as `NamedVote::Time`, the only token the
  lexer has for the bare word. Matching it is not a statement that this is a vote; giving the word
  a token of its own would have meant touching "time counter" and every vote wording.

## D-176 · a zone change written in the passive voice is the same move deed, and its source zone is a postfix clause

"whenever a creature is put into a graveyard from the battlefield, ...", "when this card is put
into your graveyard from your library, ...", "when this aura is put into a graveyard from the
battlefield, ..." are the form nearly every zone-change trigger takes -- 290 printings of
"is/are put into `<zone>`" -- and none of them had a rule. `rules/event.rs` builds an `Event` out
of a `DeedPassiveForm`, and `deed/move_card.rs` had no passive-voice move at all: only the active
imperative "put `<card>` into `<zone>`" and the two "exile `<passive object>`" cost readings.

- **The passive voice reduces to the same `MoveCard` deed as the imperative**, with the object
  that changed zone as the deed's `card` rather than as the object of the verb. No new node: a
  move is a move however the sentence arranges it, and the surrounding `Event` is what says this
  one is being listened for rather than performed.
- **Two rules per subject kind, generated over the two tenses of "be".** "put" is its own past
  participle, so the lexer hands it over in `Tense::BaseForm` here as well and the passive voice
  is carried entirely by the "is"/"are" in front of it. A tense is part of a token's id
  [`Tensed::id`], so "is put" and "are put" cannot be one rule.
- **Only "into" is generated, not "on" or "onto".** "are put on `<object>`" outnumbers "is put
  into `<zone>`" in the corpus and is not this deed at all -- it is counters being put on a
  permanent, which `deed/put_counters.rs` reads -- and a move written with "on" names an end of
  an ordered zone, which the active rules already carry.
- **"from `<zone>`" is a postfix rule over the finished passive deed**, the shape this file
  already uses for "under `<player>`'s control", the status word and the until-clause. The clause
  follows the whole move however the move was spelled, so one rule covers every spelling of it;
  the deed written without the clause carries the unsaid source its own rule chose and this rule
  replaces it. The unsaid source is `Anywhere` for a card, which may have been in any zone, and
  `TheBattlefield` for a permanent, which can only have been there [CR 110.1] -- the same choice
  the active rules beside them already make.
- **"anywhere" became a `ZoneReference`** (`rules/zone.rs`), which it was not: 40 printings write
  the source out as "from anywhere" and `ZoneReference::Anywhere` was only ever built implicitly,
  by a rule saying the text did not name a zone. Here a word in the text carries it.

## D-177 · "return `<card>` to `<zone>`" is the card twin of the permanent return, and its source is unsaid

`deed/move_card.rs` read "return `<active permanent>` to `<zone>`" and "return `<active card>`
from `<zone>` to `<zone>`", and nothing for a card returned with no source named -- which is what
every aura writes: "when enchanted creature dies, return that card to its owner's hand.", "when
~ dies, return this card to your hand.", "exile target creature you control, then return that
card to the battlefield under its owner's control." The creature left the battlefield as the
trigger fired, so the object the deed moves is a card and not a permanent, and no clause says
where it is.

- **One rule, between the two it sits between.** `from` is `Anywhere`, for the reason the
  "put `<active card>` into `<zone>`" rule above it gives: the text did not say, and a card may be
  anywhere. The permanent rule can say `TheBattlefield` instead only because a permanent can be
  nowhere else [CR 110.1].
- The "under `<player>`'s control" postfix rule already in the file takes it from there, so
  "return that card to the battlefield under your control." needed nothing of its own.

## D-178 · "your `<ordinal>` card/spell each turn" is a trigger frequency, not a count on the object

The `Ordinal` group's two biggest families are triggers that count occurrences of their own event
inside a turn: "whenever you draw your second card each turn, create two 1/1 black rat creature
tokens." (73 printings of "draw(s) your/their `<ordinal>` card") and "whenever a player casts their
second spell each turn, proliferate." (111 printings of "cast(s) your/their `<ordinal>`
`<kind>` spell", 89 of them with the bare "each turn" window). Both gave up on the `Ordinal`.

- **The ordinal is the `TriggerFrequency` D-175 added, not a quantifier on the thing drawn or
  cast.** "Your second card" is *one* card -- the second one of the turn -- and "your second spell"
  is one spell, so the event underneath is exactly the "you draw a card" / "you cast a spell" the
  existing rules build, with a flat count of one, and everything the ordinal says is
  `{ occurrence: N, window: EachTurn }`. Reading it as a count on the object would have claimed the
  player draws two cards. No tree change: D-175's node already says "which numbered occurrence,
  inside a window that starts over", and the ordinal is read off the text there too.
- **Each rule spans the whole trigger condition, from the opening "when"/"whenever" to "turn".**
  This is the one thing D-175's postfix shape cannot do: there the frequency clause followed the
  finished condition, so one rule served every opener; here the ordinal sits *inside* the event
  phrase while the window trails it, and the ordinal has nowhere to wait in between. A rule that
  stopped at the object would have had to drop it.
- **Eight rules, generated over four openings × two verbs.** The openings are
  ("whenever"|"when") × (`BaseForm` + "your" | `ThirdPersonSingularPresent` + "their"): the
  possessive agrees with the subject, so only two of the four subject pairings are English, and
  `PlayerPassive` covers "you", "a player" and "an opponent" alike -- the agreement of the verb is
  the only thing that tells them apart. "Card" is a bare `GameTerm` and the spell is a
  `SpecifiedSpell`, which is what lets "your first instant or sorcery spell" and "their first
  noncreature spell" ride along for free.
- **Only the bare "each turn" window**, the same cut D-175 made and for the same reason: it is 89
  of the 111 cast printings, and "during each opponent's turn" (9) wants a new `OccurrenceWindow`
  variant while "in a turn" (6) is a different number of tokens and so a second family of eight.
- Not covered, and a different node family: "the first spell you cast each turn has cascade" (34
  printings). There the ordinal selects an object a continuous effect then modifies, with no
  trigger condition to hang a frequency on, so it needs an ordinal *specifier* on the spell
  reference rather than this.

## D-179 · A move onto the battlefield carries the counters the object arrives with

"return target creature card from your graveyard to the battlefield **with a finality counter on
it**" is the single most common unparsed counter wording in the corpus: 511 failing abilities end
in a "with `<n>` `<counter>` counters on it" tail, 68 of them on a move onto the battlefield and
another 18 on "`<permanent>` enters tapped with …". The tail was readable in exactly one place --
`replacement_effect/etb_replacement.rs` builds `EtbModifier::WithCounters` for the bare
"`<permanent>` enters with `<n>` `<counter>` on it" -- and nowhere else.

- **`MoveCard` gains a seventh child, `counters`.** The counters are part of how the object
  arrives, the same kind of statement `state` ("put it onto the battlefield tapped") and
  `controller` ("under its owner's control") already make, so they belong on the move rather than
  on a replacement effect the move does not have. It is a `HeapArrayVec<CounterOnPermanent, 6>`
  rather than an `Option` because the text may list two kinds at once ("with a hexproof counter
  and an indestructible counter on it"); empty is "the text did not say", which is every move that
  is not onto the battlefield. Six is `MAX_CHILDREN_PER_NODE` minus the six children `MoveCard`
  already has.
- **`CounterOnPermanent` becomes a parser node of its own.** "`<number>` `<counter>`" was spelled
  out inline in every rule that needed it, which costs one generated rule per counter kind *per
  wording* -- 504 of them, and the corpus wants this phrase in at least three more places. One
  generated family in `rules/deed/put_counters.rs` reduces "`<number>` `<counter>`" to
  `ParserNode::CounterOnPermanent`, and each consumer is then a single rule. The existing
  `etb_with_counter` and `put_counters` families are left as they are: they work, and rewriting
  them through the new node is a change to code the corpus already depends on.
- **The consumers are postfix rules over the finished deed**, the shape `move_card.rs` already
  uses for "tapped", "under `<player>`'s control" and "until `<event>`": the tail follows the whole
  move however the move was spelled, so one rule covers every spelling of it. That makes "exile ~
  with three time counters on it." and "return this card from your graveyard to the battlefield
  tapped with two +1/+1 counters on it." fall out for free, the second by chaining onto the
  "tapped" rule's output.
- **"`<permanent>` enters tapped with `<n>` `<counter>` on it" is one rule, not a postfix.** The
  `EtbReplacementEffect`'s modifier list can hold the state and the counters together, but
  `ReplacementEffect` is an enum and a postfix rule over it would have to `Err` on every variant
  that is not `Etb` -- which fails the whole card. So the combined wording is spelled out as its
  own rule and the modifier list is built with both entries.
- Not covered: "with an **additional** +1/+1 counter on it" (26 failing abilities, the `Additional`
  group). "Additional" is not a number, it is a statement about counters the object would already
  have arrived with, and no node carries that.

## D-180 · "`<noun>` `<participle>` this way" is a specifier on the noun, carrying the anaphor the prefix form already has

"destroy all creatures. **creatures destroyed this way** can't be regenerated." and "you gain 1
life for **each card exiled this way**" are the postfix half of an anaphor the tree already knew:
`object::AffectedByDeed` names "the object the ability just performed `<deed>` on", and
`rules/object/affected_by_deed.rs` reads it *before* the noun ("the exiled card", "the sacrificed
creature"). 149 failing abilities give up exactly on the participle of the postfix spelling, which
is 149 noun phrases the grammar read right up to the word that restricts them.

- **It is a specifier, not a reference.** The prefix form replaces the whole noun phrase, which is
  right for "the exiled card": the article is part of the anaphor and there is nothing else to
  say. The postfix form does not — "each nonland card revealed this way" keeps its count and its
  `Non` specifier, and "all land cards revealed this way" keeps both plus its type. So the words
  lift into each family's specifier enum and the families' existing "`<kind>` `<specifiers>`" rules
  place them, which is where English already put them. No placement rule, and every count and
  every sibling specifier comes along for free.
- **The payload is `AffectedByDeed` itself, not a new node.** The two positions say the same thing
  about the same deed; only their grammatical role differs, and the role is already recorded by
  which enum the node sits in. A parallel `AffectedThisWaySpecifier` node would carry the same one
  field, render the same line and have to be kept in step with it. So six specifier enums gain an
  `AffectedThisWay(AffectedByDeed)` variant, appended last so no existing variant id moves, and
  `AffectedByDeed` gains a `Default` because `rule!` puts `Default::default()` on the id side and
  `mtg_data::KeywordAction` (generated, read-only) has none.
- **The participle list is shared with the prefix module.** `deed_tokens()` and `named_deed()`
  become `pub(crate)`, and "destroyed" and "countered" join them. A participle in that list is
  understood in both positions at once, which is the point: the corpus writes "sacrificed" both
  ways and there is no reading on which the two disagree. The prefix reading of a participle the
  corpus only writes postfixed ("the destroyed creature") costs one unreachable rule.
- **The spell family is left out.** "a spell countered this way" is only ever written as the
  subject of a condition ("if a spell is countered this way"), never as a noun phrase a deed is
  done to, so a `SpellSpecifier` variant would be a rule nothing can reach.
- Not covered: "**a** creature destroyed this way can't be regenerated." (6 printings). "a
  `<noun>`" reduces to a passive quantifier only, and the "can't be regenerated" clause wants an
  active subject; giving the indefinite article an active reading is a change in a very common
  position and belongs in its own iteration. Also not covered: the participles that are not deeds
  done to an object -- "`<n>` damage dealt this way", "life lost this way", "counters removed this
  way" -- which are amounts, not objects, and want a number rather than a specifier.

## D-181 · "you may play an additional land" raises a rule's allowance, so it is not a permitted deed

"you may play an additional land on each of your turns." (Exploration, Aesi, Oracle of Mul Daya and
17 more) and "you may play up to three additional lands this turn." (Summer Bloom) read like the
permissions `continuous_effect_kind/modify_rules_effects/deed_may_happen.rs` builds, and they are
not. 33 failing abilities give up on the word "additional".

- **It is an allowance, not a permission.** `DeedMayHappenEffect` grants a deed the rules forbid:
  "you may play lands from your graveyard." is illegal without it. Playing a land is already legal
  -- what this wording changes is the *limit* on how many times per turn it may be done (CR 305.2,
  505.5b). That limit is a rule and not a characteristic of any object, so the new
  `modify_rules::AdditionalLandPlaysEffect` sits beside `MaximumHandSizeEffect`, which is the other
  effect in the family that edits a number the rules keep rather than forbidding an action.
- **No land is a child of it.** Reading "an additional land" as a land reference and feeding it to
  the existing `may play <card>` rule would have been one line, and it would have been a lie: there
  is no land to point at, and every printing says exactly "`<n>` additional land(s)" with no
  further description, because what is named is a number of extra plays. So the node carries the
  player and a count, and nothing else.
- **The count is a whole `Number`.** "an", "two", "up to three" and "x" are the four spellings the
  corpus writes, and `Number` already reads the last three; the article is read as `Flat(1)` over
  its own span, which is the only text that says "one". Two rules cover all four.
- **"on each of your turns" is the postfix "during your turn".** D-noted here rather than in the
  land module because the rule is generic: `rules/continuous_effect.rs` already turns the fronted
  "during your turn, `<effect kind>`" into `Condition::ThisIsYourTurn` on the wrapping
  `ContinuousEffect`, and the trailing five words say the same thing about any effect kind. The
  plural is not a repetition count -- an undated continuous effect lasts as long as its source --
  it only says which turns the effect is live on. "this turn" needs nothing: it is a duration and
  the generated continuous effect above already reads it.
- Not covered: "each player may play an additional land on each of **their** turns." (3 printings).
  "their" reaches the parser as `EnglishPossessive::Their` where "your" is `AmbiguousToken::Your`,
  so it wants its own rule, and the condition it would build does not exist --
  `ConditionThisIsYourTurn` carries no player and "their" is an anaphor to the subject, not to you.
  A `ConditionThisIsPlayersTurn { player }` would be additive, but "their" has no reduction to a
  player reference to feed it. Also not covered: "as long as you control another elf, you may play
  an additional land on each of your turns." (Thranduil's Company), where both clauses want
  `ContinuousEffect.condition` and only one can have it.

## D-182 · "additional" in front of a count is a reading of the number, not of the thing counted

"draw an **additional** card.", "each other creature you control enters with an **additional**
+1/+1 counter on it." and "you lose 2 life for each **additional** card drawn this way" are three
unrelated families -- a draw deed, an enters-with-counters replacement and a count -- that fail on
the same word, 34 abilities between them, and D-179 left the counter half open for want of a node
that could carry "additional".

- **The node is a `Number`.** "Additional" says the count is this much *more* than the count that
  would otherwise apply, which makes it a reading of the number in exactly the way
  `UpToNumber` ("up to three") and `OrMoreNumber` ("three or more") are: neither of those is a
  quantity either, both bound or shift one. So `number::AdditionalNumber` wraps a whole `Number`
  and `Number` gains an `Additional` variant, appended last so that no existing variant id moves.
  Reading it as a specifier on the counted noun instead would have needed one variant per family
  and would have put the word on the card where it belongs on the count.
- **One rule covers every spelling.** "`<number>` additional" is the whole grammar of it, because
  the number in front is already read: "an" reduces to `Flat(1)` in `number/english_numbers.rs`,
  "two" to `Flat(2)`, "x" to `X` and "up to three" to `UpTo`. Every consumer that already takes a
  `Number` -- the draw deed, `CounterOnPermanent`, the mana amount -- gets the wording for free and
  needs to know nothing about the word.
- Not covered: "with an additional **time** counter on it." (1 printing). The lexer has an
  "additional time" token for the 54 printings of "copy that spell an additional time", and `lex`
  takes the longest match, so this one card lexes as "additional time" + "counter". One printing is
  not worth splitting the token over.

## D-183 · one deed node for every keyword action that takes no argument

`proliferate.` (77 failing abilities), `manifest dread.` (31), `venture into the dungeon.` (30),
`learn.` (25), `populate.` (24), `forage.` (13) and the tail of `time travel` / `planeswalk` /
`set in motion` / `roll to visit your attractions` / `open an attraction` are one family, ~218
abilities, and they all have the same shape: the keyword *is* the whole deed and the text names
nothing but who performs it.

- **One node, not one per keyword.** `boseiju_lexer::terminal::StandaloneKeywordAction` already
  enumerates exactly these thirteen keywords. `deed::standalone_keyword_action::StandaloneKeywordAction<Q>`
  is `Investigate`'s shape -- a `PlayerReference<Q>` and nothing else -- plus the keyword as data,
  the way `object::AffectedByDeed` already carries an `mtg_data::KeywordAction`. A node per keyword
  would have been thirteen copies of the same struct, and there is nothing in the tree that tells
  them apart. New `DeedNodeKind::StandaloneKeywordAction`, new `Deed::StandaloneKeywordAction` and
  new `PlayerAction::StandaloneKeywordAction`, all appended last.
- **The rules are generated per keyword, because a rule id is.**
  `intermediate::KeywordAction`'s `Idris::id` is its `mtg_data::KeywordAction`'s, so one rule keyed
  on "any keyword action" does not exist: `rules/deed/standalone_keyword_action.rs` maps
  `StandaloneKeywordAction::all()` to five rules each with the `<pattern> = <expression>` form that
  `rules/zone.rs` uses. `Investigate` and `Shuffle` are filtered out -- both already have a deed
  node and rules of their own, and a second derivation of "investigate." would only add an
  ambiguity that says the same thing.
- **A bare imperative deed needs the `PlayerAction` lift, not just the `DeedActiveForm` one.**
  This cost most of the iteration. `rules/deed/active_deeds.rs` lifts every `Deed*Active` node into
  `DeedActiveForm`, which reads like *the* generic deed position, but a whole-sentence imperative
  ("investigate.", "proliferate.") reaches `Statement` through
  `rules/player_action.rs` -> `ParserNode::PlayerAction` instead, and `DeedActiveForm` feeds the
  event/trigger side. A new argument-less deed therefore wants **three** lift rules --
  `active_deeds.rs`, `passive_deeds.rs` and `player_action.rs` -- and with only the first two the
  rule compiles, registers, and is never reached by any card. The symptom is a group that does not
  move and a `debug` expectation list that never mentions the new node.
- Not covered: "proliferate x times", "populate x times", "investigate three times" -- a repetition
  of the whole deed, the same gap `Investigate` already has, and one rule over
  `<player action> <number> times` would close it for every deed at once.

## D-184 · a sentence that names its own participants is a childless deed

"you become the monarch." (45 failing abilities) and "the ring tempts you." (39) are the next two
wordings after D-183's family, and they look like it without being it. Each is already **one**
`Token::PlayerAction` covering the whole clause -- `PlayerAction::YouBecomeTheMonarch`,
`PlayerAction::TheRingTemptsYou` -- so the lexer knew them all along and the grammar had never
heard of either (`grep -rn YouBecomeTheMonarch boseiju_parser/` returned nothing).

- **The subject is part of the wording, so the node has no children.** D-183's
  `StandaloneKeywordAction` takes a `PlayerReference` because "proliferate" and "manifest dread" are
  written with whatever subject the sentence gives them ("its controller manifests dread."). No card
  writes "target opponent becomes the monarch" or "the Ring tempts them": CR 720.2 and CR 701.52
  spell both procedures out with the resolving player baked in, which is exactly why the lexer
  matches each as one token. `deed::fixed_player_action::FixedPlayerAction` therefore carries only
  `action: FixedPlayerActionKind { BecomeTheMonarch, TheRingTemptsYou }` and a span -- a childless
  node, in the way `player::You` is one. Giving it a `player: PlayerReference` child that could only
  ever hold `You` would have added a slot with zero information and a span copied from the token.
- **One node for both sentences, and one `ParserNode` variant for both deed forms.** Both are a bare
  designation of a fixed procedure and nothing in the tree tells them apart, the same argument
  D-183 made for its thirteen keywords. And because the node is not parameterised by the deed form
  -- there is no subject to quantify -- there is no `*Active`/`*Passive` pair:
  `ParserNode::DeedFixedPlayerAction` feeds all three lifts, as
  `deed::pay_mana::PayMana` already does. New `DeedNodeKind::FixedPlayerAction`,
  `Deed::FixedPlayerAction` and `PlayerAction::FixedPlayerAction`, all appended last.
- **Three lift rules, per D-183's hard-won note, and the passive one pays for itself.**
  `active_deeds.rs` + `passive_deeds.rs` + `player_action.rs`. The passive lift reaches `Event`
  through `rules/event.rs`, which is what makes the *trigger* reading work --
  "whenever the ring tempts you, draw a card." parses now too, and that wording was never counted
  in the 39 because those cards fail on their own line.
- **Rules are generated per (sentence, tense) pair**, because `Tensed`'s `Idris::id` mixes the
  variant and the tense: "the ring has tempted you" is `SimplePast` of the same token and wants its
  own rule id, with the same reduction. Three rules in all. The reduction is a `fn` pointer and
  cannot capture, so which sentence it builds is read back out of the matched token's pattern, not
  closed over -- `rules/deed/standalone_keyword_action.rs` does the same.
- Not covered: "as long as you're the monarch, …" (`Be` group) and "~ is your ring-bearer"
  (`Your`), which are states rather than deeds and are what the remaining monarch/Ring cards fail
  on next.

## D-185 · "this ability triggers only once each turn." is the `TriggerFrequency` it already has

148 printings write the limit as a sentence of its own after the ability it qualifies -- "whenever
another dwarf or equipment you control enters, draw a card. **this ability triggers only once each
turn.**" -- and 7 more write it without a window, "this ability triggers only once."

- **No new node.** It says exactly what D-178's
  `ability::triggered::TriggerFrequency` already means: the ability answers the first occurrence of
  its own event inside a repeating window, which is how "whenever you gain life for the first time
  each turn" is already read. So `occurrence: 1`, `window: EachTurn`, and
  `TriggerCondition::frequency` is the field it lands in. The only tree change is one appended
  `OccurrenceWindow::EachGame` variant for the windowless spelling, where the window is the whole
  game and never starts over.
- **A `ParserNode::TriggerFrequency` of its own, so the ability rule takes one element.** The
  sentence is seven tokens with the window and five without, and folding it into the ability rule
  would have meant two near-identical eleven-token rules. `rules/triggered_condition.rs` builds
  the node (it is where every other frequency is built) and `rules/triggered_ability.rs` hangs it
  on the ability.
- **Written over `<trigger condition>, <spell ability>. <frequency>`, not over a finished
  `WrittenAbility`.** The postfix reading is the tempting one -- one rule, every opener for free --
  but a `WrittenAbility` can be static or activated, and a reduction with no triggered ability to
  put the frequency on would have to return `Err`, which fails the whole card rather than just that
  derivation. Taking the trigger condition itself leaves nothing to reject. The cost is that an
  ability reaching `WrittenAbility` by some other route does not get the clause; the corpus check
  says the main route covers the group.

## D-186 · "spend this mana only to cast a creature spell." is a statement that restricts

192 printings write a restriction on the mana the sentence before them added, and 95 of those
spell the purpose as a casting: "{T}: Add {G}. **Spend this mana only to cast a creature spell.**",
"Add {R}{R}{R}{R}{R}{R}{R}. **Spend this mana only to cast artifact or creature spells.**" Nothing
in the tree could carry it, so this is a new node
(`ability_tree::mana_restriction::ManaSpendRestriction`) and a fifth
`Statement::ManaRestriction` variant, both appended last.

- **A statement, not a child of the add-mana deed.** The corpus always writes it as a whole
  sentence after a sentence boundary, and the two sentences are not always adjacent -- other
  statements sit between them on the same card. Hanging it on `deed::add_mana::AddMana` would have
  meant a rule that reaches across the dot to find the deed it modifies, and a node that cannot
  represent the sentence when it does not find one. As a statement it chains through
  `spell_ability.rs`'s existing sentence joining for free, in an activated ability ("{T}: add {G}.
  …") and in a bare spell ability ("add {R}{R}{R}{R}{R}{R}{R}. …") alike. What "this mana" refers
  to is positional in the text and stays positional in the tree; the node does not claim a link it
  cannot see.
- **The purpose is its own enum.** Two variants today -- `CastSpell` and `ActivateAbility`, the two
  verbs the corpus spells out. `ActivateAbility` holds the same `SpellPassive` the casting one
  does, because that is where an ability on the stack already lives: `StackAbilityKind` is a
  variant of `SpellKind`, which is what lets "counter target spell or ability" coordinate the two
  in one noun phrase, so only the verb tells the purposes apart. The purposes left over -- "only
  on costs that contain {X}" (4 printings) and "only to pay cumulative upkeep costs" (2) -- want a
  cost reference the tree does not have, and arrive as further variants rather than as a change to
  the struct's child.
- **The restricted spell is a whole `SpellPassive`.** That is what makes one rule reach every
  wording at once: the singular "a creature spell", the article-less plural "creature spells"
  (which `rules/object/spell.rs` already reads as a passive spell with an implicit "any"), and
  every specifier above it -- "kicked spells", "an Elf creature spell", "legendary spells". The
  wordings still failing after this fail inside the spell, not on the restriction: "a multicolored
  spell" has no `Multicolored` spell specifier, "an instant or sorcery spell or a kicked spell" is
  an "or" between two whole spells, and "abilities of creatures" has no "of &lt;kind&gt;" specifier
  on a stack ability.
- **Only the base-form, "to"-infinitive spelling.** "spend only black mana on x." (Consume Spirit)
  and "you may spend white mana as though it were red mana." (Sunglasses of Urza) are in the same
  error group and are *not* this node: the first restricts a cost rather than mana already added,
  and the second is a permission in the opposite direction. Both want their own nodes.
- **Re-implemented in iteration 139.** The iteration that first wrote this was rejected for an
  unrelated commit in the same session and the whole diff was reverted, leaving this entry without
  its code. The rule is `rules/statement/mana_restriction.rs`, two rules over the two verbs.

## D-187 · a keyword action whose subject is a creature is a deed with a creature child

`explore` (42 failing abilities) and `connive` (43) are one family and are *not*
[D-183](#d-183--one-deed-node-for-every-keyword-action-that-takes-no-argument)'s: CR 701.40 and
CR 701.47 both define their procedure on a *permanent*, so the sentence's subject is the creature
and the controller is only reached through it. "whenever a creature you control explores, put a
+1/+1 counter on **that creature**" reads the creature back, so writing the controller as the
deed's participant would lose the only thing the sentence says.

- **A new node, `deed::creature_keyword_action::CreatureKeywordAction<Q>`**, which is
  `StandaloneKeywordAction`'s shape with an `object::Creature<Q>` where that one has a
  `PlayerReference<Q>`, plus the keyword as data. New `DeedNodeKind::CreatureKeywordAction`, new
  `Deed::CreatureKeywordAction` and new `PlayerAction::CreatureKeywordAction`, all appended last so
  that no already-exported id moves. Hand-written `Node` impl, like every other deed node and for
  the same reason: a deed's `node_id` is `NodeKind::DeedKind(DeedNodeKind::…)` and
  `#[derive(Node)]` can only build a bare `NodeKind` variant.
- **One node for both keywords, and the keyword list lives in the rules module.** There is nothing
  in the tree that tells "explores" from "connives" -- both are "`<creature>` does `<keyword>`" --
  so a node per keyword would be two copies of one struct. The two-element list is grammar rather
  than vocabulary (both words already lex as ordinary `intermediate::KeywordAction`s; what singles
  them out is only which grammatical slot their subject fills), so it is a `const` in
  `rules/deed/creature_keyword_action.rs` and not a new lexer table. As in D-183 the rules are
  generated once per keyword, because `intermediate::KeywordAction`'s `Idris::id` is its
  `mtg_data::KeywordAction`'s.
- **Four rules: active and passive, third-person and bare infinitive.** The active third-person
  form is the imperative sentence ("it explores.", "target creature you control connives."); the
  passive one is the trigger condition ("whenever a creature you control explores, …"); the bare
  infinitive is the inner clause of the causative ("you may have it connive"). All four take a
  whole `CreatureActive`/`CreaturePassive`, which is what makes one rule reach "it", "this
  creature", "~", "he", "she", "that creature", "target creature you control", "target attacking
  creature" and "each merfolk creature you control" at once.
- **Three lift rules, exactly as D-183 warned.** `active_deeds.rs`, `passive_deeds.rs` *and*
  `player_action.rs`. Iteration 138 wired only the first two and reported that the active rule was
  "not predicted"; it was generated and registered, but with no `PlayerAction` lift nothing could
  ever consume it -- `ParserNode::DeedActiveForm` has no consumer in the whole rules tree. The
  sentence-level subject being an object rather than the player is no obstacle to the
  `PlayerAction` lift: `PlayerAction::DealDamages` already sits there with "~ deals 2 damage to
  any target."
- Not covered: "it explores, then it explores again" and "it explores x times" (a repetition of the
  whole deed, D-183's open gap); "connives x, where x is the number of attacking creatures" (the
  `Where` group, P-006); "each creature that convoked this spell connives" (a `Convoked` specifier
  gap); and "target hero you control connives." (Valentina Allegra de Fontaine), where "hero" lexes
  as the ability word of "equip hero {3}" rather than as a creature subtype -- a lexer ambiguity,
  not this rule's.

## D-188 · two coordinated damage amounts are an append to the list `DealDamages` already carries

"~ deals 4 damage to any target **and** 2 damage to you." (Char, Psionic Blast), "~ deals 1 damage
to target creature **and** 1 damage to that creature's controller." (First Volley, Shower of
Sparks) — roughly 60 printings of the `Damage` group, and the largest single family in it. The
construction needs **no new node and no change to an existing one**: `DealDamages<Q>` has held
`damages: HeapArrayVec<DamagesDealt, 11>` since it was written, and every rule above it happens to
build a one element list only because none of them reads a coordination. The fix is the append the
list was shaped for, in `rules/deed/deal_damages.rs::coordinated_damages_rules`.

- **Left recursive over the whole deed**, not over a pair of damage instances. That is what reaches
  a third and a fourth coordinand for free, and it is also why the source needs no agreement: the
  second clause never repeats it ("and 2 damage to you", never "and ~ deals 2 damage to you"), so
  the deed on the left already holds the only source there is.
- **One event or several is not the wording's business.** CR 119.3 settles that from the numbers and
  the simultaneity, not from the sentence, so the tree is right to record "this source dealt these
  amounts to these receivers" and leave it there. That is the reading the list encodes.
- **Active voice only.** A passive source coordinating two amounts ("whenever a creature deals 2
  damage to you and 1 damage to …") is a wording the corpus does not write — a trigger names one
  damage instance — so `DeedDealDamagesPassive` gets no rule until a card asks for it.
- What is still failing in the family after this fails *inside the receiver*, not on the
  coordination: "another any target" (Arc Trail) has no reading, and "each of two targets" is the
  `NumberLiteral` group's distributive receiver. Neither is this rule's.

## D-189 · "can block only X" is a third sibling of `CreatureCantDoAction`, not a prohibition

"This creature can block only creatures with flying." is the single most repeated wording left in
the `Can` group — 26 of the 90 abilities sampled, counting the "enchanted creature", "this token"
and "creatures with flying" subjects. It is **neither** of the two modalities the tree already has:

- `CreatureCantDoAction` forbids the action. "Can block only X" permits it.
- `CreatureMustDoAction` requires the action. "Can block only X" obliges nothing.

What it does is narrow the *participant* (CR 509.1b): the creature may block, and the set of
creatures it is allowed to block is the one the clause names. Expressing that as a prohibition would
mean inventing the complement of the named set — "can't block creatures without flying" — which the
text never says and which is not expressible at all for a participant with no stated negation. So
the restriction gets its own node, `continuous_effect::modify_rules::CreatureCanOnlyDoAction`,
appended last to `ModifyRuleEffect` so no existing variant id moves, with a `NodeKind` variant of
the same name appended last to `NodeKind`.

It holds the same child both its siblings hold, a
`CreatureAction`. That is the whole reason no other node was needed: `CreatureBlocksAction` already
carries `blocked_creature: Option<PassiveCreature>` and `CreatureAttacksAction` already carries
`attacked_player`, because the prohibition needed those slots for "can't block creatures with
flying". The restriction reuses them, so the three modalities differ only in the wrapper — which is
exactly the relationship the text has.

- The participant is always `Some` here. A restriction with nothing to restrict to would *be* a
  prohibition, so the rules never build one with `None`.
- **"Can be blocked only by X" is NOT this node, and the rule that made it one was rejected.**
  Iteration 140 filled the two slots crosswise for that wording, by analogy to how
  `creature_cant_do_action.rs` handles "<creature> can't be blocked". The analogy does not hold and
  the whole iteration was reverted for it: **negation is symmetric under the slot swap and `only` is
  not**. "No creature can block X" really is "X can't be blocked", but "X can be blocked only by
  Walls" restricts who may block X and says nothing about what a Wall may block — filled crosswise
  it reads "Walls can block only X", which forbids a Wall from blocking anything else. Worse, the
  result is byte-identical to what the "<blockers> can block only X" rule builds, so one node would
  stand for two different restrictions with nothing to tell them apart: the node has one child and
  no marker for which slot `only` scopes over.
  Iteration 141 reimplemented this decision **without that rule**. "Can be blocked only by" stays
  unparsed, in the `Can` group, until the node can say which slot the restriction scopes over —
  which is a second child or a marker, and so a design question, not a rule.
- **"Can attack only <player>" was implemented in iteration 140 and is not reimplemented**: the
  string "can attack only" occurs **zero** times in the corpus, so the rule reached nothing. Checked
  with `grep -c "can attack only" mtg_cardbase/data/cards.jsonl`.
- **Not in scope, and not this node's:** "can block any number of creatures", "can block an
  additional creature each combat" (~28 abilities between them) modify *how many* creatures may be
  blocked, not which — that is a count, and it wants a node of its own holding a number and a
  duration. "Can attack as though it didn't have defender" (~12) is a third thing again, an
  as-though clause. Both stay in the `Can` group.

## D-190 · "can block any number of creatures" is a *permission*, and the raised limit is the participant

The second family of the `Can` group, ~28 of the 90 abilities sampled: "this creature can block any
number of creatures." (Avatar of Hope, Wall of Glare, Entangler, Ironfist Crusher) and "this creature
can block an additional creature each combat." (Foriysian Brigade, Selesnya Sagittars, Night Market
Guard, and the equipment and aura wordings that coordinate it with a stat change). Both say the
subject may block *more* creatures than the one CR 509.1b lets it block. That is a fourth modality:
it forbids nothing (`CreatureCantDoAction`), requires nothing (`CreatureMustDoAction`) and narrows
nothing (`CreatureCanOnlyDoAction`, D-189). So
`continuous_effect::modify_rules::CreatureCanDoAction`, appended last to `ModifyRuleEffect` and to
`NodeKind` after D-189's variant.

**It needs no number child, and that is the whole point.** The participant slot of a
`CreatureAction` is a `PassiveCreature`, and a passive creature carries its own quantifier, so "any
number of creatures" and "an additional creature" arrive already counted — `Number::AnyNumber` and
`Number::Additional`, the same nodes that count the objects of every other clause. Both already
parsed as `CreaturePassive` before this change, which "this creature can't block an additional
creature." demonstrates at HEAD. The new node is therefore the same one-child modality wrapper its
three siblings are, and the two rules are ten lines each.

- **"Each combat" is read and not recorded**, for the reason `CreatureMustDoAction` does not record
  "if able": a block limit applies per combat by definition, so the tail restates the rules rather
  than restricting the effect. When the sentence bounds the permission in time it writes "this turn"
  *after the whole clause* and that duration is read outside, by `generate_continuous_effect` — which
  is why this node, unlike `CreatureMustDoAction`, wants no `duration` child: it would be `Forever`
  on every single instance.
- **Passive subjects only.** "Target creature can block any number of creatures this turn." (Valor
  Made Real, and two wordings that coordinate it with a stat change) has an *active* subject, which
  `CreatureAction` cannot hold — the same split `DeedCantHappenEffect` fills on the prohibition side.
  Its permission twin `DeedMayHappenEffect` already exists, so the fix is a rule over a blocks deed
  rather than a node; three abilities, left for whoever takes that file.
- **Still open in the group after D-189 and this:** "can attack as though it didn't have defender"
  and "can be blocked as though they didn't have islandwalk" (~20 between them) are as-though
  clauses, a construction with no node at all, and "players can cast spells only during their own
  turns." is a time restriction on a *player* action, not a creature one.

## D-191 · `PutCounters` gains a `player` child, because the trigger condition names who puts them

"Whenever you put one or more +1/+1 counters on a creature, draw a card." and "whenever an opponent
puts one or more counters on a creature they control, they put the same number and kind of counters
on this creature." are the largest family of the `Put` group — around 35 of the 140 abilities
sampled, counting every counter kind the wording takes. Both failed on the verb, because
`deed::put_counters::PutCounters<Q>` recorded only the object and the counters: the two rules that
built it were "put <number> <counter> on <permanent>" with the subject left implicit, which is what
the *imperative* says and not what the trigger says.

Leaving the subject out would make those two conditions the **same node** while they watch for
opposite events, so `player: PlayerReference<Q>` is a new child — an additive change, appended after
`counters` and pushed last in `children()` so no existing child index moves. The two existing rules
write an implicit `You` at the empty span before the verb, exactly as `rules/deed/sacrifice.rs`
does, and a third rule (per counter kind, per tense) reads the subject the text names.

- **`MAX_COUNTER_AMOUNT` goes from `MAX_CHILDREN_PER_NODE - 1` to `- 2`**, since the player now
  takes a child slot. That is a capacity, not a shape: the widest printing names two counter kinds
  in one deed and the array still holds ten.
- `PlayerReference<Q>` ties the subject's voice to the object's, which is the one thing this does
  not model: "target opponent puts a deathtouch counter on a creature they control." has an *active*
  subject over a passive object. Four printings, and giving the field its own quantifier would be a
  second type parameter on the deed — left alone, so those stay in the group.
- **Still failing in the family, and the obvious next step:** the *kindless* counter. "Whenever you
  put a counter on a creature you control, draw a card." and "whenever you put one or more counters
  on a creature they control" say "counter" with no kind, which is not a `Token::Counter` at all —
  every rule in `rules/deed/put_counters.rs` is generated per counter kind, so there is nothing for
  the bare word to match. That is a `CounterKind` question, not a rule-shape one.

## D-192 · An animation names a whole type line, so `ObjectMod` gains `SetTypeLine`

"{g}, {t}: target land becomes a 2/2 green creature." (Quirion Druid), "{2}: this artifact becomes
a 4/4 green Bear artifact creature until end of turn." (Chimeric Staff), "enchanted land is a 5/6
green Treefolk creature." (Living Terrain), "all lands become 2/2 creatures until end of turn."
(Natural Affinity). **157 of the `NumberLiteral` group's abilities are this one wording**, which
makes it the largest single family measured in the run so far, and every one of them gave up on the
power: a characteristic-setting verb's only complements were a single colour, a single type, or the
characteristic an earlier ability chose.

What the phrase denotes is two or three continuous effects over the object at once [CR 613] -- a set
power and toughness in layer 7b, the type line in layer 4, the colours in layer 5 when it names any
-- and `ObjectModsEffect::modifications` is already a list, so one animation is one effect with
several modifications. Two of the three already existed (`CreaturePowerToughness` over a
`PowerToughnessModifiers::Set`, and `ObjectSetColors`). The type line did not.

- **`ObjectMod::SetTypeLine(ObjectSetTypeLine)`**, appended last, carrying a whole
  `type_line::TypeLine`. None of `SetCardType` / `SetCreatureType` / `SetLandType` can hold the
  phrase: each holds *one* type, so "artifact creature" has nowhere to go, and splitting the line
  into one `Replacing` modification per type named would say the object's types are replaced once
  per type where the sentence says the object's types *are* this line. A `TypeLine` is both what
  the phrase denotes and what the card's own type line is already recorded as.
- **`NodeKind::ObjectSetTypeLine`**, appended last so no exported id moves.
- **No colours field on the node.** "becomes a 3/3 creature" names no colour and leaves the
  object's colours alone, where an empty `Colors` means *colourless* -- so the colours are a
  separate `ObjectSetColors` modification, contributed only when the phrase names one. Same for
  the "with flying" tail, which is a layer-6 `GainAbility` and already had its node.
- **Two new `ParserNode` variants**, both parser-internal: `AnimatedTypeLine` (the "Golem artifact
  creature" phrase, the sibling of `CreatureTokenTypeLine` without the word "token") and
  `ObjectAnimation` (the whole complement, carrying the finished modification list).
  `ObjectAnimation` is *not* an `ObjectModClauses`, because that node reaches the subject rule
  with no verb in between and "target land a 3/3 creature" is not a sentence; the three rules that
  read "<verb> a <animation>" produce an `ObjectModClauses`, which gets `object_mod_clauses.rs`'s
  subject rule and its "and" joiners for free.
- The type line is written **right-recursively** -- "creature" is the anchor, and a card type or a
  creature subtype in front of a line is a line -- so "Human Soldier creature", "Golem artifact
  creature" and "robot villain artifact creature" cost two rules between them instead of one per
  shape. Excluding Creature from the card-type prefix is what keeps "creature" from having two
  derivations.

**"that's still a land", shipped in the same session as a second commit.** 48 of the 117 animations
still failing after the first commit gave up on `Still` and 13 more on `That`. The clause says the
new type line is *added* to the object's types rather than replacing them, which is exactly the
distinction `ObjectSetCardType` and its siblings draw, so **`ObjectSetTypeLine` is an enum of
`Replacing` and `InAdditionToOtherTypes`** with the same `in_addition_to_other_types()` the
siblings have, and three clause rules over `ObjectAnimation` reduce to the second: the singular
relative clause ("that's still a land"), the plural one ("that are still lands") and the explicit
"in addition to its/their other types". The type the clause names is deliberately not recorded --
it is the type the subject of the sentence already has.

**Still failing in the family, and the obvious next step: "it's still a land." as its own
sentence.** "target land becomes a 3/3 creature until end of turn. it's still a land." (Vivify) and
"{3}{r}: until end of turn, this land becomes a 3/2 red Goblin creature with ... it's still a
land." write the clause as a second sentence after the period rather than as a relative clause, so
there is no `ObjectAnimation` left on the stack to qualify. It is an anaphoric statement about the
object the sentence before animated, and it needs a statement node rather than a rule in this file.

## D-193 · "play with <object> revealed" is a rule modification, so `ModifyRuleEffect` gains `PlayWithRevealed`

"play with the top card of your library revealed." (11 printings), "players play with the top card
of their libraries revealed.", "players play with their hands revealed.", "your opponents play with
their hands revealed." and "play with your hand revealed." are the head of the `Play` error group:
~17 abilities, every one lexing cleanly and giving up on the verb itself, because a keyword action
"play" had no rule taking a `with` complement at all.

What the sentence denotes is not a deed. Nobody plays anything at the moment it resolves; what
changes is which objects every player may see for as long as the ability applies, and visibility is
a rule rather than a characteristic of the permanent printing it (CR 400.2, 701.17) -- nothing about
the enchantment or the creature saying so is different. So it belongs with
`MaximumHandSizeEffect` and `AdditionalLandPlaysEffect` under `ModifyRuleEffect`, not with the
object modifications and not with `deed::play::Play`.

- **`ModifyRuleEffect::PlayWithRevealed(PlayWithRevealedEffect)`**, appended last so no existing
  variant id moves, and **`NodeKind::PlayWithRevealedEffect`**, likewise appended last.
- **What stays revealed is a `deed::reveal::RevealedObject`**, reused unchanged. Its three shapes
  are exactly the ones this wording names -- a definite card ("the top card of your library", "the
  top card of their libraries"), the indefinite card family, and a whole zone ("their hands", "your
  hand") -- and `deed/reveal.rs` already reduces all three, so the complement cost no rule here. A
  node of its own would have been the same enum under a second name.
- **No duration or zone-of-application field.** "for as long as ..." and "during your turn, ..." are
  read by `continuous_effect.rs` into the wrapping effect's condition, the way
  `AdditionalLandPlaysEffect` leaves "on each of your turns" to it.
- **Three rules, no new `ParserNode`**: the module reduces straight to a `ContinuousEffectKind`, the
  way `maximum_hand_size.rs` next door does, since a rule modification is already what that node
  expects. The explicit-subject rule is generated over both agreements of "play" ("players play",
  "each player plays") and the third rule is the elided-"you" form, which is the
  implicit-you/explicit-player pair `deed/draw.rs` models.

## D-194 · "cast this spell only ..." is a statement, and the window it names is a `StepOrPhase`

"cast this spell only during combat.", "cast this spell only during the declare blockers step.",
"cast this spell only if you control two or more vampires.", "cast this spell only after combat."
and the rest are **53 abilities**, the head of the `Cast` error group, and every one gave up on the
first word: no rule read "cast" followed by the demonstrative at all.

The sentence is the spell sibling of the "activate only ..." instruction `ActivationRestriction`
already carries (CR 113.3b, 601.3e) -- it names no effect, it restricts when the spell printing it
may be cast.

- **It is a `Statement`, not a field of `SpellAbility`.** The restriction is a whole sentence the
  corpus writes after the effect sentences ("destroy target creature. cast this spell only during
  combat.") and sometimes alone on its own line, which is exactly the shape D-186 gave the mana
  restriction: as a `Statement::CastRestriction` it chains through `rules/spell_ability.rs`'s
  existing sentence joining in both positions, where a field would have needed a rule per position
  and a thirteenth child on a node whose `children()` is already an `ArrayVec` of 12 effects.
- **`ability_tree::cast_restriction::CastRestriction`** is an enum, because the two complements the
  corpus writes are independent: a `Conditional` ("only if you control a snow land.", "only during
  your turn.", reusing `Condition` and `ConditionThisIsYourTurn` unchanged) and a window in the turn
  (`CastDuringStepOrPhase`, `CastAfterStepOrPhase`).
- **The window is a whole `time::StepOrPhase`**, the node `rules/time/step_or_phase.rs` already
  builds from every step and every phase the lexer knows, so two rules read "during combat",
  "during the declare blockers step" and "during the declare attackers step" alike. `rules/instant.rs`
  reads the same node as an *instant* ("at the beginning of the declare attackers step"); a window
  you are inside is a different thing from a moment, which is why this is not that node's business.
- **"during" and "after" are separate variants rather than one node with a relation field**, the way
  `IncomingInstant` splits its two readings: a variant with named fields is a struct node wearing an
  enum's clothes, and the derive rejects it.
- **No "before" sibling.** Every "before" wording in the corpus names something that is not a step
  or a phase -- "before blockers are declared", "before attackers are declared", and "before the
  combat damage step", whose words lex as a `DamageKind` plus the game term "step" rather than as a
  `Step` -- so there is nothing to build one from yet. Appending it later moves no id.
- **NodeKinds `CastRestriction`, `CastDuringStepOrPhase` and `CastAfterStepOrPhase`** are appended
  last, as is the `Statement::CastRestriction` variant.

**What this leaves in the group, measured after the fix:** 18 of the 54 abilities now parse and 35
still fail, every one of them on a *compound* complement -- "… and only if you've been attacked this
step." (10), "… during combat after blockers are declared." (4), "… during combat on an opponent's
turn." (5 between its wordings), "… during your declare attackers step." and "… during an opponent's
upkeep." (a possessive-owned step, which `IncomingNextStepOrPhase` models with an `owner` child) --
or on a condition the parser cannot build yet ("if you've cast another spell this turn", "if no
permanents named ~ are on the battlefield").

## D-195 · "copy <spell>" is a deed of its own, the stack sibling of `Counter`

"copy target instant or sorcery spell.", "when you cast this spell, copy it.", "whenever you copy a
spell, put a +1/+1 counter on ~." -- the head of the `Copy` error group, and every one of them gave
up on the verb, because no rule read `PlayerAction::Copy` at all. There was no `deed/copy.rs` in
either crate.

- **It is a deed, and it is `Counter`'s shape exactly.** A player copies a spell on the stack; the
  player is the implicit "you" of the imperative and an explicit reference in the trigger condition,
  and what is copied is a spell reference whose quantifier family does not follow from who copies.
  So `deed::copy::Copy<Q>` has `Counter<Q>`'s two children and `CopiedSpell` mirrors
  `CounteredSpell`'s two variants (`ActiveSpell` | `PassiveSpell`). Writing it any other way would
  have meant a second spelling of a node that already exists.
- **Nothing had to be built for the complement.** "target instant or sorcery spell", "it", "that
  spell", "target artifact spell you control" and the bare "a spell" of the trigger already reduce
  to `SpellActive`/`SpellPassive` -- `counter` proves it, since all five parse there. The whole deed
  is therefore five rules over nodes that existed.
- **"copy" is tensed where "counter" is not.** `AmbiguousToken::Counter` covers both "counter" and
  "counters", but "copy" is a `PlayerAction` carrying a `Tense`, so the three wordings are told
  apart by the tense as well as by the shape: the imperative writes no subject, "a player copies"
  writes one and agrees with it, and "you copy" writes one and does not. That is the one extra rule
  this module has over `deed/counter.rs`.
- **An active deed needs *two* bridges, not one.** `DeedActiveForm` alone does not make a deed a
  sentence: `player_action.rs` is the barrier its own doc comment calls "a sublist of the deeds in
  the active form, acting as a barrier to prevent any deed from being a player action", and without
  an arm there the imperative never forms. With only the `DeedActiveForm` arm, "whenever you copy a
  spell" parsed and "copy target instant or sorcery spell." still failed at character 0 with no
  mention of the new node anywhere in the expectation list. Worth knowing before adding the next
  deed: `grep` the node's sibling across all of `rules/`, not just `deed/`.
- **`NodeKind::DeedKind(Copy)`, `NodeKind::CopiedSpell`, `Deed::Copy` and `PlayerAction::Copy`** are
  all appended last, so no exported id moves. The struct is `copy::Copy`, named after its module the
  way `counter::Counter` is; it shadows nothing, since no derive in that file names the `Copy`
  trait.
- **Not included: "you may choose new targets for the copy."** It follows the deed on most of these
  cards and is a statement of its own, not a part of this node. It is the next thing this family
  needs, and three printings of "copy target instant or sorcery spell. you may choose new targets
  for the copy." are still blocked on it alone.

## D-196 · "choose new targets for `<x>`" is a deed, not a statement, and what it retargets is its own node

"you may choose new targets for the copy." is the sentence that follows a `Copy` effect on almost
every card that copies a spell: the corpus writes it 176 times in the singular and 65 times in the
plural, and `--group New` showed about thirty failing abilities whose whole text parsed up to the
"new". Iteration 145's handover proposed it as a `Statement`, the way D-194 took the cast
restriction. **It is a deed instead**, and the reason is that the sentence has a subject and an
object where the cast restriction has neither:

- "you may `<imperative list>`" is already read by `MayAbility`, so a deed reaches the whole
  wording for free -- `ParserNode::DeedChooseNewTargetsActive` needs only the two bridges every
  active deed needs (`deed/active_deeds.rs` and `player_action.rs`, see D-195) and nothing in
  `rules/statement/`. A `Statement` would have had to spell the "you may" out itself and would then
  have been the only statement in the tree that duplicates `MayAbility`.
- the corpus also writes it bare, as a mode: "• you may choose new targets for target spell." and
  "• counter target spell." sit in the same `choose one —` list, so whatever reads the second has
  to read the first. As a deed it does.
- the verb genuinely is a deed's verb. `deed/choose.rs` reads the same `PlayerAction::Choose`
  token; the two differ only in what follows it -- a characteristic there ("choose a creature
  type"), an object on the stack here -- which is the ordinary way two deeds share a verb.

**`RetargetedObject` is a node of its own**, for `CopiedSpell`'s reason: the complement has two
unrelated readings and the deed does not care which it got.
- `Spell(ActiveSpell)` -- "target spell", "target spell or ability", "that spell". The same
  reference `deed/counter.rs` and `deed/copy.rs` already take, so this variant cost one rule.
- `Copies(CreatedCopies)` -- "the copy", "the copies", "that copy", "those copies". This one could
  not reuse anything: the copies do not exist until the sentence before it resolves, so there is no
  object reference to build. `CreatedCopies` therefore has **no children** and carries data only,
  the way `FixedPlayerAction` does.

**The only data it carries is how many copies the wording names** (`CreatedCopiesCount::One` /
`Several`). It is the one thing the four wordings say that the tree could record, and the lexer
hands it over for free: "copy" and "copies" are the same `PlayerAction::Copy` token in two tenses,
so the plural is read off the tense. The determiner itself ("the" vs "that") is *not* recorded --
it distinguishes a copy this sentence made from one an earlier sentence made, which is a fact about
the sentence before it rather than about this node.

**Not included, four wordings and nine printings between them**: "for their copies" / "for their
copy" (a possessive, 6), "for the copy they control" / "for the copies you control" (a control
specifier on a phrase that has no object reference to hang it on, 3), "for the additional copy"
(1), and "for any number of other spells and/or abilities" (1). "for it" (5) lexes fine and still
fails: the pronoun does not reduce to a spell reference in this position.

**`NodeKind::RetargetedObject`, `NodeKind::CreatedCopies`, `DeedNodeKind::ChooseNewTargets`,
`Deed::ChooseNewTargets` and `PlayerAction::ChooseNewTargets`** are all appended last, so no
exported id moves. Only the active form is built: no trigger condition in the corpus reads
"whenever a player chooses new targets".

**Addendum: the singular wording, "choose *a new target* for the copy" (33 printings).** It is the
same deed and the same node: "a new target" against "new targets" is agreement with how many
targets the retargeted spell has, which is a fact about that spell and not a choice this card
makes, so the two rules build the same tree. That is the opposite call from `CreatedCopiesCount`
above, and deliberately: "the copy" against "the copies" says how many copies the *previous*
sentence made, which nothing else in this node records.

## D-197 · "has base power and toughness `<p>`/`<t>`" needs no new `ObjectMod`: it is `PowerToughnessModifiers::Set`

`BasePowerAndToughness` was 130 failing abilities and the sixth-largest error group left. The
phrase lexes to one `CardProperty::BasePowerAndToughness` token and the parse gave up on it: there
was no rule, in `object_mods/` or anywhere else.

**It gets no modification of its own.** The temptation is a `SetBasePowerToughness` variant next to
`SetTypeLine` and the three type changes, on the grounds that "base" must distinguish the phrase
from something. It does not. An effect that sets a creature's power and toughness to a pair of
values *is* an effect in layer 7b [CR 613.4b], and the word "base" only says what the layer
already says -- that a later "+1/+1" from a counter or a pump spell applies over the top of it
rather than being replaced by it. `power_toughness::PowerToughnessModifiers::Set` is exactly that
modifier, and two other families in the tree already build it: the "3/3" of an animation in
`object_set_type_line.rs` (D-192) and a characteristic-defining ability's "~'s power and toughness
are each equal to ..." in `characteristic_defining.rs`. A fourth node for the same layer-7b effect
would have made "becomes a 1/1 creature" and "has base power and toughness 1/1" read as two
different things, which is not what the rules say they are.

So this iteration is **rules only, no tree change at all**: a new
`object_mods/creature_has_base_p_t.rs` for the whole sentence and one clause rule in
`object_mod_clauses.rs` for the conjunct, both reading the same two helpers.

**The subject is `PermanentActive`**, for the reason `creature_has_ab.rs` gives in its own header:
the sentence is the same whatever the subject is a permanent of, `rules/object/permanent.rs` lifts
a `CreatureActive` to a `PermanentActive`, and a permanent with no power and toughness to set is a
fact about the game rather than about the grammar.

**The verb is "has"/"have" and nothing else.** The corpus writes "gains base power and toughness"
zero times -- a creature gains an ability, it does not gain a base power and toughness -- and the
"is/are/becomes/become" forms of the phrase are a *different* construction, covered below.

**The 108 printings of "with base power and toughness `<p>`/`<t>`" are a different construction**,
and are handled in `object_set_type_line.rs` rather than here. That is the animation of D-192 with
its power and toughness written *after* the type line instead of in front of it -- "target creature
becomes an artifact creature with base power and toughness 4/5.", "enchanted artifact is a creature
with base power and toughness 4/4 in addition to its other types." It is a tail on
`ParserNode::ObjectAnimation`, not a clause of this family: two rules there, one colourless and one
coloured, build their modifications with the same `animation` helper the prefixed form uses, so the
modification list reads the same whichever way round the sentence writes the pair. The order of
that list is the order the layers apply in, not the order of the words, and nothing downstream has
to know which wording it came from. Everything that already hangs off an `ObjectAnimation` --
"in addition to its other types", the "still a land" clauses, and the clause joiners that read
"and gains flying" -- then comes free.

**What is still deliberately out is the subtype-only animated type line.** Roughly half of those
108 printings name no card type at all: "becomes a blue Serpent with base power and toughness 5/5.",
"enchanted creature is a Turtle with base power and toughness 0/1.", "becomes a blue Dragon Illusion
with base power and toughness 4/4." `ParserNode::AnimatedTypeLine` anchors on the word "creature",
so none of those reach the two rules above. Letting a bare subtype stand for a whole animated type
line is a judgement about what the line *replaces* -- the object in those sentences is already a
creature, so the phrase replaces its subtypes and leaves its card types alone, which is not what
`ObjectSetTypeLine::Replacing` over a card-type-less `TypeLine` plainly says -- and it opens a
recursion over every creature subtype in the corpus whose cost to the Earley table has not been
measured. Both deserve their own entry.

## D-198 · `ObjectSetTypeLine::Replacing` replaces the *rows the line names*, so a subtype-only line is legal

D-197 shipped the two "with base power and toughness `<p>`/`<t>`" tails on `ParserNode::
ObjectAnimation` and deliberately stopped short of about half the printings, because
`ParserNode::AnimatedTypeLine` anchors on the literal word "creature" and those printings name no
card type at all: "{1}{w/b}: this creature becomes a human warrior with base power and toughness
3/3." (Warden of the First Tree), "enchanted creature is a Turtle with base power and toughness
0/1." (Retro-Mutation), "{s}{s}: this creature becomes a spirit warrior with base power and
toughness 2/3." (Ascendant Spirit and the whole Kamigawa flip cycle), "it becomes a kithkin spirit
warrior avatar with base power and toughness 8/8." The subject of every one of them is already a
creature, so the sentence names only subtypes.

The rule that finishes them is one line of grammar -- a bare `ParserNode::CreatureSubtype` is a
whole `AnimatedTypeLine`, and the right-recursive "`<creature subtype>` `<type line>`" rule that
already exists then stacks the runs, which is what "kithkin spirit warrior avatar" needs. What
stopped D-197 writing it was not the rule but what the resulting node would *mean*: the line it
builds sets a creature-subtype bit and **no card type bit**, and `ObjectSetTypeLine::Replacing`'s
doc said the line "replaces the types the object had", which over a card-type-less line reads as
"the object's card types are replaced by none".

**That reading is wrong, and the fix is to the documentation rather than to the node.** A
type-changing effect replaces the rows of the type line it *names* and says nothing about the rows
it does not [CR 205.1a]: an effect that names subtypes replaces the subtypes of that class, and an
effect that names card types replaces the card types. So a subtype-only `Replacing` line says "the
object's creature types become exactly these", which is what "becomes a human warrior" means for an
object that was already a creature, and it says nothing at all about its card types -- correctly,
because the sentence does not.

The existing card-type-naming lines are unaffected by saying it this way. "Target land becomes a
3/3 creature." does make the land stop being a land, and it does lose its land subtypes -- but that
follows from the *card types* being replaced [CR 205.1a makes subtypes that are no longer relevant
fall away], not from the subtype row of the line being empty. Reading an unnamed row as "untouched"
is therefore the only reading under which the two cases are the same statement, and it is also what
the "still a land" and "in addition to its other types" clauses are for: they are what a card
writes when it wants the card-type row *added to* rather than replaced.

No node changes: `Replacing`, `InAdditionToOtherTypes` and `TypeLine` are all exactly as they were,
and `TypeLine::empty()` with one creature bit set is a value the type already represents. This
entry is the documented meaning the new rule relies on.

**The cost to the Earley table was the other reason to stop**, since `CreatureSubtype` is one of
the highest-frequency nodes in the corpus and this makes every occurrence of one a candidate
`AnimatedTypeLine`. It turns out not to add a single ambiguous derivation: an `AnimatedTypeLine`
only ever reaches an `ObjectAnimation` through a rule that also consumes a power and toughness,
written either in front of the line or in the "with base power and toughness" tail, and no existing
rule can derive an `AnimatedTypeLine` over a lone subtype -- so the new items complete spans
nothing else was competing for. Measured rather than argued: a `debug_many --file` pass over the
whole corpus after the change reports **zero `table` verdicts and zero `rule` verdicts**, every
failure being a `parse` or a `lex`. The corpus pass is +12 cards and +20 abilities with no drop.

## D-199 · a flavor word is a node of its own, `Ability::FlavorWord`, not a variant of `ExpandedAbilityWord`

`LongDash` was 202 failing abilities, and the largest family in it is the ability a card names in
its own fiction: "Dominate Monster — When this creature enters, gain control of target creature for
as long as you control this creature." (Mind Flayer), "Fabricator Claw Array — Whenever another
nontoken artifact creature or Vehicle you control enters, draw a card." (Canoptek Spyder),
"Guardian Protocols — {3}{B}, Sacrifice this creature: ..." (Lychguard), "Displacement — {3}{U}:
Return this creature to its owner's hand." (Displacer Beast), "Jump — During your turn, ~ has
flying." (Freya Crescent).

Nothing was missing from the lexer. `Token::FlavorWord` has existed all along, `mtg_data` generates
the whole list, and "fabricator claw array" lexes to **one** token however many words it runs to.
`boseiju_tree` even had the `Node` impl and the `MtgDataNodeKind::FlavorWord` id for it. What was
missing was any rule at all: `grep FlavorWord boseiju_parser` returned nothing, so the parse read
the word, could do nothing with it, and gave up on the dash that follows.

The rule is the twin of the ability-word rule two lines below it in `rules/ability.rs`:
"`<flavor word>` — `<written ability>`" is an `Ability`. The word has no game meaning [CR 207.2d],
so the ability it labels parses exactly as it would without the label, and everything a written
ability can be -- a triggered ability, an activated ability with a cost, a static ability with a
duration -- comes free. One rule per flavor word, because the id a `LexerToken` rule is keyed on is
the id of the value the token carries.

**The tree choice is the only judgement here.** The cheap option was a `Flavor(..)` variant on
`ability_word::ExpandedAbilityWord`, which would have cost one variant and no new node at all --
the existing `AbilityWord — WrittenAbility` rule would then have read both. It is the wrong
grouping. An ability word and a flavor word are both italic and both have no game meaning, but they
are opposite kinds of label: an **ability word** ties cards together *across* sets, so "landfall"
means the same thing on all 192 printings of it and a consumer can usefully ask "which cards have
landfall"; a **flavor word** names *this one card's* ability and appears nowhere else, so the same
question over it is always "one card". `mtg_data` generates the two lists separately for that
reason, and collapsing them would have put "Landfall" and "Fabricator Claw Array" in one
vocabulary.

So: a new `FlavorWordAbility` struct node (`word`, `ability`), a new `Ability::FlavorWord` variant
and a new `NodeKind::FlavorWordAbility`, all additive. The struct uses `#[derive(Node)]` rather
than a hand-written impl -- AGENT.md's note that the struct path is untested is now one node less
true, and the derived `children`/`display`/`Spanned` are what the debug tree prints above.

## D-200 · an `Idris::COUNT` that is not its own type's silently aliases ids across token families

Iteration 148 shipped D-198 and D-199 and was reverted, not because either rule was wrong but
because D-199's rule set was the **first code in the tree to key a rule on a flavor word's id**,
and that id space was broken before it: `boseiju_lexer/src/token/terminal/mtg_data_as_token/
flavor_word.rs` declared `const COUNT: usize = mtg_data::AbilityWord::COUNT` while `id()` returned
`mtg_data::FlavorWord::id()`. The file is a copy of its ability-word sibling -- the doc comment
still read "Wrapper around the ability word", and `all()` still named its binding `ability_word` --
and the `COUNT` line was copied with it.

`idris_derive` lays sibling enum variants out by summing the inner `COUNT`s, so `Token::FlavorWord`
was allotted `AbilityWord::COUNT` ids while occupying `FlavorWord::COUNT` of them -- an order of
magnitude more. Every flavor word past the allotment therefore **aliased the id of a later token
family** (`FormatSpecific`, `GameTerm`, `KeywordAbility`, `KeywordAction`, …). Nothing noticed,
because no rule and no node had ever been keyed on a flavor word id: the aliasing was latent in a
region of the id space nothing addressed.

The one rule per flavor word addressed all of it at once. `uncompleted_items` is keyed by node id,
so a `KeywordAbility` token could advance a flavor-word item, whose reduction pattern then could
not match, fell to the generated `_ => Err` and failed the **whole card** -- and which derivation
got picked is the randomly-seeded table dedupe, so the failure appeared and disappeared between
processes. Iteration 148's own notes recorded the symptom ("Kicker—Sacrifice a creature." returning
`ok ok rule ok` in one process) and misattributed it to "a rule somewhere whose `expanded` and
`reduction` disagree".

**The general statement, which is what this entry is for: an `Idris` impl whose `COUNT` is not
`COUNT` of the type its `id()` indexes is a bug with no local symptom.** Over-allocating wastes
ids and is invisible; under-allocating makes two unrelated node kinds share an id, which the Earley
table reads as "the same symbol". Neither shows up until some rule keys on the under-allocated
range, and then it shows up as a nondeterministic whole-card failure somewhere else entirely. There
is at least one more of these in the tree -- `StandaloneAbilityWord`'s `COUNT` in
`boseiju_tree/src/ability_tree/ability/ability_word.rs` reads `StandaloneKeywordAbility::COUNT`,
the same copy-paste -- and whether it is the harmless direction has not been measured.

No design changed here, and the fix is two lines (`COUNT` and `name_from_id` off
`mtg_data::FlavorWord`). The entry exists so the next copy of a `mtg_data_as_token` wrapper gets
its `COUNT` line read rather than copied.

**Addendum, iteration 150: the audit is done and the tree is now clean.** All 155 `const COUNT`
declarations across `boseiju_lexer/src`, `boseiju_tree/src` and `boseiju_parser/src` were read
against their own `fn id()`. 135 are `= 1` with `id()` returning `0`; one is
`token/tensed.rs`'s product `T::COUNT * Tense::COUNT` against
`self.token.id() * Tense::COUNT + self.tense.id()`; one is `terminal/mana_symbol.rs`'s deliberate
`= 1` / `id() -> 0`, which collapses every mana symbol onto one id on purpose; the sixteen
`mtg_data_as_token` and `intermediate` wrappers each name the same `mtg_data` type their field
holds. **Exactly two were wrong, both the same copy-paste from the same sibling, and both in
`boseiju_tree`:** `StandaloneAbilityWord` (`ability/ability_word.rs`) and `StandaloneKeywordAction`
(`imperative/keyword_action.rs`) each declared `COUNT` and `name_from_id` off
`boseiju_lexer::terminal::StandaloneKeywordAbility` while `id()` indexed their own 62-variant and
13-variant enums.

**Both erred in the harmless direction: 204 allotted against 62 and 13 used, so the surplus ids
were never produced and nothing ever aliased.** Measured, not assumed --
`check.sh` after the fix read `14827 -> 14828` cards, `35687 -> 35687` abilities,
`+225` frontier, i.e. flat plus one card of P-008 noise. The `name_from_id` half was not harmless
in the same way: it was returning a *keyword ability's* name for an ability-word or keyword-action
id, so any diagnostic that printed one printed an unrelated word. That is the part of the fix
worth having.

## D-201 · `PrototypeKeywordAbility` carries the alternative size as well as the alternative cost

`keyword_ability/prototype.rs` read "prototype `<cost>`" with no p/t, and the node had only a
`cost` field -- so it matched **nothing the corpus prints**. All 21 printings of prototype write
both halves: "prototype {2}{g}{g} — 3/3", "prototype {4}{u}{u} — 6/6". The parse ran the cost and
gave up on the em dash.

The size is not derivable from the cost, and it is not a separate ability either: prototype is one
keyword that offers the spell an alternative mana cost *and* an alternative printed power and
toughness at once [CR 702.160a], and the reminder text says so ("different mana cost, color, and
size"). So a `power_toughness` child on the node is the shape -- **additive**, a new child on an
existing node, and `PowerToughness` is a node the tree already has and the parser already derives.

Replacing the cost-only *rule* with "`<Prototype>` `<cost>` `<long dash>` `<power/toughness>`" is
not a tree change and costs nothing: nothing parsed through the old rule, because the dash always
followed. The rule is rewritten with `rule!` rather than left hand-spelled, so `expanded` and
`reduction` cannot drift.

The old `display` wrote "prototype" and then the cost at the same indentation; with two children it
labels them, which is what every other two-child keyword ability does.

## D-202 · an ability word can be a whole ability by itself: `Ability::StandaloneAbilityWord`

"Start your engines!" is a keyword ability [CR 702.179a], but `mtg_data` types it as
`AbilityWord::StartYourEngines`, so the lexer hands the parser a `Token::AbilityWord`. Every rule
over an ability word until now was the em-dash shape -- "`<ability word>` — `<written ability>`" --
because that is what an ability word is for [CR 207.2c]: it labels another ability and means
nothing without it. "Start your engines!" has nothing after it. **41 abilities in the corpus are
exactly that word, never once followed by an em dash or a dot**, all failing with group `EOF`.

**Tree change, additive: a new last variant `Ability::StandaloneAbilityWord(ExpandedAbilityWord)`.**
The child is the word itself; nothing new had to be declared, because `ExpandedAbilityWord` and its
`Standalone` variant already exist and already carry `StandaloneAbilityWord::StartYourEngines`.
Appended last so no already-exported variant id moves. The alternative -- adding `StartYourEngines`
to `boseiju_lexer::terminal::StandaloneKeywordAbility` so it could ride the keyword-ability path --
was rejected: that enum is a mirror of `mtg_data::KeywordAbility`, it has a
`From<Self> for mtg_data::KeywordAbility` impl, and there is no variant to map onto. Contradicting
the data's own classification is not the parser's call (see D-045).

**The two rules build an `AbilityTree` directly, not an `Ability`,** and they live in
`rules/ability_tree.rs` for that reason. An `Ability` only closes into a tree with a `Dot` after
it, and this word has no dot -- the same shape keyword abilities have, which they get through
`MultipleKeywordAbilities`, a node that can only hold `KeywordAbility`. So: "`<word>`" alone is a
tree, and "`<tree>` `\n` `<word>`" appends to one. Both forms occur and most printings use the
second (the word is the last line).

**Why the rules are keyed on the lexer token and not on `ParserNode::AbilityWord`.** `idris_derive`
gives a *named-field* enum variant exactly one id regardless of its payload, and only an
*unnamed* single-field variant inherits the inner type's id range. `ParserNode::AbilityWord
{ ability_word }` is named-field, so all 62 ability words are one and the same grammar symbol and a
rule keyed there could not tell this word from "battalion"; `ParserNode::LexerToken(Token)` is
unnamed, so a token-keyed rule can. This is the same property D-199/D-200 relied on for flavor
words, stated here as the general fact it is, because it decides where any word-specific rule can
be keyed.

## D-203 · the attack deeds carry what was attacked, not just who attacked

`rules/deed/attack.rs` read "`<subject>` attacks" and stopped there, so every wording that says
*what* the attack was aimed at or *which creatures* made it died on the next word. Two families,
both measured against the iteration-150 report:

- "whenever you attack with one or more creatures" and its siblings -- 41 abilities in the `With`
  group, the plurality of it.
- "whenever you attack a player", "whenever one or more Merfolk you control attack a player" --
  40 abilities, split across the `A`, `And`, `Commander`, `Enters`, `It` and `Put` groups, because
  the token the parse sat on depended on what came after the article.

**No tree change was needed for the first family.** `PlayerAttack` already declares
`attack_with: Option<PassiveCreature>` and all four existing rules passed `None` -- the slot was
built and never filled. That is worth stating plainly, because the iteration-150 handover scoped
this fix as "add a child to `PlayerAttacksAction`" after reading
`rules/event/player_performs_action/player_attacks_action.rs`, which is **not compiled**: the whole
of `rules/event/` is missing from its parent's `mod` list, and the `boseiju_tree` node that file
builds (`action::PlayerAttacksAction`) is reachable from no live rule at all. The live grammar
routes attacks through `deed::attack::Attack`, and `rules/event.rs` builds an `Event` from a
`DeedPassiveForm`. **Before scoping a node change off a rule file, check the file is in its parent's
`mod` list** -- 28 of them are not.

**Tree change, additive, for the second family: an `attacked: Option<PassivePlayerReference>` child
on `CreatureAttack<Q>` and on `PlayerAttack<Q>`.** Appended last on both, so no existing child's
position moves; `CreatureAttack` goes 1 -> 2 children and `PlayerAttack` 2 -> 3, against
`MAX_CHILDREN_PER_NODE` 12. It is `Option` for the same reason `attack_with` is: the defender is
only sometimes written, and "whenever this creature attacks" means *any* defender.

The type is a player reference and not something wider on purpose. A creature can be declared
attacking a player, a planeswalker or a battle [CR 506.2], but the corpus writes the second and
third in **3 abilities** between them ("attacks a battle" twice, "a planeswalker you control"
once); `PassivePlayerReference` covers the other ~37 and is a node the parser already derives
everywhere. Widening it to a player-or-permanent reference, which no node in the tree currently is,
would be a new node family bought for three abilities.

Five rules, all in `rules/deed/attack.rs` next to the four they extend, and all over the existing
`PlayerPassive`/`PlayerActive`/`CreaturePassive`/`CreatureActive` symbols rather than over "you":
the attacked player is `PlayerPassive` in every case, since "a player" is never targeted here.
"whenever a player attacks with", "whenever an opponent attacks with" and "whenever two or more
creatures you control attack a player" all come free from that.

Out of scope and left failing, with the wording that blocks them: "attacks a battle" (no battle
reference reaches `PlayerPassive`), "with one or more equipped creatures" (`CreaturePassive` does
not build "equipped creatures"), "with your commander" and "with ~ and another legendary creature"
(not creature references).

## D-204 · a trigger condition can be an enumeration of trigger conditions

"when this creature enters and at the beginning of your upkeep, surveil 1." is **one** triggered
ability with **two** trigger conditions: it fires on the enters event and again at each upkeep, and
there is a single effect written once. CR 603.1 allows an ability to have more than one trigger
event this way, and the corpus writes it with "and" between the two conditions, never with "or".

**Sizing, over `dev/state/oracle.json` by regex rather than by group** (the family is spread over
the `And`, `Boo`, `Cycle`, `Exile`, `FaceDown`, `PhaseOut`, `Whenever` and `When` groups, so no
per-group view shows it): `test("(when|whenever|at the beginning)[^,]* and (when|whenever|at the
beginning)")` over every failing ability's text matches **58** abilities when the first condition
opens the ability and **82** counting the ones where it does not. The `And` group's own buckets --
"when this enchantment enters and…" (11+5+2), "at the beginning of your upkeep and…" (6+2), "when
this creature enters and wh…" (5), "when this artifact enters and…" (2) -- are all this one
construction, which is why they looked like siblings in the iteration-151 handover.

**Tree change, additive: a `OneAmong(OneAmong<TriggerCondition>)` variant on
`TriggerConditionKind`,** appended last so no existing variant id moves. The alternatives are full
`TriggerCondition`s and not bare `TriggerConditionKind`s on purpose: each half carries its own `if`
condition in wordings such as "when ~ enters and whenever you cast a spell with mana value 6 or
greater", and flattening them to kinds would drop that. `OneAmong<T>` stores a
`HeapArrayVec<T, MAX_CHILDREN_PER_NODE>`, so the recursion through `TriggerCondition` is boxed the
same way `Deed::OneAmong(OneAmong<Self>)` already is, and the 12-child ceiling applies to the
number of alternatives.

`OneAmong` is the right node even though the connective is written "and", because the ability
triggers on *any one* of the events, not on all of them together -- the enumeration is disjunctive
in meaning whatever the English says. That is the same reading `deed::Deed::OneAmong` already has
for "whenever ~ enters or attacks". The genuinely conjunctive "whenever this creature attacks
**and** isn't blocked", where both must hold for a single trigger, is a different construction and
is **not** covered here: it needs a negated passive deed that does not exist yet (iteration 151
measured it at `parse @23 BeNot`).

One rule, in `rules/triggered_condition.rs` next to the rules that build the halves:
"`<trigger condition>` and `<trigger condition>`" -> `TriggerCondition`. It is binary, so a
three-way enumeration nests to the left and `one_among_trigger_conditions` splices the left hand
side's alternatives in rather than nesting them -- the same shape as
`deed::shared_subject::one_among_deeds`. The splice is guarded on the left hand side carrying
neither a condition nor a frequency of its own, so nothing is silently dropped when it does; in
that case it nests instead.

## D-205 · a Class reaching a level is a deed: `Deed::BecomeLevel`

The `Level` group is 129 abilities and three constructions, none of which had any node at all --
`level` lexes as `CardProperty::Level` and nothing consumed it:

- "`{1}{R}`: level 2", the Class level-up activated ability [CR 717.2] -- **68 abilities**.
- "level 1-3", "level 4+", the band headers of a Level Up creature -- **50 abilities**.
- "when this class becomes level 2, `<effect>`" -- **11 abilities**.

**Tree change, additive: `deed::become_level::BecomeLevel<Q>`**, a new deed with a
`Permanent<Q>` and a `Number`, plus a `Deed::BecomeLevel` variant, a `DeedNodeKind::BecomeLevel`
and a `PlayerAction::BecomeLevel`, all appended last so no existing id moves. The first and third
construction are the same deed in the two voices -- the active one is the effect of the level-up
ability, the passive one is the event the abilities a Class gains answer -- which is exactly what
the `Deed<F>` form parameter is for.

The permanent is a child and not left implicit because the passive form writes it ("when **this
class** becomes level 2"); the active form fills it with the self reference, the way
`cost/tap_cost.rs` does for "{T}".

`BecomeLevel`'s `Node` impl is **hand-written on purpose**, against AGENT.md's "add a new node with
`#[derive(Node)]`": the derive emits `crate::NodeKind::#kind`, a bare variant, and every deed's
`node_id` is a `NodeKind::DeedKind(DeedNodeKind::_)`. No deed struct in the tree is derived for
that reason -- `choose_new_targets.rs` derives only its auxiliary enum. Extending the derive with
a `kind_path = ...` option would take the whole deed family through it.

`PlayerAction::BecomeLevel` is what makes the active form an imperative. `DeedActiveForm` is
consumed by nothing but the shared-subject rules, so an active deed reaches a statement only by
being lifted into `PlayerAction` first -- the same route `Regenerate` takes, which is likewise a
thing that happens to a permanent rather than something a player does.

**Left undone: the 68 "`{cost}`: level N" abilities, because Oracle text writes them with no
closing period.** "`{3}{R}{G}`: level 3." parses; "`{3}{R}{G}`: level 3" is `parse @18 EOF`.
`rules/ability_tree.rs` requires a `Dot` after every `Ability`, and the only dotless path into an
`AbilityTree` is `MultipleKeywordAbilities`. The band headers (50) need a level-band ability node
that nothing in the tree has yet.

## D-206 · "`<cost>`: level N" is an ability tree, keyed on the deed

D-205's tree design was written but never landed: iteration 152 was reverted, so `BecomeLevel`
did not exist in the tree this iteration opened. It is rebuilt here to D-205's shape --
`deed::become_level::BecomeLevel<Q>` with a `Permanent<Q>` and a `Number`, a
`DeedNodeKind::BecomeLevel`, a `Deed::BecomeLevel` and a `PlayerAction::BecomeLevel`, all appended
last. Both wordings D-205 measured and left undone -- the 68 "`{cost}`: level N" and the 11 "when
this class becomes level N" -- are closed here; only the 50 band headers remain.

**The two voices take two different routes out of the deed, which is why both enum variants are
needed.** The active form is the effect of the level-up ability, so it reaches a statement through
`PlayerAction::BecomeLevel`, as D-205 says. The passive form is a trigger condition, and a trigger
condition is a `Deed<F>` -- `rules/event.rs` reads a `DeedPassiveForm` and nothing else -- so it
needs the `Deed::BecomeLevel` variant and a lift in `passive_deeds.rs`. `active_deeds.rs` gets no
entry: `DeedActiveForm` only feeds the shared-subject rules, and "level 2" shares a subject with
nothing, having none.

**The passive form is the only one written with a subject and a verb.** All 11 abilities say "when
this class becomes level N", so `passive_rules()` is keyed on `PermanentPassive` -- "this class"
already reduces to one -- "become", `CardProperty::Level` and a `Number`. There is no active
"`<permanent>` becomes level N" imperative in the corpus, which is the whole point of the
subjectless rule below: the active form writes its subject nowhere. The base form is generated
beside "becomes" the way `deed/becomes_the_target.rs` does, so a "whenever a Class you control
become(s) level 2" wording would read too.

**The dot-less ability is read at the `AbilityTree` level, keyed on `DeedBecomeLevelActive`.**
Two rules in `rules/ability_tree.rs`:

- "`<cost>` : `<become level active>`" -> `AbilityTree`
- "`<ability tree>` newline `<cost>` : `<become level active>`" -> `AbilityTree`

This is the one activated ability Oracle text writes without a sentence-ending period, because
its effect is a bare level rather than a sentence \[CR 717.2\] -- 68 abilities in the corpus, not
one of them dotted. The alternative, making `Ability -> AbilityTree` dot-less in general, is what
must not happen: it would hand every dotted card a second derivation of its last ability, and
`parse_ability_tree` reports a top-level ambiguity as a failure. That is the same argument the
comment at the top of `rules/imperative_list.rs` makes about why there is no dot joiner there.
Keying on the deed instead means the rules cannot reach any other wording, and it is the shape
`D-202` already used in this very module for "Start your engines!", the other ability whose whole
text carries no period.

The nesting between the activated ability and the deed -- `Imperative`, `ImperativeList`,
`Statement::Imperatives`, `SpellAbility` -- has one child each and nothing of its own to carry, so
a `level_up_ability` helper builds it once for both rules, beside the `start_your_engines` helper
that does the same job. The newline-joining rule uses `try_push`, so a card with more level-up
abilities than a node can hold children is a rule that does not apply rather than a panic.

**Still undone: the band headers, 50 abilities.** "level 1-3" followed by "4/4" on its own line is
one ability of a Level Up creature \[CR 711\] split across two lines, and the `4/4` half is the
`BarSymbol` group; there is no level-band node.

## D-207 · a Level Up creature's band is one ability: `Ability::LevelBand`

A leveler [CR 711] writes its bands as level symbols printed down the card, and Oracle text puts
each band's two halves on two lines of their own: `"level up {2}{g}"` / `"level 1-3"` / `"4/4"` /
`"level 4+"` / `"6/6"` / `"trample"`. Neither half of a band carries a closing period, and
neither means anything without the other, so a band is **one** ability of the card [CR 711.2]
assembled **across** the newline that separates its range from its power and toughness. 26 cards
in the corpus, 50 band headers and the 50 power/toughness lines under them.

**The node.** `ability::level_band::LevelBandAbility` holds a `LevelRange` and the
`PowerToughness` that `rules/power_toughness.rs` already builds, and is appended to `Ability` as
`Ability::LevelBand`. `LevelRange` is an enum of two struct variants rather than one struct with
an optional upper bound: the last band of every leveler is open ended ("level 4+") and every band
before it names both ends ("level 1-3"), and a single struct would have to carry a highest level
the card never printed. Four `NodeKind` variants appended last (`LevelBandAbility`, `LevelRange`,
`LevelRangeBounded`, `LevelRangeOrMore`); the `Ability` variant needs no `NodeKind` of its own
because the whole enum answers `NodeKind::AbilityKind`. All four tree nodes are
`#[derive(Node)]`, following `SagaChapterAbility`, which is the other labelled ability and the
one derived struct node already in the tree.

**What the band does *not* carry: the abilities printed in it.** Guul Draz Assassin's
`"{b}, {t}: target creature gets -2/-2 until end of turn."` sits under its band's power and
toughness and, by the rules, is granted by that band. It is read as an ability of its own, by the
ordinary dotted-line joining rule, and the band says only its range and its power and toughness.
Two reasons. Each such line *is* a complete ability — it parses today, unchanged — so nothing is
lost but which band granted it. And pulling the following lines into the band would mean a rule
competing with the general `<ability tree> \n <ability> .` joiner over the same span, which is a
top-level ambiguity, which `parse_ability_tree` reports as a failure: the band would cost more
cards than it gained. Widening `LevelBandAbility` with the abilities it grants stays open as a
later, additive change.

**The rules.** `rules/level_range.rs` reads `level <number> - <number>` and `level <number> +`
off the lexer — the dash is the same `NumberOperation::MinusSymbol` as in "-1/-1" and the plus
the same `PlusSymbol`, because a range is written with no word between its ends.
`rules/level_band.rs` joins a range, a newline and a power/toughness into `ParserNode::LevelBand`.
That is a grammar symbol of its own rather than a `ParserNode::Ability` for the same reason
`D-202` gave "Start your engines!": an `Ability` only closes into a tree with a `Dot` after it,
and a band has none. The lift is one rule in `rules/ability_tree.rs`,
`<ability tree> \n <level band>` → `AbilityTree`, keyed on `LevelBand` so the dot-less path it
opens cannot reach any other ability. There is no standalone `<level band>` → `AbilityTree` rule
beside it: a leveler's text always opens with its "level up `<cost>`" keyword ability [CR 711.1],
so a band is never a card's first line, and a rule for it would be dead.

**Measured.** 20 of the 26 levelers parse whole where none did; the other six fail on blockers
of their own (`Source` on Hedron-Field Purists, `Everything` on Hexdrinker, `Not` on Lighthouse
Chronologist, `Except` on Zulaport Enforcer). The *ability* count does not move: the harness
grades one newline-separated line at a time and a band is two of them, so neither line scores
even though the card now parses. That is the one case where the card count is the honest number.

## D-208 · the "leveler" card layout parses, and what that says about the card count

**`boseiju_parser::parse_card` parses the layout before it ever looks at the text, and only two
layouts have a parser: `"normal"` and `"token"`.** Everything else returns
`LayoutParseError::UnknownLayout`, so the card can never count however well its Oracle text reads.
`dev/README.md` spells out that the oracle's card verdict is `parse_card`'s -- "it runs the layout
checks by sending the card through `parse_card` with its Oracle text removed, parses the text
itself once, and a card counts as parsed when both succeed" -- and the layout check is the half no
error list mentions, because the node and token lists are built from the *text* pass.

This was found the hard way: `D-207` made 20 of the 26 levelers parse their text whole, every one
of them printing `ok` under `debug_many`, and `check.sh` reported **+1 card**. The layout gate was
the reason.

**The fix: one node for every single faced frame.** A leveler [CR 711], a Saga, a Class, a Case,
a mutating creature and a prototype card all have exactly the fields a normal card has -- one
`mana_cost`, one `type_line`, one `oracle_text` -- and what each frame adds is said in the Oracle
text and read by the ability tree: a Saga's chapters, a leveler's bands, a Class's levels. So
there is one `card::layout::SingleFacedLayout` holding the same three parsed parts as
`NormalLayout` plus **the frame it was printed in**, answering `NodeKind::Layout(self.frame)`.
Six copies of `normal.rs` would have been six identical files differing in one string.

It is written out by hand rather than derived because a layout node fills six fixed child slots
in the order `NormalLayout::children` documents, which `#[derive(Node)]` does not express -- so
it follows `normal.rs`, which is the shape of the thing, rather than copying an ability node.

The frame is carried rather than dropped because `Layout::root()` is what the exports and the
webdemo walk: a Saga returning a node that calls itself `Normal` would lose the one fact the
`Layout` enum exists to carry. That is also why `LayoutNodeKind` is now `pub use`d from
`boseiju_tree` -- the parser's dispatch names the frame -- and derives serde, because the node
stores one.

`Layout` gains the field on `Leveler`, `Class`, `Case`, `Mutate` and `Prototype`, whose
`unimplemented!()` and placeholder arms become real ones, plus a new `Saga { layout }` variant
appended last: a Saga was the one single faced frame the enum had no variant for at all, and
`LayoutNodeKind::Saga` is likewise appended last so no existing layout id moves. The parser's
`layout.rs` gains one dispatch arm per frame, all six calling the same
`single_faced::parse_single_faced(from, frame)`.

**Measured: +59 cards** (14889 -> 14948), with `abilities parsed` unmoved at +1 -- the harness
grades one newline-separated line at a time and a band is two of them, so `D-207`'s bands score
nothing even when the card parses. Nothing can regress here: a card with one of these layouts
could not parse at all before, so the worst this does is move its failure from the layout to its
text, and the text pass already ran on every card whatever its layout.

**Left undone.** The remaining single faced frames are the supplemental ones -- `planar` (207
cards), `vanguard` (107), `scheme` (102), `emblem` (87) -- which have no mana cost and type lines
("Plane — Zendikar", "Vanguard", "Ongoing Scheme", "Emblem") that `TypeLine::parse` may not read;
they are one dispatch arm each once that is checked. The multi faced ones (`transform` 401,
`front_card` 291, `adventure` 170, `split` 137, `modal_dfc` 100, `flip` 26, `meld` 21) keep their
text in `card_faces` rather than in `oracle_text` and have more than one of each field, so they
need a layout node that is genuinely new -- a bigger job, and the largest single block of cards
left in the corpus.

## D-209 · the supplemental single faced frames are not in the measured corpus

`D-208` left "the four supplemental single faced frames -- `planar` (207 cards), `vanguard` (107),
`scheme` (102), `emblem` (87) -- one dispatch arm each" as the next, cheap target, and iteration
154 handed it on as such. **It is worth zero cards, and the arms are not written.**

`boseiju_bin/bin/oracle.rs` takes its corpus from `mtg_cardbase::AllCardsIter::hexxed_v1_cards()`,
not from every line of `cards.jsonl`. That filter drops a card whose `set_type` is `"funny"`, one
not printed on paper, one whose `layout` is literally `"scheme"`, and one that is `not_legal` in
every format at once. `cards.jsonl` has 38324 records; the oracle grades 30692 of them, and the
layouts it actually contains are exactly these fourteen:

    normal 29540, transform 388, saga 180, adventure 151, split 123, modal_dfc 98,
    prepare 46, mutate 34, class 34, leveler 25, meld 21, flip 20, prototype 19, case 13

`planar`, `vanguard`, `emblem` and `token` are **not among them** -- a plane, a vanguard avatar and
an emblem are not legal in any format, and `scheme` is named in the filter by hand. So is
`art_series`, `double_faced_token`, `host` and `augment`. Counting a layout in `cards.jsonl` with
`grep`, which is what `D-208` did to size this, counts cards the gate never looks at.

Two things found on the way, kept here so nobody re-measures them:

- **Their type lines would mostly have read.** `ManaCost::parse("")` returns an empty symbol list
  rather than an error, `CardType` has `Plane`, `Vanguard`, `Scheme`, `Emblem` and `Phenomenon`,
  and `Ongoing` is a `Supertype`, so "Vanguard" (107), "Scheme" (81), "Ongoing Scheme" (21),
  "Emblem" (35) and "Phenomenon" (21) all parse as they stand. The two that would *not*:
  "Plane — Tarkir" (186) and "Emblem — Koth" (52), because `TypeLine::parse` only tries a subtype
  against the card types it has a branch for and there is no planar branch -- `mtg_data` has no
  planar type enum at all, and an emblem's subtype is a `PlaneswalkerType` the loop will not reach
  while the card type is `Emblem` rather than `Planeswalker`. Both are moot at zero cards.
- **`prepare` (46 cards) is in the measured corpus and is multi faced**, not a frame of its own:
  its records carry `"oracle_text":null` and a `card_faces` array, exactly like `transform` and
  `split`. It belongs to **P-013**, which is the data gap, and it raises that block from 1146
  records to the 847 of them the oracle actually grades (transform 388, adventure 151, split 123,
  modal_dfc 98, prepare 46, meld 21, flip 20).

**What this means for the next iteration: the layout gate is finished.** Every single faced frame
the oracle grades has a parser as of `D-208`, and every frame left is `P-013`'s. There is nothing
cheap left here.

## D-210 · `D-206` landed, and `D-208` is what makes it worth cards

The two Class wordings `D-205` designed and `D-206` detailed -- "`{cost}`: level N" (68 abilities)
and "when this class becomes level N" (11) -- are now in the tree, built to `D-206`'s shape without
deviation: `deed::become_level::BecomeLevel<Q>` with a `Permanent<Q>` and a `Number`, a
`DeedNodeKind::BecomeLevel`, a `Deed::BecomeLevel`, a `PlayerAction::BecomeLevel`, the subjectless
active rule and the two-tense passive rule in `rules/deed/become_level.rs`, one lift in
`passive_deeds.rs`, one in `player_action.rs`, and the two dot-less `AbilityTree` rules keyed on
`DeedBecomeLevelActive`. They were written twice before, by iterations 152 and 153, and both of
those iterations were reverted for reasons that had nothing to do with this code -- read `D-205`
and `D-206` for the reasoning rather than re-deriving it.

**What is new is that it is no longer a cards-zero fix.** Iteration 153 measured `+76` abilities
and `0` cards, because a Class card could not parse at all while `"class"` had no layout parser.
`D-208` gave it one, so before this change **8 Class cards had no failing ability but a `Level`
one** -- Builder's, Caretaker's, Cool but Rude, Druid, Gossip's, Hunter's, Stormchaser's, Wizard --
found by selecting, over the report the harness leaves on disk, the cards whose every ability
outcome is either `"ok"` or the group being considered:

    .cards[] | select([.abilities[] | .outcome.group // "ok"]
           | all(. == "ok" or . == "Level")) | .name

That filter is the general form of "what is this group actually worth in cards", and it is one
second against a report that already exists. It is worth running on a group *before* taking it: a
group whose cards all have a second blocker is an abilities-only fix, and with the card count
fluttering by one (see iteration 154's notes) an abilities-only fix is at the mercy of the flutter
at the gate.

## D-211 · "the next" is a quantifier, and "you cast" can carry a timeframe

"The next spell you cast this turn has convoke." (`Next`, 27 of the group's 124 abilities) needs
two things the tree did not have, and both are additive.

**`NextQuantifier`, appended to both quantifier enums.** Written where a count goes and read like
one, "the next" does not count a set that already exists: the object it picks is the first one to
come along *after* the effect is created \[CR 611.2c\], and that set is empty at the moment the
ability resolves. So neither `ActiveQuantifier::All` nor a `CountQuantifier` of one can stand in
for it -- "the next spell you cast this turn" and "a spell you cast this turn" pick different
spells. `quantifier::NextQuantifier` is a span-only node, the shape `All` and `Any` already have,
with `NodeKind::QuantifierNext` and a `Next(NextQuantifier)` variant appended last to
`ActiveQuantifier` and to `PassiveQuantifier` so that no existing quantifier id moves. Both
readings are given because the corpus writes both: the spell is acted upon in "the next spell you
cast this turn gains storm" and only described in "the next spell you cast this turn costs {1}
less to cast".

The two rules live in `rules/quantifier.rs` and are keyed on the token pair "the" + "next", so
they feed every object family through the existing `[<quantifier>, <specified X>]` rules rather
than needing a rule per noun -- no new rule in `object/spell.rs` was required.

**`CasterSpecifier` gains an optional `timeframe`.** "spells you cast **this turn**" did not
parse either (it failed on `ThisTurn`, not on `Next`), because the caster clause had nowhere to
put a when. The duration is the same `BackwardDuration` a condition reads in "if you cast a spell
this turn", and it belongs to the casting the clause describes rather than to the spell, so it is
a second child on `CasterSpecifier` -- `Option<BackwardDuration>`, rendered as `timeframe: none`
when absent -- and not a new entry in the specifier list. The generated rules in
`object_specifiers/spell_specifiers.rs` cover both tenses of "cast" against both backward
durations, the way `conditional/event_occured.rs` does.

**Why not squeeze it in.** A `SpellSpecifier::Next` would have put a selection rule in the list of
properties that narrow a noun, where it would then have to be read back out by every consumer
that wants to know how many. A `CountQuantifier { number: 1 }` would have made "the next spell"
and "a spell" the same tree. Both lose the distinction silently, which is the thing "Changing the
tree" says not to do.

## D-212 · several players sharing one deed is a player reference, not a deed shape

"you and target opponent each draw a card." (`And`, 41 of the group's 234 abilities) names two
players and gives them one deed. The tree had no way to say that: every deed carries a single
`PlayerReference` as its subject.

**`SeveralPlayers`, appended last to `PlayerReference`.** `player::SeveralPlayers<Q>` holds a
`HeapArrayVec<PlayerReference<Q>, MAX_CHILDREN_PER_NODE>` -- the shape
`object::MultipleObjectReferences` and `object::OneAmong` already have -- with
`NodeKind::SeveralPlayers` and a `Several(..)` variant appended last to `PlayerReference` so that
no existing player reference id moves. It is deliberately *not* `OneAmong`: that node is a
disjunction ("target artifact or enchantment" picks one), and "each" says the opposite -- every
member takes the action. Each member keeps its own count, so "you and *target* opponent" targets
exactly one player while naming two, and a consumer that wants the targets looks inside rather
than at the reference as a whole.

**Why the subject and not the deed.** The alternative was a deed-level "distributed over several
players" wrapper, or a second player child on each deed. Both would have needed one change per
deed family. Putting the conjunction in the reference costs **one rule** in `rules/player.rs`,
keyed on the token sequence `[<active player>, "and", <active player>, "each"]`, and every deed
reads it with a rule it already has: a plural subject takes the **bare infinitive**, and the
`"<player> <base form verb>"` rule written for the causative "have target player draw a card"
exists in fifteen deed modules already (draw, discard, mill, scry, surveil, amass, deal damages,
shuffle, discover, recruit, investigate, cast, play, …). Measured: draw, gain life, sacrifice,
discard and create-token wordings all parse off the single rule, with no deed module touched.

**Why "each" contributes no quantifier.** The word lexes as `CountSpecifier::All`, the same token
that makes "each player" exhaustive, but in this position it does not count a set of its own --
the two references already name the set, and "each" only says the deed happens once per member.
So the rule consumes it as the marker of the conjunction and the node that comes out carries no
count. Reading it as an `All` quantifier over a player noun would have made "you and target
opponent each draw" and "each player draws" the same tree, which they are not.

**What this does not reach.** "you and permanents you control have hexproof." (Sigarda, Heron's
Grace; ~5 abilities) names a player *and a set of objects* sharing one static ability. That needs
a reference that can hold both, which `SeveralPlayers` is not; it is left for a later iteration.
"you and another target player each draw a card." (Splinter, Aging Champion) still fails, on the
unrelated gap that "another target player" does not reduce to a player reference at all.

## D-213 · two trigger conditions printed as one ability are a `OneAmong` of occasions

"when this enchantment enters and whenever you expend 4, put a stash counter on it." (`And`, 44
of the group's 234 abilities, and the group's largest single family) prints two trigger
conditions in front of one effect. The tree held exactly one `TriggerCondition` per
`TriggeredAbility` and had no way to say "either of these".

**`TriggerConditionKind::OneAmong`, appended last.** The new variant holds
`object::OneAmong<TriggerCondition>` -- an existing node with an existing `NodeKind`, so this
change adds no node kind at all. `OneAmong` is right even though the text says "and": each
condition triggers the ability *by itself*, so what the two name together is a set of occasions,
one of which happens. That is the reading `OneAmong` already carries one level down, for the
event disjunction of "whenever this creature enters or attacks", which the deed rules build as
`OneAmong<PassiveDeed>` under a single trigger.

**Why whole conditions and not bare events.** Each half brings its own opening word ("when" /
"whenever" / "at the beginning of ..."), its own subject, and possibly its own "if" clause, so
the alternatives have to be full `TriggerCondition`s. The corpus mixes the openings freely --
"when ... and at the beginning of ...", "at the beginning of ... and whenever ..." -- and because
the single rule in `rules/triggered_condition.rs` is written over two *finished* trigger
conditions, every opening combines with every other without a rule of its own. That is the same
reason the "for the first time each turn" frequency clause is written over the finished condition.

**What the join does not carry.** Its own `condition` and `frequency` are `None`: an "if" clause
or a "for the first time each turn" written after the second condition belongs to that condition,
and the standalone "this ability triggers only once each turn." is hung on the finished *ability*
by `rules/triggered_ability.rs`, above this node -- measured working on "when ~ enters and
whenever you gain life, surveil 1. this ability triggers only once each turn." (MACH-1). The
helper flattens a left-hand side that is already a join, the way
`object/creature/one_among.rs` does for "or", so three conditions stay one list.

## D-214 · an "only ..." clause is a node, and conjoined activation restrictions are an `AllOf`

"{0}: untap enchanted creature. activate only during your turn and only once each turn."
(Nature's Chosen), "discard a card: draw a card. activate only as a sorcery and only once each
turn." (Thunderhead Gunner), "activate only if you control an enchantment and only as a sorcery."
(Starfield Mystic) -- about 25 abilities of the `And` group -- write two activation instructions
as one sentence. Each half already parsed on its own; only the join was missing.

**The obstacle was that a clause was not a node.** All four rules in
`rules/activation_restriction.rs` baked the `[activate, only]` token pair into themselves, so the
second conjunct, which is written without the verb, was unreachable. The file is now read in two
layers: each "only ..." wording reduces to a new `ParserNode::ActivationRestrictionClause`, and
two joining rules turn clauses into the finished instruction -- `[activate, <clause>]` for the
one-clause sentence and `[<restriction>, "and", <clause>]` for the conjunction. That is six rules
where the obvious alternative, one rule per ordered pair of the four wordings, is sixteen, and it
means a fifth wording ("only during combat", "only before combat", "only during your upkeep", all
still unparsed) is one rule rather than nine.

**`ActivationRestriction::All`, appended last, holds `object::AllOf<ActivationRestriction>`** --
an existing node with an existing `NodeKind`, so this adds no node kind, the way `D-213` added
none. `AllOf` and not `OneAmong`: the clauses are **conjunctive**, every one must hold at the
moment of activation. That is the opposite of the "and" `D-213` reads between two trigger
conditions, where either occasion fires the ability by itself -- the same English word joins a
conjunction of *requirements* here and a disjunction of *occasions* there, and the two nodes are
what keep them apart. The helper flattens a left-hand side that is already an `All`, so "only A
and only B and only C" stays one list; measured working on a three-clause sentence.

**The restriction's span now starts at its own "only", not at "activate".** The old rules merged
the verb's span into the restriction; the clause rules cannot, because a second clause has no verb
in front of it. Taking the span from "only" spans a clause written first and a clause written
second identically, which is the better invariant, and the activated ability's own span is
unchanged (it runs from the cost to the end of the restriction either way).

## D-215 · "in any combination of" is its own mana to add, carrying the set it draws from

"add two mana in any combination of colors." (Manamorphose, Chandra Hope's Beacon, Sage of the
Maze, Baxter Building and 25 more abilities -- about a quarter of the `In` group) and "add two
mana in any combination of {U}, {B}, and/or {R}." (Relic of Sauron and 8 more) had no rule.

**`ManaToAdd::InAnyCombination`, appended last, over a new `ManaToAddInAnyCombination` node**
holding the amount and a `colors::Colors`. One new `NodeKind`, appended last to `NodeKind`, so no
existing id moves.

**Why not `ManaToAddOfAnyColor`.** The two wordings do mean the same thing where they overlap --
each mana's color is chosen individually, which is exactly what that node's sibling
`ManaToAddOfAnyOneColor` is documented as *not* doing -- and the corpus never writes "add N mana
of any color" for N above one, so the overlap is total and reuse would have cost one rule and no
tree change. What decided against it is the restricted spelling: "in any combination of {R}
and/or {G}" is the same free per-mana choice drawn from two colors rather than five, and
`ManaToAddOfAnyColor` has nowhere to put that set. Reusing it would have left the restricted
wording to a node of its own later, and then the two halves of one construction would sit in two
unrelated nodes. Carrying the set from the start keeps them one node, and the unrestricted
spelling fills it with all five.

**The five colors are read off the words, not assumed.** "combination of" lexes as a single
`NumberOperation::CombinationOf` token and the bare plural "colors" as the same
`AmbiguousToken::Color` that "one mana of any color" and "all colors" are written with, so the
rule that names every color there is is the rule that saw the word naming them --
`rules/token/custom_tokens.rs` spells "all colors" the same way.

**What is left.** The mana-symbol spelling of the set still has no rule: "{R} and/or {G}" (7
abilities) and "{U}, {B}, and/or {R}" (1) need a color set built from `Token::ManaSymbol` joined
by `EnglishConjunction::AndOr`, which nothing builds today -- `custom_tokens.rs` builds `Colors`
from colour *words* and joins them with "and". Three more of that family are blocked behind
`Where` (**P-006**) regardless.

## D-216 · "<card> is in <zone>" is a condition of its own, beside the existential

"if this card is in your graveyard, you may pay {B}{B}{B}" (Ghastly Remains), "as long as this
card is in your graveyard, each human creature you control enters with an additional +1/+1
counter on it" (Dearly Departed), "this creature has haste as long as a warrior card is in your
graveyard" (Vengeful Firebrand) -- about 30 abilities, most of the `In` group's second family --
had no rule. The parse stopped on the preposition every time.

**`ConditionCardIsInZone { card, zone }`**, one new node, one new `NodeKind` appended last, and a
`Condition::CardIsInZone` variant appended last so no existing condition id moves. Two rules, one
per copula ("is" and the "'s" contraction), in `rules/conditional/card_is_in_zone.rs`.

**Why not `ConditionCardExists`.** That node reads the existential "there is <card>" and gets its
place from the zone *specifier* carried by the card reference itself, which is why "as long as
there are seven or more cards in your graveyard" needs no zone child. Folding this wording into it
would have been right for "a warrior card is in your graveyard", which really does mean "there is
a warrior card in your graveyard", and wrong for "this card is in your graveyard", which is 45 of
the 60 occurrences and whose existential paraphrase is not a sentence. The difference is what the
subject is: the existential asks whether anything in a zone answers a description, this asks where
a card the text already has in hand has got to. So the place is a `ZoneReference` child, and every
zone `rules/zone.rs` builds -- "your graveyard", "a graveyard", "that player's graveyard" -- is a
zone this condition reads, measured on the first two.

**No plural copula.** "are" is left out deliberately: the corpus writes this sentence about one
card every time, and a plural subject would need the reference's count to say how many of them
must be in the zone, which is exactly what the existential already does.

**What is left.** "if this card is in your opening hand, you may begin the game with it on the
battlefield." (18 abilities, the Leyline cycle) still fails, and now fails on `OpeningHand`:
"opening hand" lexes as `PlayerProperties::OpeningHand` and not as an `OwnableZone`, so "your
opening hand" is not a `ZoneReference` and cannot be one without saying that a hand at a
particular moment is a zone. The second half of those sentences has no rule either.

## D-217 · "<permanent> had <counters> on it" is a condition of its own, beside the present one

"when this creature dies, if it had a +1/+1 counter on it, draw a card", "whenever a creature you
control leaves the battlefield, if it had counters on it, put those counters on ~", "destroy
target creature. if that creature had a +1/+1 counter on it, create a 1/1 green snake creature
token." -- about 33 abilities, the `Have` group's largest family -- had no rule. The parse stopped
on "had" every time.

**`ConditionPermanentHadCounters { permanent, amount, counter }`**, one new node, one new
`Condition::PermanentHadCounters` variant appended last, and rules in
`rules/conditional/permanent_had_counters.rs`.

**Why not another tense on `ConditionPermanentHasCounters`.** Its own module says why and
`past_copula_id` in `rules/conditional.rs` already made the same call for the sibling state
condition: a condition node carries no tense, so reading "had" with the present rule would say the
permanent carries the counters *now*, when the whole point of this wording is that the permanent
has already left the battlefield and the answer comes from its last known information
[CR 608.2h]. The codebase already splits a condition on tense this way --
`ConditionEventOccured` sits beside `ConditionEventHappens` for exactly this reason -- so the past
reading is a sibling node, not a flag.

**The kind is a `ConditionCounterKind`, not a bare `terminal::Counter`.** "if it had counters on
it" is the most common spelling of the family (12 of the 33) and names no kind at all; the bare
plural lexes as the untensed `AmbiguousToken::Counter`, the token `rules/deed/remove_counters.rs`
reads for "remove a counter from", and not as a `terminal::Counter`. So the new node's kind child
is a two-variant enum -- `AnyCounter` / `NewCounter(counter)` -- the same shape
`deed::remove_counters::RemovableCounterKind` already carries, kept apart from it because that one
is about which counters an effect *takes off* a permanent. Two new `NodeKind`s go with it,
`ConditionCounterKind` and the `AnyCounter` leaf, both appended last.

**The present sibling keeps its bare counter.** Widening *its* `counter` child would change an
existing node's child type, which needs the user, and nothing in the corpus asks for it: every
present-tense wording of this condition names a kind ("whenever a creature has four or more fuse
counters on it", "as long as it has a +1/+1 counter on it"). The unnamed kind is a property of the
past idiom, not of the condition in general. If a present-tense "has counters on it" ever turns
up, that is the moment to file the migration.

**Two amounts the text does not write as a number.** "had counters on it" names no count and means
at least one, so the amount is an implicit `Number::OrMore` over a flat 1, spanned empty at the
counter word -- the convention every elided node in the grammar follows. "had no counters on it"
and "had no time counters on it" write the count as `EnglishNegation::No`, which is not a `Number`
anywhere in the grammar; rather than make it one globally -- a change that would reach every rule
reading a number -- the two negated shapes are their own rules here and read it as a flat zero.

## D-218 · "<player> had <event> this turn" is the causative frame of `EventOccured`

"landfall -- if you had a land enter the battlefield under your control this turn, draw three
cards instead", "activate only if you had a creature enter the battlefield under your control this
turn" (Zhalfirin Decoy), "this creature gets +2/+2 as long as you had another creature enter the
battlefield under your control this turn" (Saddled Rimestag) -- 21 abilities, the `Have` group's
second family -- had no rule, and the parse stopped on "had" or, one word further in, on "under".
Two things were missing and both are needed for any of them.

**1. The ETB deed now carries a controller.** "enter the battlefield under <player>'s control" had
no rule at all: `EntersTheBattlefield` held only the permanent, so even the plain trigger
"whenever a land enters the battlefield under your control" failed on the preposition. The deed
gains `controller: Option<ActivePlayerReference>`, exactly the child and exactly the name
`deed::move_card::MoveCard` already carries for "return it to the battlefield under your control",
and three rules in `rules/deed/etb.rs` fill it from the three spellings the corpus writes --
"<player>'s control", "your control", "their control". They are written over the finished
`DeedEtb` rather than inside each entry rule, so both "enters the battlefield" and the modern bare
"enters" take the clause for free; that is the shape `move_card.rs` established and the reason it
reads as one rule rather than one per entry spelling.

**2. `ConditionPlayerHadEventOccur { player, event, timeframe }`**, a new condition node, one new
`NodeKind` and one new `Condition` variant, both appended last, with a single rule in
`rules/conditional/player_had_event_occur.rs`.

**Why not a subject on `ConditionEventOccured`.** The event and the timeframe are literally the
two children that node already has, and the rule reads them the same way `event_occured.rs` does,
so every event the grammar builds is an event this frame takes. What is new is the subject, and it
is load-bearing: "their" in "under their control" is a `PlayerReference::Them` anaphor that points
back at the player the frame names and nowhere else, so a rule that consumed "an opponent had" and
dropped the opponent would leave the anaphor pointing at nothing. Adding the subject to
`ConditionEventOccured` instead would have been additive too, but it would give that node an
optional child none of its own wordings ("if a creature died this turn") ever name, and the repo
keeps sentence shapes in separate condition nodes -- `EventHappens` beside `EventOccured`,
`CardIsInZone` beside `CardExists` (D-216).

**One timeframe, same as the sibling.** `event_occured.rs` generates `BackwardDuration::ThisTurn`
alone and this does the same. "last turn" (Vedalken Heretic, one ability) is not a
`BackwardDuration` variant at all, so it is out of reach of both rules until the lexer has it.

**What is left.** "if an opponent had an artifact enter the battlefield under their control this
turn" still fails, and fails before the frame: **"an opponent" does not reduce to a player
reference at all** -- "an opponent draws a card." fails the same way on its own, measured. That is
the article, not this family; "target opponent" and "that player" both go through the new rule.
The ability-word prefix is the other blocker left on the landfall cards: "landfall -- if you had a
land enter ..." fails at the em dash while the same sentence without the prefix parses.

## D-219 · "put them back in any order" is a destination zone of its own and an order on the move

"look at the top three cards of your library, then put them back in any order." -- Ponder,
Sensei's Divining Top, Halimar Depths, Index, Soothsaying, Mirri's Guile and twenty-odd more, the
whole of the `Back` error group -- failed on "back", four characters into the second half of a
sentence whose first half already parsed. Two separate things were missing and the family needs
both.

**1. `ZoneReference::OriginZone`, the zone a move names with "back" and nothing else.** "put them
back" gives the move no destination phrase at all: the cards go to the zone the sentence before
took them out of. `Anywhere` is the wrong node for that -- it means "the text did not say", which
is what the *source* of a bare "put it into your hand" is, and "back" is the text saying it. So
this is a new zone reference, appended last so that no existing zone reference id moves, with a
new `NodeKind::ZoneReferenceOriginZone` appended last for the same reason. It is written only
where the text writes "back" with no following preposition; "put one of those cards back on top of
your library" says the destination twice, and there "back" is dropped as the adverb it is, since
`PositionInZone` already carries everything it would add.

**2. `MoveCard.order: Option<terminal::Order>`.** "in any order" is a property of the move, not of
the destination: it says how the several cards one move takes are arranged in the ordered zone
they land in, and the same phrase is written on moves that do name their destination ("put the
rest on the bottom of your library in any order", 84 abilities in the corpus). `terminal::Order`
already lexes both "any order" and "a random order" and already implements `Node`, so the child is
that token, the way `MoveCard` already stores a `CardState`-derived status. `None` is "the text
did not say", which for a single moved card is the only thing it can be.

The child is pushed **after** `counters` in `children()` and written last in `display`, so no
existing child's position moves -- `counters` was already variadic, so a consumer walking the list
already had to cope with a varying length. `MAX_MOVED_COUNTER_KINDS` therefore drops from
`MAX_CHILDREN_PER_NODE - 6` to `- 7`, i.e. from six kinds to five: the const is derived from the
number of fixed participants and a seventh participant costs one slot. Nothing in the corpus comes
near it -- the most counter kinds any single move names is two ("with a hexproof counter and an
indestructible counter on it"), so five is a type-level ceiling rather than a limit a card reaches.

**Three rules, all in `rules/deed/move_card.rs`.** "put `<active card>` back" builds the move with
`OriginZone` as its destination; "put `<active card>` back `<preposition>` `<zone>`" is the third
member of the `put_rules` family, generated over the same three prepositions as its two siblings;
and "`<active move card deed>` in `<order>`" is written over the *finished* deed, the way the
status, the counters and the until clauses already are, so that every spelling of a move takes the
phrase for free and the 84 "on the bottom of your library in any order" abilities get it the moment
their own front halves parse. Two rules there rather than one, because the id a rule is keyed on is
the id of the value in the token.

**What is left.** The third-person spelling "that player ... puts them back in any order"
(Tahngarth's Glare) still fails: every "put" rule in the file is keyed on `Tense::BaseForm` and
the third-person-singular form of the deed has no rule anywhere, which is a separate gap from this
one. "put one back and the rest into that player's graveyard" (Portent-likes) is the conjunction
of two moves sharing one verb, also out of scope here.

## D-220 · "the rest" is a card anaphor of its own, beside `PreviouslyMentionned`

"put the rest on the bottom of your library in any order." is written in about 170 failing
abilities as a self-contained sentence and in about 110 more as the second half of a conjunction,
and "the rest" had no rule anywhere: the parse stopped on it four characters in. The lexer hands
it over as one token, `Token::Number(Number::TheRest)`, which no rule in the grammar read.

**A new `Card::TheRest(TheRest)` variant**, appended last so that no existing variant moves, with
a new `NodeKind::TheRest` appended last for the same reason, and two rules in
`rules/object/card.rs` beside the "that card"/"those cards" demonstratives -- active and passive,
the same two readings those get, because the clause around the anaphor decides whether the cards
are being acted on or only described.

**Why not `PreviouslyMentionned`.** The two anaphors point at different things. "those cards" is
the whole antecedent; "the rest" is the antecedent *minus* the part the clause before it already
took ("put all goblin cards revealed this way into your hand **and the rest** on the bottom of
your library"). Reducing it to `PreviouslyMentionned` would say the whole set goes to the bottom
of the library, which is the opposite of what the card does, and a reader of the tree would have
no way to recover the difference. It carries no children for the reason that one does not: both
the set and the part already taken are written by the sentences around it.

**On the token family.** `Number::TheRest` living under `Number` is a statement about how the
lexer groups the words, not about the tree: no rule reads it as a count and no card writes it as
one. "for the rest of the game" is a single `ForwardDuration::Forever` token, so the phrase that
*does* follow "the rest" with something never reaches these rules; "the rest of the revealed
cards" (12 abilities) does reach them and still fails, on the "of", which is a partitive this does
not claim to read.

**What this unblocks and what it does not.** The standalone sentence parses now -- "put the rest on
the bottom of your library in any order.", "put the rest into your graveyard." -- which is the
third sentence of every look-at-N-and-keep-one card. The conjunction form, "put all goblin cards
revealed this way into your hand **and** the rest on the bottom of your library in any order."
(Goblin Ringleader, Mulch, Enshrined Memories, ~110 abilities), still fails at the preposition
after "the rest": two destinations sharing one verb is a deed-level conjunction and a separate
rule from this one.

## D-221 · A move whose verb is written once for both halves is two moves, the second verbless

"put all goblin cards revealed this way into your hand and the rest on the bottom of your library
in any order." (Goblin Ringleader, Mulch, Beast Hunt, Enshrined Memories, Vigean Intuition, Stock
Up, Strategic Planning, ~160 failing abilities) is English gapping: one verb, two objects, two
destinations. The first half already built a finished `DeedMoveCardActive`; the second half --
`<card> <preposition> <zone>` with no verb at all -- had no rule, and the parse stopped at the
preposition after "the rest".

**One rule, generated over the same three destination prepositions as its three siblings in
`rules/deed/move_card.rs`: "`<active card>` `<preposition>` `<zone>`" is an active move card
deed.** The conjunction itself needs nothing new -- it is the imperative list's "and", which
already joins two imperatives -- and the "in any order" tail, the status word, the counters and the
"under `<player>`'s control" clause all apply to the second half for free, because every one of
them is written over the finished deed rather than over a spelling of it.

**Why the second half is a complete move and not a fragment.** `MoveCard` records no verb: the deed
is the move, and the word that asked for it ("put", "return", "exile ... into") is not a child of
the node. So the gapped conjunct has everything a move needs -- the cards and the destination -- and
takes `from: Anywhere`, the zone reference that already means "the text did not say", for the
reason the "put `<card>` `<preposition>` `<zone>`" rule above it does.

**What it loosens, deliberately.** The grammar now accepts a verbless move as a standalone deed, so
a hypothetical ability reading "the rest into your graveyard." would parse. No card writes that --
the construction only ever appears as the second conjunct -- and the alternatives all cost more
than the looseness is worth: swallowing the "and" into the rule makes the conjunction unjoinable by
the imperative list, and a dedicated "shared verb" node in the style of
`rules/deed/active_shared_subject.rs` would need the order, status and counter tails written a
second time over it. The extra derivations this rule adds inside a longer sentence are inner
ambiguities, which the Earley table dedupes; only two completions of the *whole* ability are an
error, and a verbless move cannot give a second one of those.

## D-222 · "one of them" is a partitive node, the complement of `TheRest`

"look at the top three cards of your library. put **one of them** into your hand and the rest into
your graveyard." (Strategic Planning, Commune with Evil, Discerning Taste, Stock Up, Glimpse the
Cosmos, Experimental Augury, Worldly Counsel, Jar of Eyeballs, +many) is the other half of the
look-at-N-and-keep-some family D-220 and D-221 opened up, and it had no rule at all: 219 failing
abilities write "`<number>` of them" or "`<number>` of those cards", and the parse stopped on the
"of" every time.

**A new `SomeOf<T>` node under `object/`, beside `AllOf<T>` and `OneAmong<T>`**, holding the two
things the partitive says: `amount`, a whole `Number`, and `objects`, a boxed reference to the set
the count is taken out of. A new `Card::SomeOf(SomeOf<Self>)` variant appended last, a new
`NodeKind::SomeOf` appended last, and two rules in `rules/object/card.rs` beside the "the rest"
rules -- active and passive, the same two readings that family gets, because the clause around the
partitive is what decides whether the cards are acted on or only described.

**Why a number and not a literal.** "one of them", "two of those cards", "up to two of them" and
"any number of them" are one construction read with four numbers, and `Number` already holds all
four (`Flat`, `UpTo`, `AnyNumber`). So the rule is keyed on `ParserNode::Number` and the three
rarer spellings come along with the common one rather than needing a rule each.

**Why not `OneAmong`.** That node is a *disjunction of references* -- "target creature or target
land", one of two things named -- where this is a single reference with a count read off a set.
Reducing "one of them" to it would say the sentence named several candidate references, which it
did not.

**Generic over the child, which is what makes it reusable.** `SomeOf<T: Node>` boxes its child the
way `AllOf<T>`/`OneAmong<T>` parameterise theirs, so the permanent, creature and land families can
take "one of them" later with no new node -- only `Card` has the variant today because only the
card family writes the partitive in the corpus.

**First node in the tree built with `#[derive(Node)]` on a struct.** The derive's struct path was
documented as supported but untested; it is tested now, generics, `Box<T>` child, per-field
`#[node(label = ...)]` and both feature configurations. One thing to know for the next one: the
derive writes the colon after a label itself, so a `label` must *not* end in one -- "some of:"
prints as "some of::".

## D-223 · A plural subject takes an articleless land type and a plural possessive

"all mountains are plains." (Glaciers), "nonbasic lands are islands." (Harbinger of the Seas, Blood
Moon, Magus of the Moon, Zhao the Moon Slayer), "lands you control are plains." (Celestial Dawn)
all failed at the dot: `rules/object_mods/object_set_land_type.rs` generates its type phrase behind
an article, one rule per type and per article, and a plural subject takes a plural complement which
English writes bare. The article is not optional punctuation there, it is absent.

**Two mechanical generalisations of that file, no new node.** The type phrase is generated a third
way, over `LandSubtype::all()` with no article at all -- the lexer already folds the plural into
the singular token, so "islands" and "island" are one `LandSubtype` and the modification is the
same `Replacing` one. And the two "in addition to its other (land) types" tails are generated over
both possessives rather than only `Its`, because the possessive agrees with the subject and says
nothing of its own: "all lands are islands in addition to **their** other types." (Stormtide
Leviathan, Swampbenders, Dune Chanter, 37 abilities write the plural spelling of that phrase).

**The looseness, as in D-221.** A bare type now reduces to the modification, so the grammar accepts
"enchanted land is swamp." No card writes that, the extra derivations it adds are inner ones the
Earley table dedupes, and the alternative -- a plurality flag threaded from the subject down to the
complement -- would buy agreement checking the parser does nothing else with.

## D-224 · "the other" is the one-card anaphor, beside `TheRest`

"look at the top two cards of your library. put one of them into your hand and **the other** on the
bottom of your library." (Sleight of Hand, Teferi Temporal Archmage, A Little Chat), "exile one of
them and put **the other** into your hand." (Ashiok Wicked Manipulator), "put one of them into your
hand and **the other** into your graveyard." (Tower Geist, Talas Lookout, Sibsig Appraiser, Ral's
Outburst, Waker of Waves, Marchesa Dealer of Death, Akal Pakal) is the last piece of the
look-at-N-and-keep-some family D-220 to D-222 opened up: the partitive and the two-destination
conjunction both parse now, and 63 abilities stop dead on the bare "other". It lexes as
`EnglishArticle(The)` + `EnglishDeterminer(Other)` with no noun after it, and no rule reads that
pair.

**A new `TheOther` node under `object/`, beside `TheRest`**, and a `Card::TheOther` variant and a
`NodeKind::TheOther` appended last, with two rules in `rules/object/card.rs` beside
`the_rest_rules` and `partitive_rules` -- active and passive, the same two readings that family
gets, because the clause around the anaphor is what decides whether the card is acted on or only
described.

**Why not reduce it to `TheRest`.** The two anaphors answer the same question -- what is left of the
set the clause before took part of -- and differ on the count: "the rest" is however many are left,
"the other" says exactly one is. That is a fact about the sentence, the corpus never writes "and
the other" where more than two objects are in play, and it is exactly the kind of thing `TheRest`
exists for in the first place (D-220 split it off `PreviouslyMentionned` because collapsing two
anaphors loses what a reader cannot recover). Carrying nothing is right for the same reason it is
right on `TheRest`: the set and the part already taken are written by the sentences around it.

**Only the bare anaphor.** "the other card" (The Mimeoplasm), "the other cards" (Emergent
Ultimatum), "the other pile" (Bend or Break), "the other result" (the Endeavor cycle) and "the
other player" are a determiner modifying a noun that says what the set held, which is the
quantifier rules' job, not this one. Five cards parse end to end on the bare form alone (Sleight of
Hand, Ashiok Wicked Manipulator, Tower Geist, Dark Bargain, Talas Lookout), so the noun-ful forms
can wait for whoever needs them.

## D-225 · "<card> from among <cards>" is a selection described out of a set

"look at the top four cards of your library. you may reveal **a creature card from among them** and
put it into your hand. put the rest on the bottom of your library in any order." (Foul Emissary,
Glint-Nest Crane, Commune with Nature, Courageous Outrider, Harald King of Skemfar, Trail of Crumbs,
Beastrider Vanguard, Skalla Wolf, +90 abilities write that exact frame) and "put **all land cards
from among them** onto the battlefield and the rest into your hand." (Nissa Nature's Artisan,
Genesis Ultimatum, Muxus, Animist's Awakening, Marina Vendrell, Torsten) are the bulk of the `Among`
group, ~144 of its 188 abilities. Everything around the phrase already parses -- "a creature card"
is an active card on its own, the deeds take it, the "put the rest ..." tail came in with D-220 --
so what was missing was the four tokens in the middle.

**A new `FromAmong<T>` node under `object/`, beside `SomeOf<T>`**, holding `selected` and `among`,
both boxed references, with a `Card::FromAmong` variant and a `NodeKind::FromAmong` appended last
and two rules in `rules/object/card.rs` -- active and passive, the same pair the rest of that file's
anaphor and partitive rules get.

**Why a node rather than a card specifier.** `CardSpecifier` is the other candidate and it is the
wrong shape twice over: the set is a whole card reference, so a specifier would have to hold one and
`SpecifiedCard` sits *inside* `CardReference`, which is a layout cycle in the type it would have to
be written as; and "from among them" does not describe the card, it names where the choice was made
from, which is a relation between two references and not a property of one.

**Why not `SomeOf`.** The two phrases are the same relation read two ways -- "one of them" counts
the selection off the set, "a creature card from among them" describes it out of the set -- and
`SomeOf::amount` is a `Number`, which a description is not. Keeping them apart is what lets a reader
of the tree tell which the sentence wrote.

**Both halves are whole references, which is what makes one rule enough.** The quantifier on the
selection rides inside it, so "a creature card", "all land cards", "any number of artifact cards
with mana value x or less" and "any number of creature and/or land cards" are this one rule; and the
set is an anaphor in nearly every card ("them", "those cards") but written out in a few ("cards
exiled with ~"), so the rule assumes neither.

**What it does not cover**, left for whoever needs it: "you may cast an instant or sorcery spell
**from among them** without paying its mana cost." (Mindclaw Shaman, Etali, Apex of Power, Rona,
~30 abilities) selects a *spell* out of a card set, so it wants a `Spell::FromAmong` whose two
halves are different families; and "remove two +1/+1 counters **from among artifacts you control**"
(Novijen Sages, Iron Spider, Ooze Flux, Galloping Lizrog) and "add one mana of any color **among**
legendary permanents you control" (Plaza of Heroes, The Grey Havens) are different constructions
that happen to share the word.

## D-226 · A forbidden deed can name the narrower deed it lets through

"this creature can't be blocked **except by** creatures with flying." (Treetop Scout, Silhana
Ledgewalker, Orchard Spirit, Spire Tracer, Noggle Bandit), "... **except by** walls." (Invisibility,
Evil Eye of Orms-by-Gore, Elven Riders), "slivers can't be blocked **except by** slivers."
(Shifting Sliver), "... **except by** three or more creatures." (Rampaging Ceratops, Pathrazer of
Ulamog) is 52 failing abilities and the whole of the "except by" half of the `Except` group. "can't
be blocked by <creatures>" has had a rule since D-117's family went in; "except by" had none.

**A third child on `DeedCantHappenEffect`, `exception: Option<Box<ActiveFormDeed>>`, appended last,
and one rule generated per forbidding auxiliary** in
`rules/continuous_effect_kind/modify_rules_effects/deed_cant_happen.rs`. The ban is
`BecomesBlocked` with no blocker named and the exception is the same `BecomesBlocked` with the
blocker filled in.

**Why not the existing "by <passive creature>" rule with another preposition.** That one records a
ban on being blocked *by* the creatures it names. "except by" bans being blocked by everything *but*
them. Reusing the node would store the exact opposite of what the card says, which is the one thing
worse than not parsing it.

**Why the exception is a whole deed.** It is what the English names: a second, narrower version of
the same deed that *is* allowed. A participant slot on `BecomesBlocked` would have made the
exception specific to blocking, and the node it hangs off is the general "this deed does not happen"
effect -- the family already holds `Attack`, `Blocks`, `Untap`, `BecomesTheTarget` and more, and any
of them can be written with an exception later with no further change.

**Read in one go rather than as a tail over a finished `DeedCantHappen`.** The module reads every
clause whole because the auxiliary sits between subject and verb (D-117), and here there is a second
reason: a tail rule would receive an opaque `Deed` and have to reach inside it to build the narrowed
version, so a deed it did not recognise would have to return `Err` -- and an `Err` from a reduction
fails the whole card, not just that derivation.

**Not covered**, and left deliberately: "except it's a 1/1" and its relatives (47 abilities, the
token-copy family), "except for creatures you control with flying" (a set exclusion on a damage
target, not a ban), "except during its controller's turn" (a cost increase), and "target creature
can't be blocked this turn except by walls." (Joven's Tools), where a duration sits between the verb
and the exception.

## D-227 · `FromAmong` takes its two halves from two families

"you may cast **spells from among those cards**" (Narset Enlightened Master, Silent-Blade Oni,
Mindleech Mass, Apex of Power), "you may cast **an instant or sorcery spell from among them**
without paying its mana cost." (Mindclaw Shaman, Etali Primal Storm, Summons of Saruman,
Bequeathal), "you may cast **spells from among cards exiled with ~**." (Rona Disciple of Gix,
Shell of the Last Kappa, Hedonist's Trove, Party Thrasher, Kaho Minamo Historian) is the other half
of D-225's phrase: the same "from among", with the selection a *spell* rather than a card. It was
30 failing abilities and the whole remainder of the `Among` group beside the counter wording and
the mana wording, which share the word and nothing else.

**A second type parameter on `FromAmong`, defaulting to the first**, plus
`Spell::FromAmong(FromAmong<Self, Card<Q>>)` appended last, and two rules -- one per voice -- in
`rules/object/spell.rs`, written beside the card rules they mirror.

**Why two parameters and not a lift.** The two halves really are different families here. What is
picked is a spell, because the clause around it casts it; the set it comes out of is a pile of
cards, which is what the text says ("those cards", "cards exiled with ~") and what the game rules
mean -- only the one card picked out of the pile ever becomes a spell. Lifting the set into a spell
reference to keep `FromAmong<Self>` would have recorded a pile of spells on the stack, which is not
a thing the card describes. The parameter defaults to `T`, so every same-family use -- `Card`'s own
`FromAmong<Self>` -- still spells itself exactly as before and no existing node's shape moves.

**Why the voice of the set follows the voice of the selection.** `FromAmong<Self, Card<Q>>` ties
the set's quantifier family to the spell's, so the active rule reads an active card set and the
passive rule a passive one. That is not a claim that the set is acted upon: the active/passive
split runs through every reference family in this tree and the anaphors that write this set
("them", "those cards") reduce in both voices, so one rule per voice covers the corpus. Decoupling
the two would mean a third parameter for no wording the corpus writes.

**What this leaves**, measured after the change: "cards **exiled with** ~" (Rona Disciple of Gix,
Shell of the Last Kappa, Kaho Minamo Historian) and "cards **you own** exiled with this creature"
(Boiling Rock Rioter) now fail inside the set, on a card specifier with no rule, not on the phrase;
"you may cast spells from among those cards **for as long as** they remain exiled" (Shadow of the
Enemy) fails on the duration; Apex of Power and Chiss-Goria on their second ability. The `Among`
group's two unrelated remainders are untouched: "remove two +1/+1 counters **from among** artifacts
you control" (Ooze Flux, Galloping Lizrog, Novijen Sages) and "a +1/+1 counter **among** other
creatures you control" (Ascendant Acolyte).

## D-228 · "<participle> with <object>" is the specifier for a pile an object keeps

"you may cast spells from among **cards exiled with this artifact**" (Forger's Foundry, Idol of
Endurance, Serpent's Soul-Jar, Rod of Absorption), "return **a card exiled with this creature** to
its owner's hand" (Bane Alley Broker, Jester's Scepter, Currency Converter, Endless Horizons),
"this creature has all activated abilities of **all creature cards exiled with it**" (Dark
Impostor, Myr Welder, Patchwork Crawler, Hazel's Brewmaster), "put **a card exiled with this saga**
into its owner's hand" (Roads Go Ever Ever On, King Narfi's Betrayal) is 165 failing abilities, 54
of which stop exactly on the "with".

Magic templates "exiled with `<object>`" for the cards a particular permanent's ability exiled and
which that permanent goes on tracking. **A new node `AffectedByDeedWith { deed, source }`**, a
`CardSpecifier::AffectedWith` variant appended last, and **one rule per participle** in
`rules/object_specifiers/affected_with_specifiers.rs`, generated over the same `deed_tokens()` list
the "this way" specifiers and the prefix anaphor already share (D-180).

**Why a second node and not an optional object on `AffectedByDeed`.** The two point at different
things. "cards exiled this way" points back inside the ability being read, at one clause of it;
"cards exiled with this artifact" points at a pile that outlives that ability and that *any* of
the named object's abilities may have filled. An `Option` on one node would have let a reader of
the tree read the second as a decorated first, and nothing in the tree would say they are not the
same relation.

**Why only the card family gets the lift.** Every wording in the corpus is on "card" or on a card
kind -- "cards", "creature cards", "land cards", "all cards" -- which is what the phrase is for:
what an object tracks is a pile of cards in exile, not permanents on the battlefield. The "this
way" specifiers lift into six families because six families are written with them; here a seventh
lift would be a rule no text can reach.

**Why the source is pinned to the active quantifier family.** `CardSpecifier` carries no quantifier
parameter, so the object inside it has to name one family, and `ObjectController` -- "`<permanent>`'s
controller", also a described object -- already pins the same way. Every wording the corpus writes
here is a self-reference ("this artifact", "this creature", "this enchantment", "this saga", "this
land", "this vehicle", "this equipment", "~", "it") and the active family is the one all of them
reduce into; "~" has no passive rule at all, so pinning passive would have dropped the thirteen
cards that write their own name.

**What this leaves**, measured after the change: the noun phrase now parses everywhere and what
fails is the clause around it -- "**put** a card exiled with ~ **into** its owner's hand" (Roads Go
Ever Ever On, Currency Converter) dies on "put `<quantified card>` into `<zone>`", which has no rule
with or without the specifier; "cards you own exiled with this creature" (Boiling Rock Rioter,
Intrepid Paleontologist) on the "you own" specifier; "all activated abilities of all cards exiled
with it" (Myr Welder, Dark Impostor) on the ability-granting clause; "cards exiled with cards named
~" (Volatile Chimera, Caller of the Untamed) on the named-card specifier. "exiled with an egg
counter on it" is a different "with" -- a counter, not a doer -- and no rule here can reach it.

## D-229 · "'s" is the fifth characteristic-setting copula

"create a token that's a copy of it, **except it's a 4/4 black zombie**" (The Scarab God, Lazotep
Quarry, Hour of Eternity), "**except it's a 1/1 green frog**" (Croaking Counterpart), "**except
it's a 1/1 soldier creature in addition to its other types**" (Urza, Prince of Kroog), "**except
it's an artifact in addition to its other types**" (Molten Duplication, Saheeli Rai, Feldon of the
Third Path, Tawnos, Solemn Survivor) is the single most common exception wording in the corpus, and
every one of them failed on the apostrophe.

Measured before the change: "it **is** a 4/4 black zombie.", "it **is** a zombie in addition to its
other types." and "it **is** an artifact in addition to its other types." all parse, and the same
three written "it**'s**" all fail. The gap is not the complement -- `ObjectSetTypeLine`,
`ObjectSetCreatureType` and `ObjectSetCardType` already read every one of them -- it is that the
contracted copula is not a verb token. The lexer cannot tell the contracted "is" from the
possessive, so both lex as `AmbiguousToken::ApostropheS`, and the grammar is the only place they
can be told apart.

**So `characteristic_setting_verbs()` returns five tokens, not four**: "is", "are", "becomes",
"become" and the contraction. Every rule generated over that list -- the colors, land type,
creature type, card type, chosen characteristic and type line sentences, and the same six as
conjunct clauses in `object_mod_clauses.rs` -- gains the contracted form with no second spelling,
which is the whole reason the list exists (D-180's rule: the vocabulary is written once).

**Why the reduction patterns had to be widened at the same time.** Each of those rules matched its
verb slot as `ParserNode::LexerToken(Token::EnglishVerb(_))`, and the id side pins the one token
the rule was built for. Adding a token of a different family to the list would have keyed twelve
rules on an `ApostropheS` whose reduction then fell through to the `_ => Err(...)` arm -- and an
`Err` fails the whole card, not just that derivation. Every one of those slots is now matched as a
bare `_`: the rule's own id already says which of the five it was built for, so the reduction has
nothing left to discriminate. `creature_has_base_p_t.rs`'s verb list is a different one ("has"
/"have") and is untouched.

**What this does not reach.** "it's 1/1." is still unparsed, and so is "this creature is 1/1." -- a
bare power and toughness with no type after it is a complement no rule reads, with the copula
spelled out or contracted, so it is not this change's business. "it isn't legendary" and "it's not
legendary" are likewise untouched: a supertype is not one of the six characteristics these rules
set, and "enchanted permanent is legendary." (In Bolas's Clutches) and "enchanted land is snow."
(Glittering Frost) fail in the `Dot` group for the same missing modification.

## D-230 · A created copy carries the exception the text writes after it

"create a token that's a copy of target creature, **except it's a 1/1 green frog**." (Croaking
Counterpart), "create a token that's a copy of target creature you control, **except it has
haste**." (Kiki-Jiki Mirror Breaker, Electroduplicate, Chandra Flameshaper), "create a token that's
a copy of target artifact or creature you control, **except it's an artifact in addition to its
other types**." (Molten Duplication, Saheeli Rai) is 60 of the `Except` group's 81 abilities, and
the front half of every one of them already parsed: `CopiedPermanentToken` had nowhere to put the
clause, so the parse ran to the comma and stopped.

[CR 707.9] is what the clause is: the effect that creates the copy may state an exception, and that
exception is a characteristic the copy takes from the effect rather than from the object it copies.
So **`CopiedPermanentToken` gains an `exceptions` child**, and the two rules that read the clause
live in `rules/token/created_token_kind.rs`, next to the copy they modify -- one with the comma the
usual wording writes and one without, which Jace, Mirror Mage and Faerie Artisans leave out.

**Why the exception is a `ContinuousEffectKind`.** The clause is a whole sentence with a subject of
its own -- "it", "the token", "the copy" -- and that sentence is exactly what the rest of the tree
already reduces: "it's a 4/4 black zombie" is an `ObjectModsEffect`, "it has haste" is a
`CardGainsAbilitiesEffect`, "it enters with an additional +1/+1 counter on it" is a replacement
effect. Pinning any one of those would have fitted one wording and missed the others;
`ContinuousEffectKind` is the family all three are variants of, so each new modification rule
written anywhere else lands in the exception slot for free. Littjara Mirrorlake's "except it enters
with an additional +1/+1 counter on it" parses today without a line written for it, which is the
test of that choice.

**Why the rule repeats the copy phrase instead of reading the finished token kind.** The tempting
shape is "`<token kind>`, except `<exception>`" over the whole description. But only a copy can
carry an exception: the other three `CreatedTokenKind` variants spell their characteristics out, so
three quarters of what that rule matched would have had nothing to do and would have had to say so
by returning `Err` -- which fails the card. Repeating the seven token prefix costs two rules and
keeps every reduction total. "tapped" still reaches the new form for nothing, because it wraps a
whole description and the exception-bearing copy is one: "create a tapped token that's a copy of
target creature, except it has haste." parses.

**What this leaves**, measured after the change: the clause now parses and what fails is the
exception's own sentence. "except it isn't legendary" and "except it's not legendary" (Tempestra,
Ratadrabik of Urborg, Jace Mirror Mage, Multiversal Recruitment, Quantum Misalignment, Impostor
Syndrome) fail on the supertype modification D-229 does not reach; "except the token is 1/1"
(Endless Evil) and "except the copy isn't legendary" (Storm of Saruman, Iron Man) on those two
subjects, where "it" reduces and "the token" does not; "except it's 1/1 and it's a nightmare in
addition to its other types" (Nightmare Shepherd, Kinzu of the Bleak Coven) on the second conjunct,
since only one exception fits (see `P-014`); and "create a token that's a copy of **that card**"
(Hashaton, Séance, Feldon of the Third Path, Dino DNA) fails before the clause is reached, because
a card reference is not a `PermanentActive` and the copy rule reads a permanent.

## D-231 · A supertype is the fifth characteristic an object can be set to, and the only one written negated

"enchanted permanent is legendary." (In Bolas's Clutches), "enchanted land is snow." (Glittering
Frost), "create a token that's a copy of equipped creature, except it isn't legendary." (Impostor
Syndrome, Multiversal Incursion, Multiversal Recruitment, Quantum Misalignment, Osgood, Tempestra,
Yenna) and "~ isn't legendary if it's a token." (Aeve, Progenitor Ooze) are one sentence with one
missing complement. `ObjectMod` carried colors, a land type, a creature type, a card type, a whole
type line and a chosen characteristic; a supertype was none of those, so the parse ran to the end
of the ability and stopped on the `Dot`, or -- after `D-230` gave the copy exception somewhere to
go -- stopped on the `BeNot` the clause opens with.

A supertype is a row of the type line [CR 205.4] and setting it is the same layer-4 continuous
effect [CR 613.1d] the four type changes record, so **`ObjectMod` gains a `SetSupertype`
variant**, appended last, over a new `ObjectSetSupertype` node. It is not a reading of one of its
four siblings: `ObjectSetCardType` holds a `CardType` and `ObjectSetCreatureType` a creature
subtype, so a supertype has nowhere to go in either, and `ObjectSetTypeLine` carries a whole
`TypeLine`, which would read "enchanted permanent is legendary." as a line whose card-type row is
empty -- that is, as a permanent that stops being a permanent.

**The variants are polarity, not the siblings' replacing/adding pair.** No card writes a supertype
as replacing the object's other supertypes -- "is legendary" adds Legendary to whatever the object
has -- so a `Replacing` variant would have nothing to mean. What the corpus does write, and writes
more often than the positive, is the removal: a copy would otherwise have the supertype of the
thing it copies [CR 707.9], which is why every one of those cards spends a clause saying it does
not. So `Having` and `NotHaving`, and a node that could only record the first would read Helm of
the Host as In Bolas's Clutches.

**English writes that negation in two places and the parser sees two shapes.** "it's **not**
legendary" puts it on the complement, where it lexes as `EnglishNegation::Not` ahead of the
supertype, so the complement rules read it and the sentence rule that takes a plain copula gets it
for free. "it **isn't** legendary" puts it on the verb, where "isn't" and "aren't" lex as a single
`EnglishVerb::BeNot` token and leave the complement positive -- so the sentence rule for those two
negates the complement itself, with `ObjectSetSupertype::negated()`. That method is idempotent for
the reason `in_addition_to_other_types` is: a reduction that can fail fails the whole card, and no
sentence writes "isn't not legendary". The past forms "wasn't" and "weren't" are the same token in
`SimplePast` and are deliberately left out; they belong to the conditions that ask what happened to
an object ("if it wasn't kicked"), not to a characteristic set in the present.

The positive sentence needed no verb work at all: it is generated over
`characteristic_setting_verbs()`, so "is", "are", "becomes", "become" and the contraction `D-229`
added all come with it, and the same complement is registered as a conjunct in
`object_mod_clauses.rs` so that "except it isn't legendary and is a Mutant in addition to its other
types." (The Cloning of Shredder) coordinates with every other family's clause.

**What this does not reach**, measured after the change: "except **the token** isn't legendary."
(Helm of the Host, Miirym) and "except **the copy** isn't legendary." (Storm of Saruman, The Clone
Saga) still fail, because only "it" reduces to the object reference the exception slot reads --
that is the anaphor gap the handover named second, and it is in `rules/object/`, not here. "except
it's not legendary **and it's a 4/4 Hero in addition to its other types**" (Ember Island
Production, Shaun Father of Synths) still fails on its second half, which repeats the subject and
so is a second exception rather than a second clause (`P-014`), and on "a 4/4 Hero in addition to
its other types", a type line with a power and toughness that `object_set_type_line.rs` does not
read with the additive tail. "as long as equipped creature is legendary, ..." is a *condition*, not
a modification, and it is not this family's business: "as long as equipped creature is black, ..."
fails identically today.

## D-232 · "that token", "those tokens" and "the token" are the anaphor, not a kind of permanent

"create a token that's a copy of that creature. **that token** gains haste." (Flameshadow
Conjuring, Molten Echoes, Chrome Dome, Splinter Twin, Kiki-Jiki), "**those tokens** gain haste."
(Kindred Charge), "put two +1/+1 counters on **that token**" (Outlaw Stitcher), "**the token**
enters with x +1/+1 counters on it" (Printlifter Ooze), "except **the token** isn't legendary."
(Helm of the Host, Miirym): the noun the sentence before it just created had no rule at all, in
any of its three determiners, which is why the `Token` error group is a list of cards whose *first*
sentence parses and whose second dies on the subject.

"token" lexes as `terminal::Supertype`, the same token the supertype of that name uses, and the
plural folds into the singular, so the whole family is one noun behind three determiners. Each
pair reduces to `Permanent::PreviouslyMentionned`, which is what "it", "them", "they", "that
permanent" and "those permanents" already reduce to, and the rules sit beside theirs in
`rules/object/permanent.rs`.

**Why the anaphor and not a permanent kind.** A token is a permanent whose own characteristics the
text spells out, so "a token you control" and "each other token you control" are a *described* set
and belong to the quantifier rules, where "token" narrows the description. "That token" describes
nothing: it points back at the thing the sentence before it created, and the count, the colors and
the type line all live on that antecedent. Reading it as a description would have had to invent a
permanent whose only specifier is "is a token", which is true of the antecedent and says nothing
about which one is meant. So the three determiners build the anaphor and the counted wordings are
left alone -- the same split `rules/object/permanent.rs` already makes between "target permanent"
and "that permanent".

**Why the definite article joins the two demonstratives.** English picks between "that token" and
"the token" by how far back the antecedent is and nothing else, and the corpus writes both for the
same effect: Helm of the Host writes "except the token isn't legendary. that token gains haste." in
one breath. A demonstrative also says no more about how many than the article does, which is the
reason `those_anaphor_rules` gives for reading "those permanents" as "that permanent".

What this does not reach: "create five of **those tokens** instead" (Throne of Empires) and "create
three of those tokens." (Swarming Goblins) still fail, on the `SomeOf`-shaped count in front of the
anaphor rather than on the anaphor; and "that token gains haste until end of turn **and attacks
this combat if able**." (Legion Warboss, Howlsquad Heavy) now fails on the attack requirement,
which is where that group goes next.

## D-233 · A copula with a bare power and toughness sets the base power and toughness

"except it's 1/1." (Nightmare Shepherd, Soul Separator, Coiling Rebirth, Haunting Imitation),
"except the token is 1/1." (Endless Evil), "except it's 1/1 and has toxic 1." (Kinzu of the Bleak
Coven) and the plain "this creature is 1/1." all failed on the same missing complement: a power and
toughness written after a copula with no type line around it. Iteration 164 measured this and found
it is not a contraction problem -- "this creature is 1/1." fails exactly as "it's 1/1." does -- so
`D-229` could not reach it.

It needs **no node**. "<object> is 1/1" says what "<object> has base power and toughness 1/1" says
-- the object's power and toughness *are* these [CR 613.4b], and a +1/+1 counter still applies over
it -- so the rule builds the same `PowerToughnessModifiers::Set` that `creature_has_base_p_t.rs`
already builds from the spelled-out property, through the same
`set_base_power_toughness` helper, and lives in that module. The sentence is generated over
`super::characteristic_setting_verbs()`, so the five copulas and the contraction come with it, and
the matching conjunct is registered in `object_mod_clauses.rs` so that "it's 1/1 and has toxic 1"
coordinates.

**Why the complement must be bare.** "except it's a **1/1 green Frog**." (Croaking Counterpart)
writes an article and a whole type line, and `object_set_type_line.rs` reads the power and
toughness as part of that line. Reading a bare "1/1" is therefore not a second derivation of the
animations -- the article is what tells the two apart -- and both wordings still parse.

## D-234 · "where X is <number>" is a trailing apposition on the whole ability, not a sentence

"~ gets -x/-x, **where x is your life total**." (Death's Shadow, The Last Ride), "equipped
creature gets +x/+x, **where x is its mana value**." (Hedron Matrix), "when this creature enters,
scry x, **where x is its power**." (Spotter Thopter), "{t}: add x mana of any one color, **where x
is ~'s power**." (Sanctum Weaver, Wirewood Channeler): 751 abilities, the largest group in the
error list, every one of them failing *at the word "where"* with the text in front of the comma
already parsed.

`rules/x_definition.rs` already built `ParserNode::XDefinition` from the clause and was registered,
but **nothing registered consumed it**, so Earley never predicted it and the node was unreachable.
The missing piece was one attachment rule, and the question it answers is where the clause hangs.

**It hangs on the ability.** The clause is never a sentence of its own: it is an apposition on the
text in front of it, and the four written-ability kinds all write it the same way — a static
ability ("~ gets -x/-x"), a triggered one ("when this creature enters, scry x"), an activated one
("{t}: add x mana of any one color") and a spell ability ("draw x cards"). One rule
`<written ability> , <x definition>` over `ParserNode::WrittenAbility` therefore reaches all four
at once, and the span it merges is the whole ability's. The alternative — a rule inside whichever
effect spent the X — is a rule per deed and per continuous effect, for a clause that reads the
same everywhere.

**Scope is the ability either way** [CR 107.3], which is what makes the ability level honest rather
than merely convenient: the definition applies to every X in the text it follows, not to one
clause of it.

**Why the X inside stays `FromCost`.** A bare "x" reduces in `rules/number/x_numbers.rs` to
`XNumber { x_definition: FromCost }` long before the "where" clause is seen, and a reduction cannot
reach back into a finished subtree to refill it. `XDefinedAbility` therefore carries the real
definition beside the ability, and the cost reading of every X inside it is overridden by the node
above. Rewriting the X leaves in place is a structural change to a finished subtree and is not
something a reduction can do.

**What this does not reach**, measured with `debug_many --group Where` after the rule landed:

- The clause written *mid*-ability, with the sentence continuing after it: "scry x, where x is the
  amount of {s} spent to cast this spell, **then draw three cards**." (Graven Lore), "surveil x,
  where x is the number of artifacts you control**. then draw three cards.**" — the first because
  the apposition is inside one statement, the second because it is inside the first of two. Both
  want the same rule one level down, on `ParserNode::Statement`.
- The complements the clause names that are not yet a `GameStateNumber`. "its power", "this
  creature's power", "~'s power" and "its mana value" all reduce today, so the four shortest
  examples in the group parse; "your life total" (11 abilities), "your devotion to `<color>`" (16),
  "your speed" (4), "the greatest power among creatures you control" (16) and "the amount of life
  you gained this turn" (14) do not. Those are `rules/number/` work, not `x_definition.rs` work,
  and they are the shape of what is left in the group.

## D-235 · The "where X is" clause also hangs on a single sentence, and the two levels coexist

`D-234` merges "where x is `<number>`" on a whole written ability, which is every wording that
*ends* on the clause. Re-measuring the group with `debug_many --group Where` straight after it
landed showed the rest of it is the same clause written somewhere an ability does not end:

- on the first of several sentences — "reveal the top x cards of your library, **where x is the
  number of creature cards in your graveyard**. put the rest on the bottom of your library in a
  random order." (Hatchery Spider, Rip Spawn Hunter), "surveil x, **where x is the number of
  artifacts you control**. then draw three cards." (Cerebral Download);
- under an ability word, where what sits above the statement is no longer a bare written ability —
  "**domain** — whenever this creature deals combat damage to a player, reveal the top x cards of
  your library, where x is the number of basic land types among lands you control." (Sphinx of
  Clear Skies), "**corrupted** — when this creature dies, exile it. when you do, return up to x
  target cards from your graveyard to your hand, where x is ..." (Glissa's Retriever),
  "**converge** — ~ deals x damage to target creature, where x is ..." (Archaic's Agony).

Both are reached by the same rule one level down: `<statement> , <x definition>`, building a new
`Statement::XDefined` over `XDefinedStatement`, which boxes its statement the way
`ReflexiveTrigger` already does.

**Why two nodes and not one.** A static ability carries a
`crate::ability_tree::continuous_effect::ContinuousEffect` and no statement at all, so
"~ gets -x/-x, where x is your life total." can only merge at the ability level; a sentence in the
middle of a spell ability can only merge at the statement level. Neither node subsumes the other,
and collapsing them would mean giving `StaticAbility` a statement it does not have.

**Both rules fire on a one-sentence ability that ends on the clause.** That is an ambiguity, not a
conflict: the two derivations are the same reading recorded at two heights, both reductions are
total, and the grammar is ambiguous on purpose elsewhere for the same reason. The ability-level
node is the one that says the definition is scoped to the whole ability, which is what
[CR 107.3] says, so it is kept rather than deleted in favour of the statement-level one.

## D-236 · "the greatest `<characteristic>` among `<permanents>`" is a third kind of game state number

"target creature gets +x/+x until end of turn, **where x is the greatest power among creatures you
control**." (Angelic Skirmisher's siblings, 26 abilities), "**the greatest mana value among
permanents you control**" (10), "**the greatest mana value among artifacts you control**" (7),
"**the greatest toughness among creatures you control**" (6), "**the greatest power among creatures
they control**" (6), "among creatures that player controls" (5), "among creatures on the
battlefield" (5): about 90 abilities over roughly a dozen wordings, all of them the same phrase
with a different reference inside it, and `the greatest` was a top blocker in its own right once
`D-234` and `D-235` let the "where" clause through to its complement.

**It is a game state number, and the third kind.** `NumberOfPermanents` asks how many objects match
a reference; `ObjectCharacteristicValue` reads one amount off one named object; this one reads the
amount off *every* object matching a reference and keeps one end of the range. Neither existing
sibling can say that, and squeezing it into `ObjectCharacteristicValue` would have meant an object
reference standing for a set and a characteristic standing for an aggregate.

**The set is the active reference**, the same one "the number of `<permanent active>`" takes and
for the same reason: the bare plural after "among" is the implicit-"all" active quantifier. That is
what makes one rule reach "creatures they control", "creatures on the battlefield", "other
creatures you control", "tapped creatures your opponents control" and "wurms you control" at once,
which is most of the family.

**Which end is data, not a second node.** "the least power among creatures they control" is the
same reading with the comparison turned round, so the node carries an `Extremum` child —
`Greatest` or `Least` — rather than being named after the common half of the corpus and needing a
subtractive rename when the rare half arrives. "highest" and "lowest" fold into those same two:
Oracle text picks between the two pairs by what is compared, a power against a life total, and the
comparison is identical, exactly as `CardProperty::ManaValue` already covers both "mana value" and
the older "mana cost".

**Why the article is in the rule.** The lexer fuses "the number" into one `Number::ThatNumber`
token but has no fused token for a superlative, so "the greatest" arrives as `EnglishArticle::The`
then `EnglishComparison::Greatest` and the rule matches both.

**What it does not carry**, and both are a sibling node rather than a wording:
"the greatest mana value among **cards in your graveyard**" (2 abilities) and "the highest life
total among **all players**" (4), neither of which is a permanent [CR 110.1, CR 109.1] — the same
split that put `NumberOfCards` and `NumberOfActivePlayers` beside `NumberOfActivePermanents`.

## D-237 · A player's life total is a game state number, and a player is not an object

"~ gets -x/-x, **where x is your life total**." (Death's Shadow, The Last Ride), "~'s power and
toughness are each equal to **your life total**." (Serra Avatar), "this creature has echo {x},
where x is your life total." (Volcano Hellion), "**each player's life total**",
"**that player's life total**", "**your starting life total**", "**your speed**": 64 failing
abilities write "your life total" alone and about 120 write one of the possessive forms, and after
`D-234` and `D-236` it is the largest remaining complement the "where" clause names.

**It is a game state number, and it cannot be `ObjectCharacteristicValue`.** That node reads an
amount off a `Permanent`, and a player is not an object [CR 109.1] — the same reason
`NumberOfActivePlayers` sits beside `NumberOfActivePermanents` rather than inside it. So
`PlayerCharacteristicValue` is the player twin: a `PlayerReference` and a
`PlayerCharacteristicKind`.

**Only the properties that are an amount get a kind.** `intermediate::PlayerProperties` carries ten
words and three of them are not a number: "devotion" is not one until a color is named, and
"starting deck" and "opening hand" are sets of cards. They are left out of both the kind enum and
the generated rules, so a phrase naming one of them is still not read as a number — the filter
`counted_characteristic` already applies to "equal to its name".

**Two rules, split as the object twin is.** "your `<property>`" names no player of its own, so the
reference is the elided `You` and the possessive carries its span, exactly as the "its
`<characteristic>`" rule reads "its"; every other wording names the player outright and joins it
with "'s", which lexes as `AmbiguousToken::ApostropheS`. One pair per property, because a
`LexerToken` rule is keyed on the id of the value its token carries.

**What this does not reach.** "your life total **becomes** 10.", "your life total **can't
change**." and "**if** your life total is 5 or less" are the rest of the `LifeTotal` group and are
not a number slot at all — they are a deed, a rule modification and a condition, each wanting its
own rule now that the number they are written around reduces.

## D-238 · A damage receiver can be a coordination, and it is the only family whose members need not agree

"~ deals 6 damage to each creature **and each player**." (Inferno, Rain of Embers, Steam Blast,
Earthquake, Fault Line, Hurricane, Squall Line, Pyrohemia, Thrashing Wumpus, Magma Giant,
Bloodfire Colossus, Volcanic Fallout, Evincar's Justice, Psychotic Haze, …), "… to each creature
**and each planeswalker**." (Storm's Wrath, Star of Extinction, Magmaquake), "… to each creature
with flying and each player.", "… to each creature without flying and each player.", "… to each
opponent and each creature they control.": about 70 failing abilities, and the largest single
family inside the `Dot` group.

**Each half already reduced; nothing joined them.** "~ deals 6 damage to each creature." and
"~ deals 6 damage to each player." both parse today, and so does "~ deals 6 damage to each
opponent." What had no rule was the conjunction, so the parse ran to the end of the ability with
the first receiver reduced and the second one unattached — which is why the whole family is
attributed to `Dot`.

**It is the `AllOf` the other reference families already carry.** `DamageReceiver` had
`OneAmong<Self>` and no `AllOf<Self>`, where `Permanent`, `Creature`, `Card` and `Spell` carry
both, so the fix is the fifth member of a family that already exists: one variant on the enum, one
`Coordinated` impl, and one rule through the generic `all_of` splicer in
`rules/object/all_of.rs`. Nothing above the receiver changes — `DamagesDealt.to` still sees one
receiver.

**Why it cannot be reached through one of the existing four.** The members of the coordination are
not of one family: "each creature" is an object reference and "each player" is a player reference,
and `DamageReceiver` is the only node both of them already reduce to. Coordinating them one level
down — as creatures, or as permanents — would have to make a player into an object, which it is not
[CR 109.1].

**One rule, not the pair every other family takes, and no comma form.** A damage receiver has no
passive twin to write the rule against: the active and passive wordings differ in the *source*
("whenever a creature you control deals combat damage to a player"), and `DamageReceiver` carries
both player voices as variants of itself. The serial-comma joiners the other families need are
left out because no card writes a receiver list of three — `damage to each <a>, and each <b>`
appears nowhere in the corpus — and leaving them out keeps the ambiguity the comma rules add off a
slot that does not want it.

**What this does not reach**, and each is its own rule: "each creature **and planeswalker** they
control" (End the Festivities), which coordinates two *kinds* under one quantifier rather than two
receivers, and "target creature and each other creature **with the same name as** that creature"
(Rite of the Raging Storm's neighbours), which fails on the specifier, not the conjunction.

## D-239 · An article-less plural is a damage receiver with an implicit "all", like every other reference family

"prevent all damage that would be dealt to **creatures you control**." (Emmara Tandris, Mark of
Asylum, Dolmen Gate), "…to **creature tokens you control**.", "…to **other creatures you
control**.", "prevent all combat damage that would be dealt to **attacking creatures you
control**.", "…dealt to **creatures**." (Bubble Matrix): `DamageReceiver` reduced from a
quantifier plus a kind and from a handful of countless anaphors, and from nothing else, so the
bare plural — the one shape that names a set and no count — had no rule. "…to target creature."
and "…to you." parsed throughout.

**It is the implicit "all" `object/permanent.rs` already writes**, one level down: a reference with
an `ActiveQuantifier::All` whose span is empty at the start of the noun, exactly as the permanent,
artifact, enchantment, land, spell and card families each spell it for themselves.

**Written against the specified objects, not against the kind.** `DamageReceiverKind` unions the
countless nouns with two player kinds, and `DamageReceiverKind::Player` holds an
`ActivePlayerReference`, which carries its own count. A rule over the kind would therefore give
"to target player." a second derivation with a spurious "all" wrapped round a targeted reference —
a wrong reading of a span that already reduces correctly — and the kind a rule is keyed on is one
node id, so the reduction could only reject it by returning `Err`, which fails the whole card. Two
rules over `SpecifiedCreature` and `SpecifiedPlaneswalker` reach the same wordings and cannot
misread a player.

## D-240 · A block written after the noun names what is blocked, and is its own specifier

"{r}: this creature deals 1 damage to **target creature blocking it**." (Flowstone Salamander,
Godo's Irregulars, Goblin Chariot's neighbours — 20 abilities write exactly "creature blocking
it"), "{b}{b}: destroy **target creature blocking this creature**." (Knight of Dusk), "{1}{w}: tap
target creature blocking this creature." (Master of Arms), "**creatures blocking enchanted
creature**", "**creatures blocked by this creature**", "destroy target creature **blocking or
blocked by** ~.": about 37 failing abilities, the second family of the `Dot` group after `D-238`.

**The prenominal state word was the only block a creature noun could carry.** `state_specifiers.rs`
reads the "blocking" of "blocking creature" into a `CreatureStateSpecifier`, which says that the
creature is blocking *something*. The postnominal form names *what*, and nothing read it, so the
parse reduced "target creature" and ran to the end of the ability with "blocking it" unattached —
which is why the whole family is attributed to `Dot` and not to `Blocks`.

**Two nodes, not one carrying a direction.** `BlockingSpecifier` holds the creature being blocked
and `BlockedBySpecifier` the creature doing the blocking. A single node with a boolean, the shape
`ControlSpecifier` takes for "you control" against "an opponent controls", would render both alike,
and the direction is the entire content of this specifier: "creature blocking it" and "creature
blocked by it" pick out opposite halves of one combat [CR 509.1].

**Both are `#[derive(Node)]` structs**, which is the first use of the derive's struct path in the
tree — the 254 hand-written structs predate it. One child and a label is exactly what it
generates, and the only thing to know is that for a struct the derive appends the colon itself, so
the label reads `label = "blocking"` and not `label = "blocking:"`.

**The object is boxed**, because a creature reference carries its own specifiers and this closes a
cycle through `SpecifiedCreature`. The workspace — including the two `export_for_urza` binaries
`P-014` is blocked on — still compiles with it, so the recursion budget took one more box and held.

**"blocking or blocked by X" needed no third rule.** The existing specifier "or" joiner reads the
bare state word on the left and the new specifier on the right, which is also what the sentence
means: in combat with the named creature, on either side.

**The tokens are not the same part of speech.** "blocking" lexes as `CardState::Blocking`, a state
word, and "blocked" as `CardActions::Blocks`, the verb, with "block", "blocks" and "blocked" all
collapsing onto that one untensed variant — so the two rules read different tokens and the
"blocked" rule has to take the "by" itself.

## D-241 · The zone a spell is cast from is a specifier on the spell, and "exile" is a zone noun

"you may cast creature spells **from the top of your library**." (Vivien, Champion of the Wilds and
20 neighbours write exactly this, with the kind varying), "you may cast **instant and sorcery
spells from the top of your graveyard**.", "**spells you cast from exile** have convoke."
(Hoarding Broodlord), "whenever one or more cards are put **into exile from your graveyard**, …":
491 failing abilities mention casting out of a named zone, 41 of them in the `Dot` group and 41
more in `Cast`, and 118 failing abilities say "from exile" or "in exile".

**Two gaps, one sentence.** `ZoneSpecifier` — the node `common_specifiers.rs` builds from
"from <zone>" and "in <zone>" — was already read into the card, creature, land, artifact,
enchantment and permanent specifier families, and into nothing else. `SpellSpecifier` had no
`Zone` variant, so "spells from your hand" reduced no further than the noun. And
`ZoneReference::Exile` was only ever constructed inside `deed/move_card.rs`, each time from a
rule's own destination: nothing read the bare noun, so "from your graveyard" was a zone and
"from exile" was not.

**The zone belongs to the spell, not to the cast deed.** The first shape tried was a `cast_from`
child on `deed::cast::Cast`, beside the `mana_cost_waiver` that the same wordings carry. It does
not work: "you may cast <spell>" is read *whole* by
`continuous_effect_kind/modify_rules_effects/deed_may_happen.rs` (D-117, because the modal
auxiliary sits between subject and verb), so in the construction this family is actually written
in there is no cast deed between "may" and the tail for a deed-level child to attach to. As a
specifier it needs no rule of its own per clause: the existing specifier list reads it, which is
why "creature spells you cast from your graveyard cost {1} less to cast." — caster specifier and
zone specifier chained — works with no further rule.

That is also the right reading. A spell is on the stack, so the zone names where the card was
before it was cast, which is exactly what picks the castable objects out — the same thing
"a card from your graveyard" says about a card.

**"exile" is `AmbiguousToken::Exile`**, the noun/verb ambiguity, so the new zone rule adds a
derivation at the start of every "exile <object>" imperative as well. That is an extra Earley item
that completes nowhere, not a competing reading: "exile target creature." still parses and still
parses as an imperative.

**Still missing next door: "cast" over a *card*.** "you may cast this card from your graveyard."
(5 abilities) fails with or without the zone, because `deed/cast.rs` reads a `SpellPassive` and
"this card" is a `CardPassive`. That is a separate rule and not a specifier gap.

## D-242 · The object of a casting is a card, and `Spell::Card` is the reference that keeps it one

"you may cast **that card** without paying its mana cost." (Dread Return and 25 neighbours write
exactly this), "you may cast **this card** from your graveyard." (Gravecrawler, 8 abilities), "you
may cast **those cards** without paying their mana costs.", "until the end of your next turn, you
may cast **that card**.": about 65 failing abilities name a card as the thing cast.

**"this spell" worked and "that card" did not.** `deed::cast::Cast` reads a `PassiveSpell`, and
`object::Spell` had no way to hold a card, so every wording that names the object as a card
stopped at the noun. A card is what the object of a casting *is*: it reaches the stack and becomes
a spell only as part of the casting the clause permits [CR 601.2a], so this is not a looseness in
the Oracle text to be normalised away.

**`Spell::Card(Box<Card<Q>>)`**, appended last. It is the same move `Spell::FromAmong` already
made for "spells from among cards exiled with ~" — the pile is a `Card` there for the same reason,
and what the text goes on to say about this object is card-shaped too (the zone it sits in, its
mana value, its type line). Boxed because `Card<Q>` is the larger of the two and the variant would
otherwise dominate the enum.

**Two rules, in `deed_may_happen.rs` and not in `rules/object/spell.rs`.** The one-rule version — a
bare `CardPassive` reducing to a `SpellPassive` — would have covered every construction at once,
and it is wrong: it would also read "counter that card" and "copy that card", wordings the corpus
never writes, and it would put a card reading under all 58 rules that consume a `SpellPassive`.
The permission is where the corpus actually writes a card object, and "you may cast <object>" is
read whole there anyway (D-117), so the two rules sit beside the two spell-object ones and share
their waiver variant. `deed/cast.rs` gets no card rules: there is no "<player> casts that card"
in the corpus.

**Still blocked next door:** "you may cast target instant or sorcery card from your graveyard."
reaches the dot — the card object now reduces, and "instant or sorcery card" with a `target`
quantifier in front of it is the remaining gap, in `object_kind/card_kind.rs`.

## D-243 · A specifier list grows one factor at a time, so the juxtaposition rule is left recursive

"destroy target **blue or black noncreature** permanent." (Vendetta's neighbours, Dismantling
Blow, Winds of Rath's cousins), "destroy target **white or blue nonland** permanent.", "destroy
target **nonblack nonartifact nonland** permanent.": a noun phrase whose prenominal factors number
more than two, or whose first factor is itself a disjunction, had no derivation at all.

**Every `*_specifiers.rs` built its and-list out of exactly two single specifiers.** The seven
families (permanent, creature, card, spell, artifact, land, enchantment) each carried the same
four merging rules — juxtaposition, comma, "or", "and/or" — and all four take a bare
`XSpecifier` on each side. So "nonblack nonartifact" reduced and "nonblack nonartifact nonland"
did not, and "blue or black" reduced and "blue or black noncreature" did not: the or-list is an
`XSpecifiers`, and nothing consumed an `XSpecifiers` followed by one more factor.

**The tree was already able to say it.** `Specifiers::add_factor_specifier` takes any of the four
shapes and conjoins one more factor to it, including the `Or` case, which it distributes into a
`SpecifierOrOfAndList` — "(blue and noncreature) or (black and noncreature)", which is what the
English means. It was written for `merge_specifiers`, which conjoins the specifiers on the two
sides of a noun ("white artifact creature you control"); the factors on *one* side are the same
conjunction and want the same helper.

**So the juxtaposition rule becomes `<specifiers> <specifier>` in all seven families**, replacing
`<specifier> <specifier>`. This is not a new reading of anything that parsed before: the lift rule
`<specifier> -> <specifiers>` is unconditional, so a pair of singles still derives, through
`Single` plus one factor, and `add_factor_specifier` on a `Single` builds the same two-element
`And` with the same merged span that the pair rule built by hand. Replacing rather than adding
also keeps the grammar out of a needless ambiguity: a second derivation of every two-factor noun
phrase in the corpus, reconstructing to the identical node.

**The comma, "or" and "and/or" rules keep their two singles.** The comma list is conjunctive and
could take the same treatment, but ", <specifier>" extending a longer list is a wording the corpus
does not write (it writes at most "noncreature, nonland"), and the two disjunctive rules cannot:
pushing an alternative onto an existing list is not `add_factor_specifier`, and `Specifiers` has
no "add_alternative" to reach for. Left to a wording that asks for it.

**One level up, the specified-spell matrix was missing a cell for the same kind of reason.**
"counter target **blue instant** spell." (Guttural Response) and "counter target **red instant or
sorcery** spell." (Unyaro Griffin) need a leading specifier, a kind, *and* the explicit "spell"
marker, and `specified_spell/` had seven of the eight combinations of
{leading specifier} x {marker} x {trailing specifier} — every one but that. The wordings that read
fine without it, "blue creature spell", do so by another route: "blue creature" is a specified
*permanent*, which `object_kind/spell_kind.rs` lifts into a spell kind whole, so the colour never
has to be a spell specifier at all. The two non permanent card types have no permanent family to
lift through, which is why only "instant" and "sorcery" exposed the hole. Added in
`specified_spell/specifiers_spell.rs`, beside the two one-sided rules.

## D-244 · The third count a player "has" is the other players, and it is its own condition

"this land enters tapped **unless you have two or more opponents**." — ten abilities write exactly
this (Bountiful Promenade, Luxury Suite, Morphic Pool, Rejuvenating Springs, Sea of Clouds,
Spectator Seating, Spire Garden, Training Center, Undergrowth Stadium, Vault of Champions), and
each of those cards is otherwise two parsing abilities.

**Everything around it already worked.** "this land enters tapped unless you control two or more
other lands." parses: the enters-tapped replacement, the `Unless` conditional and the "or more"
quantifier are all in place. "two or more opponents" reduces too — "if two or more opponents
control a creature" parses. What had no rule was the verb between them: `Condition` had
`PlayerHasCards` and `PlayerHasLife` and nothing for a player having *players*.

**`ConditionPlayerHasPlayers`, the third sibling.** Two `PassivePlayerReference` children, subject
and object, and the count rides on the object's own quantifier exactly as it does on the card
reference in `PlayerHasCards` — so "an opponent", "two or more opponents" and "three or more
opponents" are one rule, not three. One rule per present tense, as its two siblings are, because
the tense is part of the `Have` token's id.

**It is not `PlayerControlsObject` over a player, and it is not a number.** A player is not an
object [CR 109.1], so the control condition cannot take one; and what "have" asks about here is
not a possession but the shape of the game — an opponent is a player in the same game who is not
you [CR 102.2] — so the condition counts the game's players rather than anything on the
battlefield. `D-237`'s `PlayerCharacteristicValue` is the neighbour for a numeric property *of* a
player and says nothing about how many players there are.

**Not reached, and next door:** "unless you have **the city's blessing**" (Wayward Swordtooth,
Tilonalli's Summoner) and "unless you have **max speed**" (Hazoret, Godseeker) are the same verb
over a designation rather than a player, which is a third object type for the same frame and wants
its own variant.

## D-245 · A marker is a node of its own, and "have" and "is" ask the same question about it

"this creature gets +2/+2 **as long as you have the city's blessing**." — twenty-five cards write
the city's blessing into a condition (every Ascend card from Rivals of Ixalan plus Detective of the
Month, Illustrious Wanderglyph, Andúril and Ocelot Pride), Hazoret, Godseeker writes "**unless you
have max speed**", and five cards write "**is poisoned**".

**Every piece but one already worked.** `D-244` had just added "<player> has <players>" beside
`PlayerHasCards` and `PlayerHasLife`, so the frame was in place and the parse was reaching the verb
and stopping on its object. The object lexed too — the four designations as
`intermediate::PlayerDesignation`, "max speed" as `intermediate::KeywordAbility` — but **the parser
mentioned neither token anywhere**: there was no `ParserNode` for a marker and no tree node either,
the same "a token with no rule reading it" shape `D-241` found for `ZoneReference::Exile`.

**`PlayerDesignation` is a node with no children.** A marker is not an object and not a
characteristic — nothing in the game holds it, it is recorded on the player themself — and the only
thing a card ever asks is whether a given player has it, so the marker it names is its only data.
That is `FixedPlayerAction`'s shape exactly, and copied from it: a struct with a kind enum, no
children, `Display` on the kind. One node for all five markers rather than one node each, for the
same reason `FixedPlayerAction` is one node for two sentences: nothing in the tree would tell them
apart, and every frame that reads one reads all of them.

**`MaxSpeed` sits in the same enum although it is not a designation.** A player has max speed when
their speed has reached 4 [CR 702.184b], which the rules do not call a designation and which the
lexer tokenises as a keyword ability, because "max speed — {T}: add {R}{R}" is one
(`keyword_ability/gated_ability.rs` reads that). The text does not distinguish them — "you have max
speed" and "you have the city's blessing" are the same sentence — and no consumer of the tree would,
so they are one family fed from two token types rather than two conditions that would have to be
treated alike anyway.

**"have" and "is" build the one condition.** "defending player **is** poisoned" is a predicate where
"you **have** the city's blessing" is a possession, but a player is poisoned exactly when they have
one or more poison counters [CR 104.3h], so the two verbs ask the same question and
`ConditionPlayerHasDesignation` answers both. Two rules per verb, one per present tense, as its three
siblings are, because the tense is part of the verb token's id; "are" is the lexer's base form and
"is" its third person singular, which is the same pair `present_have_tenses` already lists.

**Not reached, and the reason is the lexer, not the grammar:** "if you're **the monarch**" (about
forty abilities, mostly the ten Courts) never produces a designation at all, because
`player_specifier.rs` matches the whole of "the monarch" as `PlayerSpecifier::TheMonarch` and the
lexer prefers the longer run — `PlayerDesignation::Monarch` only ever matches the bare "monarch" of
"if there is no monarch". So that wording is a copular identity between two *player references*,
"you are the monarch", and wants either a condition over two players or a decision that
`TheMonarch` was the wrong reading. Left alone here: it is a lexer question first.

## D-246 · "enchanted" is a permanent state, and only after the copula

"as long as this creature **is enchanted**, it gets +2/+2 and has flying, first strike, and
trample." (Thran Golem), "this creature has flying as long as **it's enchanted**." (Fledgling
Osprey, Skyrider Trainee), "whenever ~ attacks, **if it's enchanted**, exile target permanent."
(Krond the Dawn-Clad) — twenty-one abilities, and the `Enchanted` error group is all of them.

**Everything around it worked.** `rules/conditional/permanent_has_state.rs` already reads
"<permanent passive> is <state>" over both copulas, and the word already lexes as
`intermediate::CardState::Enchanted`. What was missing was the state itself: `PermanentState` had
`Tapped`, `Untapped` and `Targeted` and no variant for having an Aura attached, so the mapping that
turns a `CardState` into a state returned `None` and the rule was never generated for the word.

**It is the same family even though it is not a status.** Tapped and untapped are a permanent's
status [CR 110.5]; what makes a permanent enchanted is another object being attached to it
[CR 303.4], which is a fact about a second object rather than a flag on this one. The text does not
make that distinction — it writes the word in the same place after the same copula and asks the same
question, "is this permanent in this condition right now" — and nothing downstream of the condition
would read the two differently, so `PermanentEnchantedState` sits beside its two siblings rather
than inventing a condition over the Aura.

**Deliberately not a specifier.** `object_specifiers/state_specifiers.rs` lifts a `StateSpecifier`
into every object family, which would read "destroy target **enchanted permanent**." (Venomous
Vines) — and that card does mean a permanent with an Aura on it. But before a noun the word is
usually the *other* reading: on an Aura, "enchanted permanent is a colorless forest land." and
"enchanted land is a mountain, forest, and plains." name the object the Aura is attached to, and a
specifier reading would hand those cards a tree that says the opposite. That is exactly why
`CreatureState::Equipped` is already left out of that module, and the lexer agrees — it matches
"enchanted creature" whole as `AttachedPermanent::AttachedCreature` and only ever yields a bare
`CardState::Enchanted` where no anaphor exists. So the word gets the copular reading only, and
"destroy target enchanted permanent." stays a gap until the attached-object anaphor covers the
nouns beyond "creature".

**Not reached, and next door:** "if it **was** enchanted" (Gunner Conscript, Koll the Forgemaster)
needs the past copula, which this module reads for no state at all; and "is enchanted **or
equipped**" (Novice Knight, Warchanter Skald, Koll), "is enchanted **by exactly one aura**" (Timber
Paladin) coordinate or qualify the state, which is a second construction on top of this one.

## D-247 · An acted-upon object may be merely counted, so the active quantifier gains `Count`

"when this creature enters, **untap up to two lands**." (Cloud of Faeries, Snap, Rewind, Treachery,
Unwind, Pore Over the Pages), "+2: surveil 2, then **exile a card from a graveyard**." (Kaya,
Spirits' Justice; Cemetery Gatekeeper), "you may **put a land card from your hand** onto the
battlefield." (Growth Spiral and a dozen siblings), "each player **exiles two cards from their
hand**." (Mind Swords). These spread across the `Land`, `Card`, `Creature`, `Exile` and `Dot` error
groups and never looked like one construction from inside any of them.

**The hole was a missing variant, not a missing rule.** `ActiveQuantifier` had `All`, `Target` and
`Next`; `PassiveQuantifier` had `Any`, `Count`, `All` and `Next`. So an object the text *acts upon*
could be every one of them, or the targeted ones, or the next one to come along — but it could not
simply be *two of them*. Bisecting through `debug_many` showed exactly that shape: "untap up to two
**target** lands." ok, "untap **all** lands." ok, "untap **target** land." ok, but "untap up to two
lands." and "untap a land." had no reading at all. Three of the object families (`land.rs`,
`card.rs`, `permanent.rs`) already carried the "`<quantifier active> <specified X>`" rule; they were
being handed a quantifier that could never be a count.

**It is the same quantifier the passive voice already reads.** A count says how many and nothing
about which, and who chooses is a fact about the effect, not about the count: "untap up to two
lands" and "whenever two lands enter" write the same words in front of the same noun. So
`ActiveQuantifier::Count` wraps the very same `CountQuantifier` its passive twin does, appended last
so no existing id moves, rather than inventing a second count node for the active voice.

**One rule, written against the finished number.** `Number -> QuantifierActive::Count`, the twin of
the `Number -> QuantifierPassive::Count` rule a few lines above it. Going through
`ParserNode::Number` rather than through the words is what makes "two", "x", "up to three" and "that
many" all read in the active voice for free — the "up to" wordings in particular come out of
`number/bounded_numbers.rs` as an ordinary `Number::UpTo` and need nothing of their own, and
`number/english_numbers.rs` already reads "a" and "an" as the number 1, so the elided count arrives
through the same rule. The three passive rules at the top of `rules/quantifier.rs` do spell the two
articles out separately, and copying that shape here was the first attempt; it built the identical
`Count(Flat(1))` the number path already builds, so every "a card" in the corpus got two derivations
of one node for nothing. The active voice gets the one rule instead.

**It is wide, and that was the risk worth measuring.** Every "a card" and "two creatures" in the
corpus gains an active derivation beside its passive one, so the worry was the Earley table rather
than correctness. Measured: the whole-corpus pass did not slow (see the NOTES entry for the figure),
because a `QuantifierActive` is only ever *predicted* where an object rule asks for one, and those
positions were already predicted by the target and all readings.

**Not reached:** "discard a card." still fails — `deed/discard.rs` reads its own patient and never
asks for an active object, so it is a rule of its own, not this variant.

## D-248 · A coordinated restriction's elided subject is the anaphor the pronoun already builds

"equipped creature gets +2/+2 **and can't block**." (Copper Carapace), "enchanted creature gets
-2/-0 and can't block." (Cast into Darkness), "enchanted creature gets +1/+1 and can't be blocked."
(Flitterstep Eidolon), "equipped creature gets +3/+3 and can't be blocked by creatures with power 3
or less." (Saddle of the Cavalier), "tap target creature. it doesn't untap during its controller's
next untap step." — 124 failing abilities write `<subject> <clause> and <auxiliary> <verb phrase>`,
and English lets the second conjunct share the subject the first one named.

**The subject is not missing from the tree, only from the text.** "equipped creature gets +2/+2 and
**it** can't block." already parses, and its tree is an imperative list of two imperatives whose
second one names `object::PreviouslyMentionned` — the anaphor "it" builds. So the elided subject is
that same node with an empty span, the way the implicit "you" of "draw a card" and the implicit
blocker of `any_creature` are implicit nodes with no text of their own. Nothing new is said about
the game, so nothing new is needed in `boseiju_tree`: **this decision adds no node and no variant.**

**It is a subject-slot rule, and the parser cannot express it as one.** The honest grammar is "the
subject node may be empty", which is a nullable production; `RuleLhs::new` takes a `NonZeroUsize`
and panics on an empty rule, so there is no way to derive the elided subject out of nothing. The
only alternative — reading the coordinating "and" as the elided subject — would make every "and" in
the corpus a candidate creature and still would not join the conjuncts. So each verb phrase gets a
subject-less twin rule instead, and the duplication is the price of the parser having no empty
productions.

**The twins live in `deed_cant_happen.rs`, and that is what makes them four rules rather than
twenty.** That module already factors the family as `<subject> <aux> <verb phrase>` →
`ParserNode::DeedCantHappen`, with every tail written over the *finished* forbidden deed: "or
<deed>", "during <recurrent instant>", "during <incoming instant>", and the rule that closes it into
a `ContinuousEffectKind`. A twin that stops at `DeedCantHappen` therefore inherits all of them, so
"… and can't attack or block.", "… and doesn't untap during its controller's next untap step." and
"… and can't be blocked this turn." need no rule of their own. The twins are generated over the
same `forbidding_auxiliaries()` list as the originals, so "can't", "don't" and "doesn't" are all
read.

**The conjunction itself was already there.** "gets +2/+2 **and** equipped creature can't block."
and the pronoun form both parse today, through the imperative list's own "and" joiner, the serial
comma and the ", and" of a three-clause sentence. Once the elided conjunct reduces to the very
`ContinuousEffectKind` the spelled-out one reduces to, that joiner does the rest — which is why
this is not a clause family in `object_mods/object_mod_clauses.rs`. Going that way instead, as the
handover proposed, would have needed a subject-less restriction node *and* a list node that can
hold a restriction beside an `ObjectMod`, because `ObjectModsEffect::modifications` is a list of
`ObjectMod` and a restriction is a sibling of that whole effect, not an item in it.

**The ambiguity it adds is the one already there.** "target creature can't block." has two
derivations today — `CreatureCantDoAction` over a passive subject (`modify_rules_effects.rs`) and
`DeedCantHappen` over an active one — because, as `DeedCantHappenEffect`'s own doc says, the two
nodes say the same thing about different subjects and neither subsumes the other. The elided
subject is an anaphor, which `Creature<Q>` carries in either quantifier form, so both families
would accept it; writing the twins in one family only means a coordinated restriction gets exactly
one reading, and it is one of the two the spelled-out sentence already gets.

**Not reached, and deliberately:** "… and can't attack **you**" (Vow of Duty and the five other
Vows, two abilities in the plain form) — "can't attack <player>" exists only in the passive-subject
family, so its twin would have to be written there instead, and "you or planeswalkers you control"
fails even spelled out. "… and can't be blocked **except by** creatures with flying." (Treetop
Bracers, Cloak of Invisibility) — `blocked_except_by_rule` reads its clause whole down to a
`ContinuousEffectKind` rather than stopping at `DeedCantHappen`, so it is the one rule in the
module a twin does not come free from. "… and can't **have or gain** flying." (the five Archetypes)
and "… and can't attack **alone**." (Sightless Brawler) have no spelled-out reading either.

## D-249 · "attached to <host>" is a postnominal specifier of its own, lifted into three families

"destroy target aura attached to a creature." (Devout Harpist), "{u}{u}, {t}: destroy all auras
attached to ~." (Hakim Loreweaver), "~ gets +2/+2 for each aura attached to it." (Uril the
Miststalker), "destroy all equipment attached to that creature." (Turn to Slag), "when this
artifact enters, destroy all curses attached to you." (Witchbane Orb) — 115 failing abilities write
`<aura|curse|equipment|permanent> **attached to** <object>`, and the grammar had no reading for the
phrase at all: the parse died on "attached" with the object reference still open.

**It is the other end of a relation the lexer already reads from one side.** "enchanted creature"
and "equipped creature" lex as a single `AttachedObject` token, which names the *host* of the
attachment. This phrase is written on the Aura or Equipment instead and names the host it hangs
from [CR 301.5c, CR 303.4] — the same relation, read from the other end, which is exactly the
`BlockingSpecifier`/`BlockedBySpecifier` pair's situation and gets the same answer: a node of its
own, because a tree that rendered both alike would say nothing about which object the sentence is
actually picking out.

**The host is an active permanent.** Every wording in the corpus writes it as one — "a creature",
"it", "that creature", "target creature", "a creature you control", "~", "a land" — and
`PermanentKind` already lifts a specified creature, enchantment, land or planeswalker, so one rule
over `ParserNode::PermanentActive` reads all of them. `AttachedToSpecifier.host` is therefore a
`Box<ActivePermanent>`; boxed because a permanent reference carries its own specifiers and this
closes a cycle through `SpecifiedPermanent`. The deliberate consequence is that "destroy all curses
attached to **you**" (Witchbane Orb) is still unread: the host there is a *player*, which no
permanent reference can hold. One ability, and giving the node a player arm would mean a second
child or an enum, which is more tree than one card is worth.

**Two layers, the wiring every common specifier uses.** The three tokens make an
`AttachedToSpecifier`, and that specifier lifts into the specifier enum of each family the restricted
noun can belong to: `EnchantmentSpecifier` (Auras and Curses are enchantment subtypes),
`ArtifactSpecifier` (Equipment is an artifact subtype) and `PermanentSpecifier` ("all permanents
attached to …"). The families place it with the `<kind> <specifiers>` rules they already have —
`relative_clause.rs`'s header says every family already reads the postfix position — so **no
placement rule is needed**, which is what keeps this four rules rather than a dozen. The creature and
land families are left out: nothing in the corpus is attached to a creature or a land *as such*, and
"aura attached to a land" restricts the aura, not the land.

**The coordination came free.** "this creature gets +2/+2 for each aura **and** equipment attached
to it." (Champion of the Flame, Wyleth, Thran Power Suit) was expected to need a second
construction, because it coordinates two families before the specifier. It parses with no further
rule: the permanent kinds' own "one among" joiner reads "aura and equipment" as a single kind, and
the specifier then attaches to that.

**Additive only.** One new node type, one `NodeKind` appended last, one `ParserNode` variant, and
one variant appended last to each of the three specifier enums, so no existing variant id moves.

**Not reached, and all a different construction:** "whenever an aura **becomes attached to** this
creature" (Bramble Elemental, Brood Keeper) and "**attach** target aura attached to a creature …"
(Enchantment Alteration, Aura Graft) — those are a verb and an event, not a restriction on a noun.

## D-250 · A move names its subject when the text does, so `MoveCard` gains an optional player

"target player exiles a card from their graveyard." (Relic of Progenitus, Merrow Bonegnawer,
Graveyard Shovel), "each opponent exiles the top card of their library." (Fathom Feeder), "target
opponent exiles two cards from their hand." (Vessel of Malignity), "counter target spell unless its
controller exiles all cards from their graveyard." (Grip of Amnesia), "discard a card unless you
exile a historic card from your graveyard." (Urza's Tome) — the `Exile` group, 133 failing
abilities, is almost entirely one shape: the move written with its subject spelled out.

**The subject is not decoration.** `MoveCard` was the one deed in the tree with no subject of its
own — `Sacrifice`, `Discard` and `Draw` all carry a `PlayerReference` — because a move is usually
written as an imperative and the ability's controller performs it. When the text does name a
player it is saying something the imperative cannot: that player makes whatever choice the move
leaves open, so "target player exiles a card from their graveyard" and "exile a card from target
player's graveyard" pick different cards [CR 601.2]. Dropping the subject would make those two
sentences the same tree.

**So `MoveCard<Q>` gains `player: Option<PlayerReference<Q>>`, appended last.** An option for the
same reason `controller`, `state` and `order` are options: `None` is "the text did not say", which
for an imperative means the ability's controller rather than nobody. Quantified with the deed
rather than on its own, which is how `Sacrifice` and `Discard` do it — the active reading takes
`PlayerActive` beside an active card, the passive reading `PlayerPassive` beside a passive one, and
the pairing is what lets a subordinate clause ("unless its controller exiles …") read the same
sentence as the imperative.

**The cost is four counter kinds instead of five.** `MAX_MOVED_COUNTER_KINDS` is
`MAX_CHILDREN_PER_NODE` minus the fixed participants, so an eighth participant takes it from 5 to
4. The corpus writes two at the very most ("with a hexproof counter and an indestructible counter
on it"), so the bound stays a type-level ceiling no card reaches.

**Six rules, because the verb is two tokens and the voice is two readings.** The bare "exile" lexes
as `AmbiguousToken::Exile` and the inflected "exiles" as `KeywordAction(Exile,
ThirdPersonSingularPresent)`, which is also what tells the subject-bearing form apart from the
imperative without a lookahead. So: `<active player> exiles <active card|permanent>` for the
imperative with a named subject, `<passive player> exiles <passive card|permanent>` for the cost
and trigger readings, and `<passive player> exile <passive card|permanent>` for the same clause in
the second person, which English writes with the bare verb ("unless **you exile** a historic
card"). The active bare-verb form is deliberately not written: a spelled-out "you exile …" is never
an imperative in Oracle text, and the subjectless rule above already reads the imperative.

**Additive only.** One new child on one existing node, appended after `order` in `children()` and
after "in order" in `display()`, so no existing child's position moves. The other twenty-two
`MoveCard` literals in `rules/deed/move_card.rs` take `player: None`, which is what they already
meant.

**Not reached:** "exile cards from the top of your library until you exile a nonland card."
(Undying Flames) — the until-clause there counts an event, not a move; "each player chooses two
cards in their graveyard and exiles the rest" (Watchers of the Dead) — a coordinated second verb
sharing the first's subject, which is D-248's shape in the deed family rather than this one; and
"the top creature card of your graveyard" (Barrow Ghoul), a card phrase that fails on its own.

## D-251 · Paying the counters a player has is its own deed, `PayCounters`

"{T}, pay {E}: scry 1." (Aether Theorist), "equip—pay {E}{E}." (Inventor's Axe), "unearth—pay
eight {E}." (Salvation Colossus), "{T}, pay {E}{E}{E}: draw a card." (Bespoke Battlewagon),
"{W}{U}{U}, {T}, pay X {E}: draw X cards." (Sphinx of the Revelation) — the `Energy` group, 110
failing abilities, is one missing deed. *Getting* those counters already parsed: "you get {E}{E}."
and "{3}, {t}: you get {E}{E}{E}." are `ok` on the very same cards, so only the payment was
missing.

**It is neither of the two deeds that look like it.** Not a `PayMana`: `{E}` is a counter token,
not a mana symbol, and energy is not mana. Not a `RemoveCounters` either, which is the obvious
guess and the wrong one — that node holds a `Permanent<Q>` the counters come off, and the counters
a player has are on no object at all [CR 122.1a]. There is no permanent for it to name. So
`PayCounters` is a new node, the payment twin of `get_counters::GetCounters` and carrying the same
amount-and-kind pair that one carries.

**The payer is not a child**, for the reason `pay_life::PayLife` gives for not carrying one: in
cost position the payer is the ability's controller, and in an instruction the "you may" around it
names them. The payment itself never names anybody.

**Two spellings, the same two `get_counters` reads and for the same reasons.** A run of juxtaposed
symbols, "pay {E}{E}{E}", carries its amount in its own length — generated with an explicit
`RuleLhs` once per length up to `MAX_COUNTER_RUN`, so a run of n symbols has exactly one
derivation. And a number word before a spelled-out counter, "pay six {E}", "pay X {E}", "pay two
energy counters" — generated once per counter kind, because the id a rule is keyed on is the id of
the value in the token. The run form is energy-only and for a lexical reason, not a card-specific
one: `{e}` is the only counter the lexer accepts as a mana-style symbol, and only a symbol can be
written twice in a row with no word between.

**Only the bare "pay" is read, never "pays".** A cost is never written with a subject, and the one
place Oracle text spells "that player pays {E}" is a condition on someone else's payment, which is
a sentence rather than a cost.

**Three positions, one node.** `rules/cost/counter_cost.rs` builds `ParserNode::PayCounters` from
the tokens, `rules/cost/atomic_cost.rs` lifts it into the new `AtomicCost::Counters` so a cost list
reads it, and `rules/deed/pay_counters.rs` lifts it into `DeedPayCountersActive` for
`PlayerAction::PayCounters` — exactly the wiring `pay_life.rs` has, and the reason that one was
the model to copy.

**Additive only.** One new node type, one `DeedNodeKind` appended last, one variant appended last
to `AtomicCost` and one to `PlayerAction`, two new `ParserNode` variants. `Deed<F>` is deliberately
*not* given a `PayCounters` variant: the three positions above are every place the corpus puts the
payment, and `PayLife`'s own `Deed` variant is likewise unreached from the parser.

**Not reached, and a different construction each:** "sacrifice this creature unless you pay {E}{E}"
(Lathnu Hellion) — note "unless you pay 3 life" fails the same way today, so that is a gap in the
subordinate-clause payment family and not in this one; "pay eight {E}, exile ~: take an extra turn"
(Gonti's Aether Heart), which stops on "take"; and "you may pay any amount of {E}" (Wheel of
Potential), whose amount is the `Any` group's missing number rather than a missing payment.

## D-252 · "tap or untap <permanent>" is one instruction among several, so `PlayerAction` gains `OneAmong`

"{U}, {T}: you may tap or untap target creature." (Puppeteer), "you may tap or untap target
permanent." (Psychic Puppetry), "{T}: you may tap or untap another target permanent."
(Fatestitcher), "you may tap or untap target artifact, creature, or land." (Twiddle), "{T}: you may
tap or untap target artifact an opponent controls." (Hyperion Blacksmith) — 44 occurrences in the
corpus, about 22 abilities, and eight of the eighteen shortest cards in the `Or` group (250
abilities).

**It is the mirror image of `deed/shared_subject.rs`.** That module reads a choice whose
alternatives share their *subject* ("whenever ~ blocks or becomes blocked"); here they share their
*object*, which is why both verbs are bare and the sentence's only noun phrase belongs to both of
them.

**So the node is a `OneAmong` of player actions**, the instruction sibling of `Deed::OneAmong` and
recursive through the enum exactly as `PlayerAction::AtRandom` already is. It reduces to a
`PlayerAction` rather than to a deed because that is the one route an active deed has to a
statement — `DeedActiveForm` is consumed by nothing but the shared-subject rules, the same reason
`deed/become_level.rs` has no `active_deeds.rs` entry.

**The rule names its two verbs on purpose.** Oracle text coordinates two object-taking imperatives
this way for exactly one pair, "tap or untap"; `grep` over the corpus finds no second pair. A rule
generalised over every pair of deed-building verbs would have to read the shared object once per
alternative, which the table cannot be asked for: the object is a single span and each alternative
needs its own deed built from it. Naming the pair that is written is the honest shape, and the
module says so.

**Additive only.** One variant appended last to `PlayerAction`, one new rule module
`rules/player_action/one_among.rs`. `PlayerAction` carries `#[derive(Node)]`, so the variant is the
whole tree change — no `children`, `display` or `Spanned` arm to keep in step.

**Not reached:** the rest of the `Or` group is five or six unrelated constructions — "equip—pay
{3} or discard a card." (a dashed cost with a choice in it), "this creature attacks or blocks each
combat if able.", "counter target creature spell with power or toughness 2 or less.", "whenever you
cast a blue, black, or red spell", "{3}, {t} or {r}, {t}:" (two alternative cost lists) and "target
permanent becomes the color or colors of your choice."

## D-253 · The copula of a relative clause may be written out, and the clause may follow other postfix specifiers

Magic writes a quality either in front of its noun ("target black or red creature") or behind it as
a relative clause ("target creature that's black or red"), and
`object_specifiers/relative_clause.rs` already read the second position — but only in the
contracted spelling "that's", which the lexer gives as the demonstrative plus one
`AmbiguousToken::ApostropheS`.

**The copula is also written out, and then it agrees with the noun.** "destroy all creatures that
are black or red.", "create two 1/1 white soldier creature tokens that are tapped and attacking.",
"creatures you control that are fungi and/or saprolings get +1/+1.", "each land that is snow or a
gate" — `Token::EnglishVerb(Be)` in two tenses, "are" as `Tense::BaseForm` and "is" as
`Tense::ThirdPersonSingularPresent`. That is the *same* clause as the contraction, saying the same
thing about the same noun, so it is two more `RelativeClauseOpener` variants rather than a second
family of rules: every family's reduction already reads `nodes.last()`, so a longer or shorter
left-hand side costs them nothing.

**Neither written-out spelling takes an article.** `grep` over the corpus finds no "that is a
<noun>" and no "that are a <noun>" at all — "that are <plural noun>" needs none — so `WithA` and
`WithAn` stay contraction-only and the enum is five openers, not nine.

**The second half is the clause's placement.** Every family's "`<specifiers>` `<kind>`
`<specifiers>`" rule reads exactly one group of specifiers on each side of the noun, and the corpus
writes *two* behind it: "creatures you control that are enchanted get +1/+1." (Three Dreams),
"spells you cast this turn that are black and/or red cost {X} less to cast.", "each player
sacrifices all permanents they control that are one or more colors." (All Is Dust). So
`lhs_after_specifiers` prefixes the clause with a specifiers node of the same family, and the
reduction conjoins the two with `Specifiers::merge_specifiers` — which is what the English means:
the object is one the player controls *and* one that is enchanted. Without it the written-out
copula gains almost nothing; the two halves are one fix, and the first alone measured +1 card.

**Only the clause joins this way.** A general "`<specifiers>` `<specifiers>`" juxtaposition would
give every multi-specifier noun phrase a second derivation and no new wording, so the left-hand
side names the clause's opening words.

**Parser-only.** No new node, no new `NodeKind`: `Specifiers` already holds a conjunction and
`merge_specifiers` already builds one. Seven families each gain one mapped rule set, the same
wiring they already have for the clause without a leading group.

**Not reached, and three different constructions each:** "create two tokens that are copies of ~"
(~22 abilities — the created-token object is its own family and takes no specifiers at all);
"that are enchanted" / "that are equipped" (~8 — `PermanentState::Enchanted` exists but no
specifier lifts it, and `state_specifiers.rs` deliberately keeps "equipped" out); and the
past-participle passive clauses "that was dealt damage this turn" (24) and "that were put there"
(20), which are a verb rather than specifiers.
- Why: the written-out copula and the contraction are one construction, and the clause's placement
  behind another postfix group is what makes it reachable.
- Evidence: `Be` group (334 abilities), 40 of them a "that are" clause; Three Dreams, All Is Dust,
  Crevasse, Nemata.
- Iteration: 175

## D-254 · "enchanted" is a state specifier beside "tapped", even though the Aura reading already exists

`object_specifiers/state_specifiers.rs` reads "tapped" and "untapped" as a specifier on the noun
that follows them, and `PermanentState::Enchanted` has existed since the condition "as long as this
creature is enchanted" was parsed — but nothing lifted it into a specifier, so "enchanted" had
exactly one reading: `AttachedCreature`/`AttachedPermanent`, the object an Aura is attached to.

**That reading is the Aura's own subject and carries no quantifier.** So every wording that asks
the same question *of an object the ability names* had no reading at all and died on the final
period with the deed still open: "destroy each enchanted permanent.", "creatures you control that
are enchanted get +1/+1." (Three Dreams), "creatures that are enchanted can't attack or block."
(Pacifism's cousins) — about 34 occurrences of a quantified or relative-clause "enchanted" in the
corpus.

**Having an Aura attached is not a status [CR 110.5] but it is the same question.**
`PermanentEnchantedState`'s own doc already says so: what makes a permanent enchanted is another
object being attached to it [CR 303.4], and the text writes it in the same place and asks "is this
permanent in this condition right now". So it is one more arm in `permanent_state()` and one more
entry in the `states` list, and the five family lifts already there carry it.

**The cost is one extra derivation for the bare "enchanted creature" of an Aura**, which both
readings now cover. `AttachedCreature` is the specific one and stays; the ambiguity is the kind
`D-235` already accepts, two derivations of one span where neither reduction can fail.

**"equipped" is deliberately still out**, for the reason `state_specifiers.rs` gives:
`CreatureState::Equipped` would only give `AttachedCreature`'s span a second derivation and no new
wording, because the corpus writes "creatures you control that are equipped" and nothing with a
quantifier on it.

**Not reached:** "destroy target enchanted creature." still fails — "each" and the relative clause
both work, so what is left is in the target quantifier's path, not in this specifier.
- Why: the condition reading and the Aura-subject reading are different questions about different
  objects, and only the second had a node.
- Evidence: `Dot` group (549 abilities) — Venomous Vines, Three Dreams, Nemata; and the `Be`
  group's nine "that are enchanted" abilities.
- Iteration: 175
