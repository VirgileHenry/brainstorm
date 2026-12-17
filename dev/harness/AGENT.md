# Agent guide: MTG parser

You are working on a Rust parser that turns MTG Oracle text into a tree of nodes.
Everything the harness gives you lives in dev/. Paths below are from the repo root.

## Architecture
- Lexer: <path> → tokens
- Parser: <path> → node tree
- <Node trait / NodeKind rules, in 3–5 lines>
- <where each rule family lives>

For the grammar itself (how Oracle text is structured, rule-family names, known
tricky areas), read dev/harness/GRAMMAR.md when a fix touches it.

## How to investigate
- One card through the lexer: `<command>`
- One card through the parser, printing the tree: `<command>`
- Re-run one error group: `<command>`
- Tests for one area: `cargo nextest run <filter>`
- Build: `cargo build`

Do not run the full corpus yourself: it is slow, and the gate runs it after you stop.

## Invariants
- Parser code never mentions a card name or card-specific text. Rules generalise over patterns.
- New grammar rules go in <place>. New node types follow <convention>.
- Read dev/notes/DECISIONS.md before changing a design. Log every new design decision there.

## A good fix and a bad fix
<Replace this section with a real pair from this repo. The illustration shows the idea.>

Error group: "lexer: unknown token in cost position", 412 cards, e.g. "{T}: Add {G}."

Bad, special-cases the examples:

```rust
if text.starts_with("{T}: Add") {
    return Ok(Token::TapAdd);
}
```

Good, implements the rule:

```rust
// A cost is a comma-separated list of cost atoms before ':'.
// {T} and {Q} are cost atoms, like mana symbols.
fn cost_atom(input: &str) -> IResult<&str, CostAtom> {
    alt((tap_symbol, untap_symbol, mana_symbol))(input)
}
```

The good fix names the rule it implements, fixes every card that rule covers,
and would fix cards that are not in the examples.

## Forbidden
- Editing tests/, dev/harness/, dev/state/ or dev/shell.nix (they are read-only anyway)
- New `todo!()`, `unimplemented!()` or `#[ignore]`
- Swallowing an error so a card "passes"
