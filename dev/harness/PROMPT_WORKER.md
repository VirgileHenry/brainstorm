
# Your task this session

You are one iteration of an automated loop. After you stop, the harness checks
your work and a fresh session starts with a new error list. You do NOT need to
fix everything.

## Inputs
- The handover from the previous iteration, if there is one: where it stopped
  and what it judged to come next. Start there.
- Why the previous iteration was rejected, if it was: the gate's reason and the
  reviewer's own words. Its code is not in the tree you have, so if you take the
  same target you are writing that diff again — read what was wrong with it
  first.
- The two lists at the end of this prompt: the tokens and the nodes blocking the
  most cards, most blocking first.
- `dev/notes/DECISIONS.md`, `dev/notes/PROPOSALS.md`, and the last few entries of
  `dev/notes/NOTES.md`. All three survive a rejected iteration, so they are the
  memory of everything tried before you.

## Procedure
1. Read the inputs.
2. Take the handover's target if there is one, otherwise the top group. Decide
   which of the two kinds of fix it is (see "The two kinds of fix" above) before
   you write anything.
3. Investigate with the commands in "How to investigate". Find the root cause and
   fix it as a general rule, never per card (see "A good fix and a bad fix").
4. Check it compiles, and run the cards you were given through
   `cargo run --release --bin debug_many -- "<name>" "<text>" ...` to confirm the
   fix does what you think. Use `cargo run --bin debug` on one card when you need
   the tokens and the tree.
5. Take the next group only if you still have clear room (see "Budget"). If you
   have some room but not a group's worth, clear a warning or two instead (see
   "Warnings: the tree is at zero, and it stays there").
6. Commit once per root cause: `fix(<area>): <the rule you implemented>`.
7. Check you added no warnings, with the two `cargo clippy` commands in
   "Warnings: the tree is at zero, and it stays there". The tree is at zero, so
   anything either command prints is yours. Do this before `check.sh`, while you
   still have the turns to fix it.
8. Run `dev/harness/check.sh` before you stop. It is one command and about five
   minutes, and it is the only thing that tells you whether the rule is reached
   and whether anything regressed — the gate runs the same corpus afterwards and
   reverts the iteration if the card count dropped. Put its numbers in your
   notes. It also leaves the whole pass in `$TMPDIR/boseiju_oracle.json`, one
   record per card and per ability, so any breakdown it did not print is a `jq`
   query away instead of another five minutes.
9. Append your entry to `dev/notes/NOTES.md` using the template at its top, and
   commit it. Put real care into "Next iteration should": it is handed to the
   next session as its starting target, so it is the single most useful thing
   you leave behind.

## Budget
Your session is killed after 140 assistant turns. Killed, not asked to stop:
there is no final turn, so anything uncommitted is lost and your NOTES entry is
never written. The harness then records a stub for you and hands the next
session the same target you were given, which is how several iterations in a row
have ended up repeating each other's work.

You do not have to track the count yourself. The harness tells you twice:

- at ~70%, a notice that says start nothing new
- at ~85%, a notice that arrives attached to a tool result and reads like an
  error but is not one. It means stop writing code *now*.

Act on the first one. Finish the fix in progress, or revert it with
`git checkout -- .` if it can't be finished cleanly, then commit and write your
notes. A clean stop with one fix beats a half-done second one — measured over
the first 64 iterations, sessions that stopped cleanly were accepted 81% of the
time and sessions cut off at the ceiling 40% of the time.

The same applies to context: if you are running low, the notes matter more than
the next rule.

## Progress is not only "a card now parses"
A card parses only when every one of its abilities does, and most cards have two
or more — so fixing a real blocker usually leaves the card failing, on the next
one. That is the normal shape of this work, not a failure, and the harness
measures it: besides the card count it tracks how many *abilities* parse (eight
times the resolution) and how far into them the parser gets. An iteration that
moves a whole error group one step forward and gains no fully-parsed cards is a
good iteration.

So pick the fix that unblocks the most abilities, not the one most likely to
complete a card this session, and say in your notes which blocker is next.
`check.sh` prints all three numbers; quote them. (Eight times the resolution is
how it used to read; it is nearer four today — 64% of abilities parse against
44% of cards — because the gap narrows as the card count climbs.)

## If the right fix needs a design change
Additive tree changes are yours to make: a new node type, a new `NodeKind` or
node-enum variant, a new child on a node. Log a `## D-nnn` entry in
`dev/notes/DECISIONS.md` and go ahead — see "Changing the tree" above.

