# Agent harness

A loop that runs one fresh Claude Code session per iteration against the parser
errors that block the most cards. A gate on the host decides whether each
iteration is kept.

```
dev/
├── shell.nix        your shell + harness tools (use it directly, or alongside the root one)
├── harness/         read-only to agents
│   ├── config.sh              paths and limits: edit first
│   ├── AGENT.md               architecture, investigate commands, good/bad fix
│   ├── PROMPT_WORKER.md       the worker's task
│   ├── PROMPT_REVIEWER.md     the reviewer's task
│   ├── run_oracle.sh          full corpus run -> the two error lists + a coverage snapshot
│   ├── check.sh               the agent's own corpus run: build + the three counts
│   ├── rule_registration.sh   is every rule module actually consulted?
│   ├── gate.sh                accept or reject an iteration
│   ├── loop.sh                the loop
│   ├── sandbox.sh             bubblewrap jail for the agent
│   ├── claude-settings.json   permissions and hooks for the agent's session
│   ├── name_check_allow.txt   game terms that are also card names (gate step 3)
│   └── hooks/
├── notes/           agents write here (NOTES, DECISIONS, PROPOSALS)
└── state/           gitignored, harness only: error lists, baseline, history, logs
```

Agents may change only `boseiju_parser/`, `boseiju_lexer/`, `boseiju_tree/` and
`dev/notes/`. `boseiju_derive/` is read-only alongside `idris_derive/`: it
generates the `Node` impls and the parser rules, so it is the grammar once
removed. Anything else (every `Cargo.toml` included) makes the gate reject
the iteration.

## What the oracle measures

There are no unit tests in this repo: the corpus is the test suite. Every card
from `mtg_cardbase/data/cards.jsonl` is pushed through
`boseiju_parser::parse_card`, and `boseiju_bin` reports how far it got — JSON
parsed, Oracle text lexed, fully parsed. One pass is about 20 seconds over
~30k cards.

`run_oracle.sh` writes the two lists the worker is given (`missing_tokens.txt`,
`missing_nodes.txt`) plus a timestamped coverage table. `check.sh` is the same
measurement run on demand, from inside the session: the agent used to be told not
to run the corpus at all, so it had no way to know whether its rule was reached
or whether it had broken something, and found out by being reverted. It writes
nothing — `dev/state` is read-only in the sandbox — and the binaries it calls
live in `boseiju_bin`, so a session can read the score without being able to
touch the scorer.

### The three numbers

The gate's ratchet is `card_count`, a single integer: the number of fully parsed
cards, which may never drop. It does not have to rise — a zero-gain iteration is
accepted.

It has to be the ratchet, and it is a bad thing to watch. A card's Oracle text is
usually several abilities and `parse_ability_tree` takes all of them at once, so
the count is all-or-nothing over a unit that is rarely atomic: 29866 cards with
Oracle text carry 53491 abilities between them, only 40% of cards are a single
ability, and a card with nine working abilities and one gap scores exactly like a
card with ten gaps. The effect compounds — with a mean of 1.87 abilities per
card, 18% of cards parsing is roughly 42% of abilities parsing raised to the
1.87. The number everyone was watching moved like the *square* of the number the
work was changing, so most iterations read as stalls.

So the loop tracks two more:

- **`ability_count`** — how many of the corpus's abilities parse on their own.
  Eight times the resolution of the card count and the one to read. Fixing one
  construction moves it the same day.
- **`parse_frontier`** — for every card, how far into its text the pipeline got,
  summed. Moves even when no ability finished, which is what happens when the
  construction you fixed sits in front of another gap in the same ability.

The three are not interchangeable. `card_count` is the goal and the ratchet; the
other two are heuristics, and they are only wired to the stall counter — an
iteration counts as progress if *any* of the three improved, and neither of the
last two can accept something `card_count` rejects. `parse_frontier` reads
positions out of error values that live in agent-editable code, and
`ability_count` rests on splitting text into abilities by line, which is an
approximation: a modal spell's modes are folded back into their lead-in, but a
Saga's chapters and a leveler's level blocks are counted separately. That is
fine for a progress signal, which only has to be monotonic and fine-grained, and
it is exactly why neither one is allowed to decide a verdict.

