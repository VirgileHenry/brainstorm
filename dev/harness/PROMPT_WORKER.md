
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
   have some room but not a group's worth, clear a few of the build's warnings
   instead (see "The build's warnings").
6. Commit once per root cause: `fix(<area>): <the rule you implemented>`.
7. Run `dev/harness/check.sh` before you stop. It is one command and about five
   minutes, and it is the only thing that tells you whether the rule is reached
   and whether anything regressed — the gate runs the same corpus afterwards and
   reverts the iteration if the card count dropped. Put its numbers in your
   notes. It also leaves the whole pass in `$TMPDIR/boseiju_oracle.json`, one
   record per card and per ability, so any breakdown it did not print is a `jq`
   query away instead of another five minutes.
8. Append your entry to `dev/notes/NOTES.md` using the template at its top, and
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

## The build's warnings
The workspace builds clean of errors and noisy with warnings: **93 of them as of
iteration 118** -- 75 unused variables and 18 unused imports, every one in
`boseiju_parser`. They have accumulated across the run, and the cost is not the
warnings themselves but that they hide the next one: a warning your change
introduces arrives in a list nobody can scan. Treat that number as a dated
measurement, not a fact about the tree you have -- run the build and count.

Please clear some as you go, and leave none behind that you introduced yourself.

This is a request, not a requirement. The gate does not count warnings and will
not reject you for any number of them, so do not trade your fix for them: if the
rule and the cleanup both want the same turns, the rule wins. But if you have
room at the end, spend it here rather than on a second error group. **Clearing
warnings and nothing else is a perfectly good iteration** -- if the handover
points you here, or you open the build and judge the list is the most useful
thing you can fix, take it. Say so in your notes, and expect all three counters
to read zero; that is the expected result, not a stall.

Two practical notes:

- `check.sh` will not show them to you. It builds with `--quiet` and captures
  stderr, printing it only when the build *fails*. Run `cargo build --release`
  directly to see the list. Everything warning-bearing is in one crate, so any
  edit under `boseiju_parser/` makes the next build re-emit all of them.
- Fix the binding, not the diagnostic. Most of these are unused pattern bindings
  in a `rule!` left-hand side, like `span: mana_value_span` where the body merges
  a different span. The field still has to be matched, so rename the binding to
  `_mana_value_span` or match it as `span: _`. Do **not** reach for `#[allow]`,
  and do **not** delete the `#[cfg(feature = "spanned_tree")]` block to make the
  warning go away -- that drops the field from the spanned build and the reviewer
  rejects it. An unused *import* is the one case where deleting is right.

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
