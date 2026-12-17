# Agent harness

A loop that runs one fresh Claude Code session per iteration on the most frequent
parser errors. A gate on the host decides whether each iteration is kept.

```
dev/
├── shell.nix        your shell + harness tools (replaces the root one, or use it directly)
├── harness/         read-only to agents
│   ├── config.sh        paths, limits: edit first
│   ├── AGENT.md         architecture, investigate commands, good/bad fix: fill in
│   ├── GRAMMAR.md       domain map, read on demand: fill in
│   ├── PROMPT_WORKER.md
│   ├── PROMPT_REVIEWER.md
│   ├── run_oracle.sh    wraps your test binaries: write this
│   ├── make_task.py     baseline -> task.md
│   ├── gate.sh          accept or reject an iteration
│   ├── loop.sh          the loop
│   ├── sandbox.sh       bubblewrap jail for the agent
│   ├── setup.sh         one-time baselines
│   ├── claude-settings.json
│   └── hooks/
├── notes/           agents write here (NOTES, DECISIONS, PROPOSALS)
└── state/           gitignored, harness only: baselines, task.md, history, logs
```

Agents may change only `src/` and `dev/notes/`. Anything else (Cargo.toml included)
makes the gate reject the iteration.

## Setup

1. `nix-shell dev/shell.nix`, then `chmod +x dev/harness/*.sh dev/harness/hooks/*.sh`.
2. Edit `config.sh` (protected test paths, `SRC`) and write `run_oracle.sh`: its header
   has the JSON it must print. Check it by hand.
3. Holdout: move a random 10–20% of the corpus to `~/mtg-holdout/cards/`, outside the
   repo, and freeze it.
4. Fill in the `<…>` in `AGENT.md` (replace the good/bad fix with a real pair) and
   `GRAMMAR.md`. Seed `notes/DECISIONS.md` with decisions already made.
5. `dev/harness/setup.sh` to record the baselines.
6. Test the gate: commit a change that breaks a passing card, run
   `dev/harness/gate.sh HEAD~1`, check that it rejects and `dev/state/gate_reason.txt`.

## Run

```
nix-shell dev/shell.nix
MAX_ITERS=5 dev/harness/loop.sh       # first runs: small, read every log
dev/harness/loop.sh                   # overnight
```

Iteration numbers continue across runs. Logs: `dev/state/logs/<n>.jsonl`.

## Morning check

- `dev/state/history.jsonl`: pass counts and verdicts per iteration
- `git log --stat`
- new entries in `notes/NOTES.md`, open items in `notes/PROPOSALS.md`
- holdout vs visible pass rate (`~/mtg-holdout/baseline.json` vs `dev/state/baseline.json`):
  a widening gap means agents fit the examples instead of the rules
- update `AGENT.md` / `GRAMMAR.md` when the architecture moved or an agent keeps making
  the same mistake: one line per observed problem

## Caps

Set an API spend limit for the workspace in the Claude Console before the first
overnight run. The other limits are in `config.sh`.
