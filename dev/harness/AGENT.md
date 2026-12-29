# Agent guide: the Boseiju MTG parser

You are working on a Rust parser that turns Magic: the Gathering Oracle text into
a typed ability tree. Paths below are from the repo root. The harness lives in
`dev/`; everything it gives you is there.

## Architecture

A card goes through four stages. `boseiju_parser::parse_card` runs all of them,
and the coverage table reports how far each card got.

```
mtg_cardbase::Card          scryfall JSON, one card per line of
  (JSON)                    mtg_cardbase/data/cards.jsonl
      │
      │ boseiju_lexer::preprocess(card_name, oracle_text) -> String
      │   lowercases, replaces the card's own name (and its epithet-free form)
      │   with "~", strips reminder text in parentheses, unescapes "\n"
      ▼
  preprocessed text
      │ boseiju_lexer::lex(&str) -> Result<Vec<Token>, LexerError>
      ▼
  Vec<boseiju_lexer::Token>
      │ boseiju_parser::parse_ability_tree(&[Token]) -> Result<AbilityTree, ParserError>
      │   Earley parser over the rule set
      ▼
  boseiju_tree::AbilityTree    one or more Ability nodes
```

`parse_ability_tree` takes a card's **whole** text, all its abilities at once,
and returns `Ok` only if every one of them parses. That is worth holding onto:
a card is not the unit of work. 29866 cards with Oracle text carry 53491
newline-separated abilities between them, 64% of those abilities parse today
against 44% of whole cards, and a card with nine working abilities and one gap
fails exactly like a card with ten gaps.

Everything the harness shows you is therefore counted **per ability** — the node
list below, `debug_many`, and the `abilities parsed` line in `check.sh`. The
card count is still the goal and still the gate's ratchet, but it is not the
number that tells you whether your rule worked.

### Crates you may edit

- **`boseiju_lexer`** — words to tokens.
  - `src/lib.rs`: `preprocess` and `lex`. `lex` is greedy: for each position it
    tries the longest run of raw words first and shrinks until some token
    matches, so a multi-word token always wins over a shorter one.
  - `src/token.rs`: the `Token` enum, one variant per token family.
  - `src/token/terminal/*.rs`: tokens that carry a concrete game value (zones,
    counters, mana symbols, card names, subtypes).
  - `src/token/intermediate/*.rs`: English scaffolding and game verbs
    (prepositions, articles, `PlayerAction`, `KeywordAction`, `GameTerm`, …).
  - `src/token/tensed.rs`: `Tensed<T> { tense, token }` wraps a token with a
    `Tense` (`BaseForm`, `PastParticiple`, `PresentParticiple`, `SimplePast`,
    `ThirdPersonSingularPresent`). Rules match on the tense, so "draw" and
    "draws" are one token in two tenses, not two tokens.
  - Each token type implements `TryFrom<&LexerSpan>`, matching **lowercase**
    string literals: `"black lotus" => Ok(Self::BlackLotus { .. })`.
  - `src/epithets.rs`: generated map from full card name to its epithet-free
    form, so "Gandalf, Friend of the Shire" also matches a bare "Gandalf".

- **`boseiju_parser`** — tokens to tree.
  - `src/ability_tree.rs`: the Earley table and the parse loop. You should
    rarely need to change this.
  - `src/ability_tree/node.rs`: `ParserNode`, the enum of everything the parser
    can have on its stack. A `ParserNode::LexerToken` wraps a raw token;
    every other variant wraps a finished `boseiju_tree` node.
  - `src/ability_tree/rules.rs`: `ParserRule`, `RuleLhs`, and `default_rules()`,
    which concatenates every submodule's `rules()`.
  - `src/ability_tree/rules/**`: one module per node family, named after the
    node it builds (`deed/draw.rs` builds `DeedDrawActive`, `zone.rs` builds
    `ZoneReference`, …). This tree *is* the grammar: to find where a rule
    family lives, look for the module with that name.
  - `src/card/*`: the non-text parts of a card (type line, mana cost, colors,
    legalities, layout).

- **`boseiju_derive`** — `#[derive(Node)]`. Read-only to you, but the thing to
  reach for when adding a node: see "Use `#[derive(Node)]`" below.

