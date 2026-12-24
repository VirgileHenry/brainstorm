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
