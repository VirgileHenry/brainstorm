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