- **`boseiju_tree`** — the tree types themselves.
  - `src/ability_tree/**`: the node types, mirroring the rules tree.
  - `src/lib.rs`: the `Node` trait every node implements, and the two shapes a
    node may take (a struct with children and/or data, or an enum whose
    variants each hold exactly one child). Read that doc comment before adding
    a node type.
  - `src/node_kind.rs`: `NodeKind`, the id of every node kind.

Everything else is read-only: `boseiju_bin` (the oracle that grades
you), `mtg_data` (keyword/type vocabulary), `mtg_cardbase` (the corpus),
`idris`/`idris_derive` (the `Idris` derive that gives each node its numeric id),
`boseiju_span`, `krark`, the wasm crate and the webdemo.

### How a rule works

`ParserRule` has four fields:

- `expanded: RuleLhs` — the sequence of node ids this rule consumes, built with
  `RuleLhs::new(&[ParserNode::Foo { .. }.id(), …])`. Ids come from `Idris::id()`
  on a value, so for a node whose identity does not depend on its payload the
  payload is irrelevant: `Default::default()` and
  `#[cfg(feature = "spanned_tree")] span: Default::default()`. For a lexer token
  it **does** depend on the payload — `Dot` and `Comma` are both
  `Token::ControlFlow` and have different ids — so a rule generated over a list
  of kinds needs the real value there.
- `merged: usize` — the id of the node the rule produces, same `.id()` trick.
- `reduction: fn(&[ParserNode]) -> Result<ParserNode, &'static str>` — matches
  the consumed nodes again, by pattern, and builds the result. The arm must
  mirror `expanded` exactly; the fallback is
  `_ => Err("Provided tokens do not match rule definition")`.
- `creation_loc: ParserRuleDeclarationLocation::here()` — always this.

### Write new rules with `rule!`

`expanded` and `reduction` say the same thing twice — one constructs where the
other binds — and nothing checks that they agree. When they disagree the rule
matches a sequence its reduction then rejects, and **a reduction that returns
`Err` fails the whole card**, not just that derivation. `rule!` takes the shape
once and generates both:

```rust
use boseiju_derive::rule;

rule! {
    [
        ParserNode::LexerToken(Token::KeywordAction(Tensed {
            keyword_action: mtg_data::KeywordAction::Search,
            tense,
            #[cfg(feature = "spanned_tree")]
            span,
        })),
        ParserNode::ZoneReference { zone },
    ] => ParserNode::DeedSearchActive { deed } => {
        Ok(ParserNode::DeedSearchActive { deed: /* built from zone */ })
    }
}
```

Read the list as patterns. Every binding becomes `Default::default()` on the id
side and stays a binding in the reduction; concrete values like
`keyword_action: KeywordAction::Search` are kept, because that is what decides
which id the rule is keyed on. `#[cfg(feature = "spanned_tree")]` on a field
carries to both sides, so one spelling compiles in both configurations. The
`_ => Err(...)` fallback and `creation_loc` are generated.

Two things it will not do. `..` is rejected — the id side would have to name the
fields it stands for and the macro cannot know them, so write `field_name` on
its own, which becomes `Default::default()`. And when the id depends on a value
the pattern only binds, as in a rule generated over every counter or every zone,
write that element as `<pattern> = <expression>`; `rules/zone.rs` does this and
is the model to copy.

Rules written the old way still work and most of the tree is still written that
way. Use `rule!` for new ones.

Under the `spanned_tree` feature every node also carries a `Span`, merged from
its parts (`a.span().merge(b_span)`, or `span.empty_at_start()` for an implicit
node such as the elided "you" in "draw a card"). The feature is off by default,
but `boseiju_wasm` depends on the parser with it on, so a plain
`cargo build` over the workspace unifies features and compiles it **on** — that
is why you see spans in the debug output. Both configurations must compile:
every span field and every span merge goes inside
`#[cfg(feature = "spanned_tree")]`, never outside, and the gate builds the three
crates alone to check the feature-off arms too.

**A new rule module must be registered in two places**: `mod foo;` plus an entry
in the parent's `rules()` list. Missing the second is the classic failure — the
module compiles, the rules are never consulted, and nothing happens.

You do not have to remember this. `dev/harness/rule_registration.sh` checks it,
`check.sh` runs it first, and the gate rejects an iteration that gets it wrong.