This also fixed the error lists. A card used to be attributed to whichever token
its *hardest* ability died on, which is how the top of `missing_nodes.txt` came
to be `Be`, `Dot`, `Comma`, `Card`, `And`, `Of` — 675 groups with flat counts and
nothing a session could act on. Counted per ability, the same corpus reports
`Colons` (585 abilities: planeswalker loyalty abilities and "discard a card:
add {B}") and `SagaChapterNumber` (467: "ii — scry 2"), neither of which was
visible at all before.

## Setup

1. `nix-shell dev/shell.nix`, then
   `chmod +x dev/harness/*.sh dev/harness/hooks/*.sh`.
   Check that git has an identity: `git config user.name` and
   `git config user.email` must both print something. The agent commits from
   inside the sandbox, and a sandbox that cannot commit fails every iteration at
   the last step. `loop.sh` checks this before the first iteration.
2. Fetch the corpus if you don't have it: `python3 mtg_cardbase/data_fetcher.py`.
3. Read `config.sh`. Every path in `PROTECTED` must exist — `sandbox.sh` mounts
   each one read-only and bubblewrap refuses to start on a missing path, which
   is deliberate: no silently missing protection.
4. Check `run_oracle.sh` by hand once:
   `cargo build --release && dev/harness/run_oracle.sh`, then look at
   `dev/state/missing_tokens.txt` and `dev/state/missing_nodes.txt`.
5. Seed `notes/DECISIONS.md` with the decisions already made.
6. Branch: `git switch -c <BRANCH_PREFIX><something>`, e.g. `dev-$(date +%F)`
   with the current `BRANCH_PREFIX=dev`. `loop.sh` refuses to run on a branch
   that doesn't start with that prefix, because it commits to HEAD and
   hard-resets the working tree on every rejection.
7. Test the gate: commit a change that breaks a passing card, run
   `dev/harness/gate.sh HEAD~1`, check that it rejects and read
   `dev/state/gate_reason.txt`.

## Run

```
nix-shell dev/shell.nix
git switch -c dev-$(date +%F)          # must start with BRANCH_PREFIX
MAX_ITERS=5 dev/harness/loop.sh        # first runs: small, read every log
dev/harness/loop.sh                    # overnight
```

Iteration numbers continue across runs. Logs: `dev/state/logs/<n>.jsonl`.

To stop it:

```
Ctrl-C                   kill the running session and exit without grading it
Ctrl-C twice             force, immediately
touch dev/state/STOP     stop at the next safe point, from any other terminal
```

A Ctrl-C leaves the working tree exactly as the session left it, so you can look
at what it was doing. `loop.sh` needs a clean tree to start, so commit it or
`git reset --hard && git clean -fd` before the next run.

The first thing `loop.sh` does is build `dev/state/card_names.txt` from the
corpus (a few seconds), then measure the baseline. It rebuilds the name list
whenever `cards.jsonl` is newer.

## Morning check

- `dev/state/history.jsonl`: card count, ability count, frontier, verdict and
  review state per iteration. `"review":"inconclusive"` means the gate accepted it without a
  review because the reviewer never answered — read that diff yourself:
  `jq -r 'select(.review=="inconclusive") | .iter' dev/state/history.jsonl`
- `git log --stat`
- new entries in `notes/NOTES.md`, open items in `notes/PROPOSALS.md`
- `grep -c 'wrote this entry, not the session' dev/notes/NOTES.md`: how many
  iterations were cut off at the turn ceiling. A run of them means the work is
  costing more turns than `WORKER_TURNS` allows, not that the agents are lost
- `dev/state/coverage/`: the snapshots are kept, so `diff` two of them to see
  which categories moved
- `dev/state/review_reasons.txt` and `dev/state/logs/<n>.review.jsonl`: what the
  reviewer actually said, and the session it said it in. The reasons are also
  copied into the rejection entry in `NOTES.md` and handed to the next worker
- a run of rejections with the same `gate_reason` means the harness is fighting
  the agent, not the agent fighting the parser — fix the harness. This has
  happened: iterations 1-3 each wrote a good fix and each was rejected for
  "uncommitted changes left", because the sandbox had no git identity and no
  agent could commit at all. Check `gate_reason` before you read the diff.
- update `AGENT.md` when the architecture moved or an agent keeps making the
  same mistake: one line per observed problem

Merge what you want with `git log --stat <your-branch>..<the loop's branch>`,
then delete the loop's branch.

## The rule-registration check

A rule module has to appear twice: `mod foo;` in its parent and `foo::rules()`
in that parent's `rules()` list. Miss the second and the module compiles, links,
type-checks and is never consulted — no warning, no dead-code lint, nothing.
`AGENT.md` calls it the classic failure and used to ask the reviewer to catch it
by eye.

`rule_registration.sh` checks it instead. `check.sh` runs it first, before the
corpus, because it is the one failure a corpus run cannot distinguish from "the
rule covers a wording nothing uses". The gate rejects on it.

It also reports the reverse trap, which turned out to be larger than anyone
seems to have noticed: **28 files under `rules/`, 4099 lines and 56 rules
between them, are not in their parent's `mod` list at all.** Every submodule of
`rules/imperative/`, most of
`rules/continuous_effect_kind/object_gains_abilities_rules/`, and
`rules/keyword_action.rs`. Not being in the module tree, they are not compiled
and not type-checked, so they have had years to rot. That is reported and does
not fail the gate — it is a standing fact about the tree, not something an
iteration broke — but it is worth a decision: revive them or delete them.
`dev/harness/rule_registration.sh --list` names them.

## The card-name check

Gate step 3 enforces "no card names in parser code". Card names are legitimate
in exactly two files, both in the lexer: the `token/terminal/named_*.rs` tables
(names other cards' Oracle texts refer to) and `epithets.rs` (the generated
short-name map). Those two are excluded from the check.

`card_names.txt` holds **multi-word** names only, minus anything listed in
`mtg_data/data/*.txt`, and the check only scans added **string literals**. That
is not cosmetic: a substring match over whole added lines against all 38k names
matches 1777 distinct names in the current parser source — `elf` inside `self`,
`rat` inside `iterator`, `imp` inside `impl` — and would reject every iteration.
Scoping it this way leaves 3 known collisions, which live in
`name_check_allow.txt`; add a line there when a legitimate term trips it.

The other half of the invariant — that a name added to a `named_*.rs` table is
one another card actually refers to — is not enforced here. Checking it would
mean re-running `preprocess` over the corpus (post-`preprocess` entries contain
`~` and have commas stripped, so a raw corpus grep gives false rejections). It is
stated in `AGENT.md` and checked by the reviewer instead.

## The handover chain

Every session is handed the previous one's "Next iteration should" paragraph as
its starting target. `loop.sh` extracts it with an `awk` that takes the **last**
such block in `NOTES.md`, so the chain only advances when a session writes an
entry.

`require_notes.sh` makes sure it does — but it is a `Stop` hook, and a session
killed at the `WORKER_TURNS` ceiling never reaches `Stop`. It writes nothing,
the last block does not move, and the next session opens on a target that has
already been worked. In the first 64 iterations that happened 38 times, and the
runs were long:

```
iteration 14's handover -> handed to 17 consecutive sessions (15-31)
iteration 36's handover -> handed to  8 sessions (37-44)
iteration 62's handover -> handed to  2 sessions (63, 64)
```

Several of those sessions independently rediscovered the same fix, and the 62-64
run is what the turn-budget and reviewer changes below were written for.

So the loop now writes a stub entry itself whenever a session ended on
`error_max_turns` without writing one: the commits it managed to make, the last
thing it said before it was cut off, and the target it had been given, repeated
with a warning that it is unverified. The commit is
`harness: handover stub for iteration <n>, which ran out of turns`.

A stub is a record, not a handover — the session is gone and cannot tell you
what it learned. Treat a run of them as the signal it is: if several iterations
in a row end this way, the work in front of the agents costs more turns than
they are given, and the fix is in `config.sh`, not in the prompt.

## What survives a rejection

A rejected iteration is hard-reset away, with two exceptions.

An *unanswered* review is not a rejection. Six of the first 30 rejections were
the reviewer running out of turns on code that had already passed every
mechanical check, and twice that cost a whole extra iteration to re-land what
had been reverted. The gate now retries the review once, telling the reviewer to
work from the diff, and if it still does not answer the iteration is accepted and
flagged `inconclusive` for you instead of thrown away.


`dev/notes/` is restored wholesale afterwards, so `NOTES.md`, `DECISIONS.md` and
`PROPOSALS.md` all outlive the code that was reverted. They have to: PROPOSALS is
a worker's only channel to you, DECISIONS is how the next worker learns which
designs are already settled, and NOTES is the handover. Earlier only NOTES.md
survived, and two iterations filed the same proposal into a file that was wiped
each time. One consequence: nothing enforces that a worker only *appends* to
these, so an iteration could in principle rewrite them — `git log -p dev/notes/`
if an entry you remember goes missing.

Uncommitted changes are committed rather than discarded. A session that forgot
`git commit` used to lose everything it wrote to a bookkeeping slip; now the
harness commits the leftovers as `wip(iter <n>): …` and lets the gate judge the
code. Every other check still applies to the result.

## Caps

Each iteration is two API calls: the worker session and the reviewer. Set a
spend limit for the workspace in the Claude Console before the first overnight
run. The other limits are in `config.sh`.

`WORKER_TURNS` is the one worth watching. It was 80 and 43 of the first 64
iterations died at it; it is 140 now, which costs more per iteration and wastes
much less:

```
worker stopped cleanly   21 iterations   81% accepted   1493 cards gained
worker hit the ceiling   43 iterations   40% accepted   1211 cards gained
```

`hooks/turn_budget.sh` warns the session at 70% and again at 85% of that budget,
so it stops on its own terms rather than being cut off. It counts tool calls,
not turns — a PostToolUse hook is the only per-step event there is — so the
count runs slightly ahead of the real turn number and the warnings land early.
That is deliberate: stopping a little early costs one fix, being cut off costs
the fix *and* the handover.
