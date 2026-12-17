# Harness settings. Sourced by every script in dev/harness/. Edit for your repo.

# Paths agents must never change (relative to the repo root).
# Add the directories that hold your test binaries and corpus.
PROTECTED=(dev/harness dev/shell.nix tests)

# Where agents are allowed to work.
SRC=src

# Holdout corpus: outside the repo, never visible to agents.
HOLDOUT=${HOLDOUT:-$HOME/mtg-holdout}

# Limits
MAX_ITERS=${MAX_ITERS:-200}      # iterations per run of loop.sh
STALL_LIMIT=${STALL_LIMIT:-8}    # stop after this many iterations with no gain
WORKER_TURNS=80                  # keep in sync with PROMPT_WORKER.md
REVIEWER_TURNS=30
SESSION_TIMEOUT=45m
REVIEW_TIMEOUT=15m