The reverse trap is still yours to watch: **28 files under `rules/`, 4099 lines
and 56 rules between them, are not in their parent's `mod` list at all** — every
submodule of `rules/imperative/`, most of
`rules/continuous_effect_kind/object_gains_abilities_rules/`, and
`rules/keyword_action.rs`. They are not compiled, so they are not even
type-checked, and a grep hit in one of them is not proof of anything. The
registration check prints the count; `--list` names them.

## Changing the tree

`boseiju_tree` is yours to change, and some fixes genuinely need it: a rule can
only produce a node that exists, and squeezing a new meaning into a node that
cannot carry it loses information silently.

Nothing read-only breaks when you do. Every consumer outside the three editable
crates walks the tree through the `Node` trait — `children()`, `node_tag()`,
`data()` — and never matches on a concrete node type: the webdemo renders
`&dyn Node`, the urza exports serialise it, and the oracle only looks at
whether `parse_card` returned `Ok`. So node shape is not load-bearing anywhere
you cannot see.

**Additive changes are yours to make.** Add a `## D-nnn` entry to
`dev/notes/DECISIONS.md` saying what and why, then make the change:

- a new node type
- a new `NodeKind` variant
- a new variant on an existing node enum
- a new child on an existing node, up to `MAX_CHILDREN_PER_NODE` (12)

**Subtractive and structural changes still need the user.** File a `## P-nnn`
entry in `dev/notes/PROPOSALS.md` with the error group and example cards, then
work around it or move on:

- removing or renaming an existing node, variant or child
- changing the meaning or order of an existing node's children, which other
  rules already depend on
- the `Node` trait itself, or raising `MAX_CHILDREN_PER_NODE`

A new node needs the same span discipline as a new rule: every span field and
every span merge inside `#[cfg(feature = "spanned_tree")]`, so both feature
configurations compile.

### Use `#[derive(Node)]`

Most of a `Node` impl is dictated by the declaration, so derive it. Adding a
variant then means **editing the enum and nothing else** — there is no
`children` arm, no `display` arm and no `Spanned` arm to keep in step, which is
where the work used to go.

```rust
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "number", label = "game state number")]
pub enum GameStateNumber {
    NumberOfPermanents(NumberOfPermanents),
    NumberOfCounters(NumberOfCounters),
}
```

- `tag` is **required**: it is the family the node belongs to ("number",
  "object", "deed"), which the type name does not say.
- `label` is what `display` writes first; it defaults to the type name as words
  (`NumberOfCounters` → "number of counters"). Copy the surrounding files on
  whether it ends in a colon — most do, a few do not.
- `kind = Ident` when the `NodeKind` variant is not the type name.
- `custom_display` when the node labels its variants rather than itself, or
  passes straight through to its child. A trait impl cannot be split in two, so
  the derive still provides `display` and forwards it to an inherent
  `fn display_node(&self, out: &mut crate::TreeFormatter<'_>)` you write.
- `no_span` when there is nothing to take a span from — an enum with a variant
  that holds no child. Then write `Spanned` by hand.

On a struct every field is a child in declaration order, `span` is skipped, and
`#[node(label = "...")]`, `#[node(data)]` and `#[node(skip)]` adjust a field.
`Box<T>` children are handled; a child whose type can reach back to its own enum
has to be boxed or the crate fails to compile with a layout cycle.

What is still hand-written, and why:

- **13 enums**, because a variant of theirs has named fields rather than one
  unnamed child — the nine `object/kind/*Kind` enums each have a bare
  `Permanent { span }`-style variant, and `CounterKind`,
  `RemovableCounterKind`, `CreatedTokenKind` and `CreatureState` are the same
  shape. The derive rejects that on purpose: a variant with named fields is a
  struct node wearing an enum's clothes. Extending the derive to accept a
  span-only variant would take this group to about four.
- **254 structs**, which are not a decision so much as unfinished work. The
  derive supports the struct shape, but nothing has been migrated through it, so
  that path is **untested**: be the first carefully. Of those, 8 would come out
  byte-identical, about 50 need a `#[node(label = "...")]` per field, and the
  rest do something the derive does not generate — `data()`, match-based
  `children`, or a `display` with `new_line` and extra labels.

Leaving one of those alone is fine. What is not fine is adding a *new* node by
copying one of them.

## How to investigate

