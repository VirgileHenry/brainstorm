# Iteration notes

Append-only handoff log. Each session adds one entry at the bottom, using this template:

```
## Iteration <n>
- Fixed: <root cause> (+N cards)
- Tried, didn't work: …
- Learned about the codebase: …
- Next iteration should: …
```

---

## Iteration 1 · REJECTED: uncommitted changes left
## Iteration 1
- Fixed: `rules/deed/search.rs` was an empty stub *and* was missing from
  `deed::rules()`, so the `Search` keyword action had no rule at all and every
  card containing "search" died on it (error group `Search`, 662 cards). Added
  two rules producing `DeedSearchActive`, modelled on `deed/draw.rs`:
  "search <zone> for <passive card>" with an implicit "you", and
  "<active player> searches <zone> for <passive card>". Verified with the debug
  binary: "Search your library for a card." and "Search your library for an
  artifact card." now parse end to end, "Search target opponent's library for
  an artifact card." parses with the opponent as the player, and the full
  "Search your library for an artifact card, reveal it, put it into your hand,
  then shuffle." now fails at "reveal" instead of at "search" — i.e. the search
  clause itself reduces.
- Tried, didn't work: **the fix could not be committed.** The harness has no git
  identity and every way to set one is refused (see P-001). The change is
  staged in the index but there is no commit. Please commit it by hand, or fix
  the environment, before judging this iteration's diff.
- Learned about the codebase:
  - `rules.rs` has `// mod keyword_action;` commented out, so the whole
    `rules/keyword_action/**` tree (including its own `search.rs`) is dead code
    from an older design. Don't copy from it and don't be misled by it — the
    live grammar for game actions is `rules/deed/**`. Grep hits there mention
    `ParserNode::Card`, a variant that no longer exists.
  - A rule's `reduction` runs only when the tree is rebuilt at the end of a
    successful recognition, never during recognition itself. Returning `Err`
    from it therefore fails the whole card; it is not a filter for "this rule
    does not actually apply to these nodes".
  - `ZoneReference` already handles "your library" and
    "<player specifier>'s library"; it has no rule for "their <zone>", which is
    why "target player searches their library for …" still cannot parse.
- Next iteration should: pick up the two specifiers that now block the most
  common search wordings, both of which are the *next* token after a working
  search clause:
  - `basic` as a land specifier — "search your library for a basic land card"
    fails on `Supertype(Basic)`; `SpecifiedLand`/`CardSpecifier` have no
    supertype specifier rule. This alone covers a large slice of the 662.
  - "reveal it" / "put it into your hand" / "then shuffle" chaining — the
    sequencing of several imperatives separated by commas and a final "then".
