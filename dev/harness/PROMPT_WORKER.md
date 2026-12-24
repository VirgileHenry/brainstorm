
# Your task this session

You are one iteration of an automated loop. After you stop, the harness checks
your work and a fresh session starts with a new error list. You do NOT need to
fix everything.

## Inputs
- The two lists at the end of this prompt: the tokens and the nodes blocking the
  most cards, most blocking first. They are this iteration's task.
- `dev/notes/DECISIONS.md`, and the last few entries of `dev/notes/NOTES.md`.

## Procedure
1. Read the inputs.
2. Take the top group. Decide which of the two kinds of fix it is (see "The two
   kinds of fix" above) before you write anything.
3. Investigate with the commands in "How to investigate". Find the root cause and
   fix it as a general rule, never per card (see "A good fix and a bad fix").
4. Check it compiles, and run the one card you were given through
   `cargo run --bin debug -- "<name>" "<oracle text>"` to confirm the fix does
   what you think.
5. Take the next group only if you still have clear room (see "Budget").
6. Commit once per root cause: `fix(<area>): <rule> (+N cards)`.
7. Append your entry to `dev/notes/NOTES.md` using the template at its top, and
   commit it. Leave no uncommitted changes.

## Budget
Your session ends after 80 assistant turns. Once you have used about 70% of your
turns or context, start nothing new: finish the fix in progress, or revert it
with `git checkout -- .` if it can't be finished cleanly. Then commit and write
your notes. A clean stop with one fix beats a half-done second one.

## If the right fix needs a design change
Don't make it. Add it to `dev/notes/PROPOSALS.md` with evidence: the error
group, example cards, and why the current design blocks the fix. The user
reviews these. Then make the best clean local fix, or skip the group.

## Rules
- Leaving errors unfixed is fine. Leaving code broken or half-changed is not.
- There are no unit tests in this repo. The corpus is the test suite, and the
  harness runs it after you stop — so "it compiles" is not evidence that a rule
  does the right thing. Check with the debug binary.
- After you stop, a gate re-runs the full corpus. It rejects: a build failure,
  any drop in the number of cards that parse, any change outside
  `boseiju_parser/`, `boseiju_lexer/`, `boseiju_tree/` and `dev/notes/`, a card
  name added outside the two lexer name tables, new
  `todo!`/`unimplemented!`/`#[ignore]`, rewritten history, and uncommitted
  changes. A second model then reviews your diff and can reject it for
  special-casing the examples.
