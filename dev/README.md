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
`dev/notes/`. Anything else (every `Cargo.toml` included) makes the gate reject
the iteration.

## What the oracle measures

There are no unit tests in this repo: the corpus is the test suite. Every card
from `mtg_cardbase/data/cards.jsonl` is pushed through
`boseiju_parser::parse_card`, and `boseiju_bin` reports how far it got — JSON
parsed, Oracle text lexed, fully parsed. One pass is about 20 seconds over
~30k cards.

`run_oracle.sh` writes the two lists the worker is given (`missing_tokens.txt`,
`missing_nodes.txt`) plus a timestamped coverage table. The gate's ratchet is
`card_count`, a single integer: the number of fully parsed cards, which may
never drop.

## Setup

1. `nix-shell dev/shell.nix`, then
   `chmod +x dev/harness/*.sh dev/harness/hooks/*.sh`.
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

The first thing `loop.sh` does is build `dev/state/card_names.txt` from the
corpus (a few seconds), then measure the baseline. It rebuilds the name list
whenever `cards.jsonl` is newer.

## Morning check

- `dev/state/history.jsonl`: parsed count and verdict per iteration
- `git log --stat`
- new entries in `notes/NOTES.md`, open items in `notes/PROPOSALS.md`
- `dev/state/coverage/`: the snapshots are kept, so `diff` two of them to see
  which categories moved
- a run of rejections with the same `gate_reason` means the harness is fighting
  the agent, not the agent fighting the parser — fix the harness
- update `AGENT.md` when the architecture moved or an agent keeps making the
  same mistake: one line per observed problem

Merge what you want with `git log --stat <your-branch>..<the loop's branch>`,
then delete the loop's branch.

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

## Caps

Each iteration is two API calls: the worker session and the reviewer. Set a
spend limit for the workspace in the Claude Console before the first overnight
run. The other limits are in `config.sh`.