```sh
# One card in full: the preprocessed text, the tokens and the tree.
cargo run --bin debug -- "Llanowar Elves" "{T}: Add {G}."

# Many cards, one line of verdict each. Use this to check a rule, not a loop of
# the command above -- pairs are "<name>" "<text>", as many as you like:
cargo run --release --bin debug_many -- \
  "Glare of Heresy" "Exile target white permanent." \
  "Celestial Purge" "Exile target black or red permanent."

# The shortest real cards failing on a group, straight from the corpus. This is
# the first thing to run on a group from the node list below:
cargo run --release --bin debug_many -- --group Dot 15

# More than a handful, or text with tabs/quotes you would rather not escape
# twice: one "<name><TAB><oracle text>" per line, "\n" for a line break.
cargo run --release --bin debug_many -- --file /tmp/cards.tsv --failing

# Does it compile (feature-on, because of boseiju_wasm):
cargo build

# Does it compile without spans, which the gate also checks:
cargo build -p boseiju_parser -p boseiju_lexer -p boseiju_tree

# Did it add a warning? The whole workspace is at zero, in both configurations,
# so anything these print in boseiju_parser/lexer/tree is yours. Use clippy, not
# just build: most of the lints here never show up in a plain build. About three
# minutes over boseiju_parser, so run it once, at the end.
cargo clippy --workspace --all-targets 2>&1 | grep -E '^(warning|error)'
cargo clippy --all-targets -p boseiju_parser -p boseiju_lexer -p boseiju_tree \
  2>&1 | grep -E '^(warning|error)'
# A warning in a read-only crate is not yours and you cannot fix it: one line in
# PROPOSALS.md and move on, the same as a missing mtg_data keyword.

# Did it work, over the whole corpus? Builds both configurations, then reports
# the three counts against the baseline you started from. One pass over ~30k
# cards, about five minutes; --nodes adds the new top blockers and is free.
# Run it before you stop.
dev/harness/check.sh
dev/harness/check.sh --nodes

# It leaves the whole pass in $TMPDIR/boseiju_oracle.json: one record per card
# and per ability, with the verdict on each. Anything check.sh did not print is
# a query over that rather than another corpus run -- a second, not five
# minutes:
jq -r '.cards[] | .name as $c | .abilities[]
       | select(.outcome.group == "Where")
       | "\(.length) \($c): \(.text)"' $TMPDIR/boseiju_oracle.json | sort -n | head
jq '.cards[] | select(.name == "Llanowar Elves")' $TMPDIR/boseiju_oracle.json
```

`cargo run --bin debug` with no arguments falls back to a built-in example.

`debug_many` reports each card as `ok`, `lex @<char> "<words>"`,
`parse @<char> <TokenName>`, `rule <message>` or `table`. The
`parse @<char> <TokenName>` form is the same attribution the node list below
groups by, so a card listed under a group there reads the same way here.

**Use `--group` before you read the examples in the node list.** The list prints
a handful of examples per group, one per wording, and they answer "what is this
group" but not "is my rule reaching it". `--group` gives you the *shortest*
cards failing on the same token, which are the ones a single rule can fix, and
it is how you tell what a group actually is: `Dot` at 462 abilities is not about
periods, it is "exile target white permanent." and "{2}: untap target artifact
creature." — deeds with no rule, where the parse ran to the end of the ability
and had nothing to close it with.

`--group` picks its candidates out of the last corpus pass's report and then
**re-runs each card against your build**, so the verdicts it prints are current
even when the report is not. What a stale report can do is miss a card your
change moved *into* the group, so after a change that should have pulled new
wordings in, run `check.sh` — it rewrites the report — before trusting a
`--group` list to be complete.

Run `debug_many` with `--release`. `--file` over a long list is corpus-scale
work and the debug profile makes it minutes instead of seconds.

**The tree a card prints is not reproducible, and this will waste your time if
you do not know it.** The grammar is ambiguous on purpose and the Earley table
dedupes competing derivations of the same rule over the same span by keeping
whichever was inserted first — into a `rapidhash` set, which is seeded randomly
per process. So two runs of the *same binary* on the *same card* can print two
different trees:

```sh
for i in 1 2 3 4 5 6; do
  cargo run --release --bin debug -- "Wilt" "Destroy target artifact or enchantment."     | md5sum
done     # two distinct hashes
```