Subtractive or structural ones are not: removing or renaming a node, changing an
existing node's children, touching the `Node` trait. Add those to
`dev/notes/PROPOSALS.md` with evidence — the error group, example cards, and why
the current design blocks the fix — then make the best clean local fix, or skip
the group. The user reviews proposals; they survive a rejected iteration, so
check whether yours is already filed before writing it again.

## Warnings: the tree is at zero, and it stays there

As of the cleanup of 2026-12-29 the workspace emits **no warnings at all** --
not from `cargo build`, and not from `cargo clippy` either, in both feature
configurations. That is a new state. For most of this run the build carried a
standing pile (93 of them at iteration 118, all in `boseiju_parser`), workers
were asked to chip away at it, and the number is now zero.

**So the rule is no longer "clear some". It is: leave none behind.**

A warning your change introduces is now the only warning in the list, which
makes it impossible to miss and trivial to attribute -- that is the whole value
of being at zero, and one careless iteration spends it. Check before you stop:

```sh
# Warnings, both configurations -- the same split as the two build commands,
# feature-on via boseiju_wasm and feature-off over the three crates. Prints
# nothing when the tree is clean.
cargo clippy --workspace --all-targets 2>&1 | grep -E '^(warning|error)'
cargo clippy --all-targets -p boseiju_parser -p boseiju_lexer -p boseiju_tree \
  2>&1 | grep -E '^(warning|error)'
```

Anything either prints under `boseiju_parser/`, `boseiju_lexer/` or
`boseiju_tree/` is yours to fix. A warning in a read-only crate is not: note it
in `PROPOSALS.md` in one line and move on, the same as a missing `mtg_data`
keyword.

Run `cargo clippy`, not just `cargo build`. Nearly every warning the cleanup
removed was a clippy lint that a plain build never prints, so "it built quiet"
is not evidence of anything. Note that clippy over `boseiju_parser` takes about
three minutes, so run it once at the end rather than per edit, and run it
*before* `check.sh` -- if it finds something you want to know while you still
have turns to fix it.

Fix the cause, not the diagnostic:

- Most unused-binding warnings here are unused pattern bindings in a `rule!`
  left-hand side, like `span: mana_value_span` where the body merges a different
  span. The field still has to be matched, so rename the binding to
  `_mana_value_span` or match it as `span: _`.
- An unused *import* is the one case where deleting is right.
- Do **not** reach for `#[allow]`, and do **not** delete the
  `#[cfg(feature = "spanned_tree")]` block to make a warning go away -- that
  drops the field from the spanned build, and the reviewer rejects it.
- One lint is switched off on purpose: `clippy::large_enum_variant`, at the top
  of `boseiju_tree/src/lib.rs`. Boxing those variants is a structural tree
  change, so it is filed as P-012 and is the user's call. Leave that `allow`
  alone; it is not a precedent for adding another.

The gate still does not count warnings, so this will not get you reverted on its
own. The reviewer does read for it, and a diff that adds warnings is a diff that
was not checked before it was committed.

If you find a warning you did not introduce, clear it -- that is a good use of
leftover turns, and **clearing warnings and nothing else is still a perfectly
good iteration**. Say so in your notes and expect all three counters to read
zero; that is the expected result, not a stall. But the floor is your own diff:
whatever else you do, do not hand the next session a list to scan.

## Rules
- Leaving errors unfixed is fine. Leaving code broken or half-changed is not.
- There are no unit tests in this repo. The corpus is the test suite — so "it
  compiles" is not evidence that a rule does the right thing. Check the wordings
  you meant to fix with `debug_many`, then check the corpus with `check.sh`.
- After you stop, a gate re-runs the full corpus. It rejects: a build failure,
  any drop in the number of cards that parse, any change outside
  `boseiju_parser/`, `boseiju_lexer/`, `boseiju_tree/` and `dev/notes/`, a card
  name added outside the two lexer name tables, new
  `todo!`/`unimplemented!`/`#[ignore]`, and rewritten history. A second model
  then reviews your diff and can reject it for special-casing the examples.
  It does **not** reject you for a zero-gain iteration: the count may not drop,
  but it does not have to rise.
- Commit your work anyway. If you leave changes uncommitted the harness commits
  them for you rather than lose them, but then they arrive at the gate as one
  undescribed lump instead of one commit per root cause.
