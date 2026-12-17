
# Your task this session

You are one iteration of an automated loop. After you stop, the harness checks
your work and a fresh session starts with a new error list. You do NOT need to
fix everything.

## Inputs
- dev/state/task.md: the 100 most frequent error groups across the corpus, with
  counts and example cards, most frequent first.
- dev/notes/DECISIONS.md and the last 5 entries of dev/notes/NOTES.md.

## Procedure
1. Read the inputs.
2. Take the top group. Skip groups listed under "Stuck": Hippo handles those.
3. Investigate with the commands in "How to investigate". Find the root cause
   and fix it as a general rule, never per card (see "A good fix and a bad fix").
4. Run the tests for the area you touched.
5. Take the next group only if you still have clear room (see "Budget").
6. Commit once per root cause: `fix(<area>): <rule> (+N cards)`.
7. Append your entry to dev/notes/NOTES.md using the template at its top, and
   commit it. Leave no uncommitted changes.

## Budget
Your session ends after 80 tool calls. Once you have used about 70% of your
tool calls or context, start nothing new: finish the fix in progress, or revert
it with `git checkout -- .` if it can't be finished cleanly. Then commit and
write your notes. A clean stop with one fix beats a half-done second one.

## If the right fix needs a design change
Don't make it. Add it to dev/notes/PROPOSALS.md with evidence: error kinds,
example cards, and why the current design blocks the fix. Hippo reviews these.
Then make the best clean local fix, or skip the group.

## Rules
- Leaving errors unfixed is fine. Leaving code broken or half-changed is not.
- After you stop, a gate re-runs the full corpus plus cards you cannot see. It
  rejects any regression, any change outside src/ and dev/notes/, card names in
  src/, new todo!/unimplemented!/#[ignore], rewritten history, and uncommitted
  changes.