How often each one wins varies from card to card — "Soul Warden" is an even
12/12 over 24 runs, others pick the same tree nineteen times in twenty. So a
handful of runs can make an ambiguous card look settled: if you are going to
rely on a tree being stable, run it twenty times, not three.

What this means in practice:

- Do not diff tree output against a tree you captured earlier and conclude your
  change moved something. Run the card several times first and see whether it is
  stable at all.
- Whether a card *parses* is not affected — only which of several equally valid
  derivations is rebuilt. The three counts are stable run to run, so `check.sh`
  is a sound oracle and tree dumps are not.
- If a card alternates between two trees, you have found an ambiguity, not a
  bug in your rule. Adding an overlapping rule is not a regression by itself;
  only a reduction that can return `Err` is, because that fails the whole card.

Your shell is allow-listed: `cargo build`, `cargo check`, `cargo fmt`,
`cargo run --bin debug`, `cargo run --release --bin debug_many`,
`dev/harness/check.sh`, `jq`, `git` (status/diff/log/show/add/commit/checkout),
and the usual read-only tools (`ls`, `cat`, `head`, `tail`, `wc`, `sed -n`,
`grep`, `rg`, `find`). Anything else is refused — that is the harness, not a mistake, so
do not retry it a different way. If you genuinely need a command that is not
there, note it in `dev/notes/PROPOSALS.md` and work around it.

The two lists at the end of this prompt are the output of a corpus run made
before your session started; the whole of that run is in
`dev/state/oracle.json`, which you can read but not write. `check.sh` is how you
find out what your change did to it: it is one command and about five minutes,
and it is the only thing that tells you whether a rule is reached at all. "It compiles" does not, and a card
run through `debug` does not either — it says the wording you thought of works,
not that nothing else broke. The gate re-runs the same corpus after you stop and
reverts the iteration if the card count dropped, so a regression you did not
look for costs the whole session.

## The two kinds of fix

Read the error lists carefully: they mix two different jobs.

**Missing tokens** are words `lex` could not match at all, and each entry comes
with the answer to "which kind is this" already worked out from the corpus:

- *a vocabulary gap* — a keyword like `storied` or `recruit` with no token at
  all. Add an arm in the right `intermediate/` or `terminal/` token file, with
  every tense the corpus uses.
- *another card's name* — the cards it blocks say "conjure a card named Mox
  Ruby" or "search for a card named Command Tower". It belongs in the matching
  `src/token/terminal/named_*.rs` table, as a lowercase literal.
- *the card's own name* — a card referring to itself in shortened form
  ("Whenever **Gandalf** enters" on "Gandalf, Friend of the Shire").
  `preprocess` should have turned it into `~`; it is an epithet-map gap, fixed
  in `src/epithets.rs`.

Trust the classification but check the examples before acting on a name: only
add one you can show another card's Oracle text actually refers to. Card names
anywhere outside those two files are rejected by the gate.

The list is filtered to words blocking at least three cards, so expect it to be
short — often two entries, sometimes none. That is not a bug and it is not an
invitation to go digging for the rest: a word blocking one card is worth one
card, and the parser list below is where the corpus actually is. If the token
list is empty, the lexer is not what is holding the corpus back.

**Missing nodes** are cards that lexed cleanly and then hit a token sequence no
rule covers. The group is named after the token the parse was *sitting on* when
it gave up, which is not the same as the thing that is missing and is often
punctuation: there is no `rules/dot.rs`, and `Dot` at 462 abilities is a set of
deeds with no rule — "exile target white permanent.", "this creature can't block
humans." — where the parse reached the end of the ability and had nothing to
close it with.

So read the examples, not the group name. They are the shortest abilities in
the group, one per wording, which are the ones a single rule can finish, and
they are shown as preprocessed text with the character the parse stopped at. Work out from them
what construction is missing, then find the module named after the node that
construction *produces*: `rules/deed/search.rs` builds `DeedSearchActive`,
`rules/zone.rs` builds `ZoneReference`. `--group` on `debug_many` gives you more
of the same cards when six is not enough to see the pattern.

The counts are flat — the biggest group is a few percent of the failures and the
next ten are within a factor of two — so there is no group whose size makes it
the obvious choice. Pick the one whose examples show you a construction you can
state as a rule.

## Invariants

- Parser code never mentions a card name or a card's exact text. Rules
  generalise over patterns. The only exceptions are the two lexer tables above.
- A rule lives in the module named after the node it produces, and is
  registered in that module's parent `rules()` list.
- Node ids always come from `ParserNode::Variant { .. }.id()`, never from a
  literal number.
- A keyword with no `mtg_data` variant is a data refresh, not grammar: note it
  in `PROPOSALS.md` in one line and move on (D-045). `mtg_data` is generated
  from Scryfall with every new set, so a hand-added variant would be reverted.
  Check first that it is really a keyword — "an enduring story" is a game
  concept the `Storied` keyword grants, and that one *is* yours.
- Read `dev/notes/DECISIONS.md` before changing a design, and log every new
  design decision there. Additive tree changes are allowed and belong in
  DECISIONS.md; subtractive ones go to PROPOSALS.md. See "Changing the tree".

## A good fix and a bad fix

Error group: `` `Search` `` (662 cards), e.g. *"search your library for a basic
land card, reveal it, put it into your hand, then shuffle."*

`search` already lexes: it is
`Token::KeywordAction(Tensed { keyword_action: mtg_data::KeywordAction::Search, .. })`.
What is missing is a rule, and `rules/deed/search.rs` is an empty stub.

Bad — makes the examples pass and nothing else:

```rust
// boseiju_lexer/src/token/terminal/named_card.rs
"search your library for a basic land card" => Ok(Self::SearchBasicLand {
    #[cfg(feature = "spanned_tree")]
    span: span.into(),
}),
```

It invents a "card name" that is not a card, buries a grammar rule in the
lexer's vocabulary table, and leaves the other 657 cards failing on the next
wording. The gate rejects it.

Good — implements the rule, in the module named after the node:

```rust
// boseiju_parser/src/ability_tree/rules/deed/search.rs
/* "search <zone> for <specified card>" is an active search deed with an implicit "you" */
ParserRule {
    expanded: RuleLhs::new(&[
        ParserNode::LexerToken(Token::KeywordAction(/* Search, BaseForm */)).id(),
        ParserNode::ZoneReference { zone: Default::default() }.id(),
        ParserNode::LexerToken(Token::EnglishPreposition(intermediate::EnglishPreposition::For {
            #[cfg(feature = "spanned_tree")]
            span: Default::default(),
        }))
        .id(),
        ParserNode::SpecifiedCard { card: Default::default() }.id(),
    ]),
    merged: ParserNode::DeedSearchActive { deed: Default::default() }.id(),
    reduction: |nodes: &[ParserNode]| match &nodes {
        &[
            ParserNode::LexerToken(Token::KeywordAction(action)),
            ParserNode::ZoneReference { zone },
            ParserNode::LexerToken(Token::EnglishPreposition(_)),
            ParserNode::SpecifiedCard { card },
        ] => Ok(ParserNode::DeedSearchActive { /* … */ }),
        _ => Err("Provided tokens do not match rule definition"),
    },
    creation_loc: ParserRuleDeclarationLocation::here(),
}
```

It names the rule it implements, it is built from nodes that already exist
(`ZoneReference` handles "your library", "that player's graveyard" and
"enchanted creature's controller's hand" alike), and it fixes cards that are not
in the examples. `rules/deed/draw.rs` and `rules/zone.rs` are the best models to
copy: both handle the implicit-"you" form and the explicit-player form as two
rules over the same node.

## Forbidden

- Editing anything outside `boseiju_parser/`, `boseiju_lexer/`, `boseiju_tree/`
  and `dev/notes/` (they are read-only anyway, the gate rejects it too)
- New `todo!()`, `unimplemented!()` or `#[ignore]`
- Swallowing an error so that a card "passes"
- Card names outside `token/terminal/named_*.rs` and `epithets.rs`
- Leaving behind a warning your diff introduced. The workspace builds and
  clippies clean in both feature configurations, so the list is empty until you
  add to it; check with the `cargo clippy` commands above before you commit.
  Silencing one with `#[allow]` counts as leaving it -- fix the cause. The one
  standing exception is `clippy::large_enum_variant`, switched off at the top of
  `boseiju_tree/src/lib.rs` because boxing those variants is a structural change
  the user has to approve (P-012); leave that `allow` where it is and do not add
  another.
