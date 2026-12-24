# Harness settings. Sourced by every script in dev/harness/.
# Everything runs from the repo root, inside `nix-shell dev/shell.nix`.

# Paths agents must never change, repo-relative.
#
# Every entry must exist: sandbox.sh mounts each one read-only and bubblewrap
# refuses to start on a missing path, so a typo here fails loudly instead of
# silently protecting nothing.
PROTECTED=(
  dev/harness           # the harness itself
  dev/shell.nix
  dev/README.md
  boseiju_bin           # the oracle binaries: an agent must not grade itself
  boseiju_span          # spans touch every #[cfg(spanned_tree)] block in the repo
  boseiju_wasm
  boseiju_webdemo
  idris                 # the Idris trait: node ids come from it
  idris_derive
  krark
  mtg_cardbase          # also holds data/cards.jsonl, the corpus
  mtg_data              # keyword / type / ability-word vocabulary from the rules
  Cargo.toml
  Cargo.lock
  rustfmt.toml
)

# Crates agents may edit. Everything not listed here is read-only.
#
# The three together are the minimum for one fix: a new deed needs the node type
# in boseiju_tree, the rule in boseiju_parser, and often a token in boseiju_lexer.
SRC=(boseiju_parser boseiju_lexer boseiju_tree)

# The card corpus. Gitignored, ~200 MB, fetched by mtg_cardbase/data_fetcher.py.
# loop.sh rebuilds dev/state/card_names.txt whenever this file is newer.
CORPUS=mtg_cardbase/data/cards.jsonl

# loop.sh refuses to start unless HEAD is on a branch with this prefix: it
# commits, hard-resets and cleans the working tree on every iteration.
BRANCH_PREFIX=dev

# Limits
MAX_ITERS=${MAX_ITERS:-200}        # iterations per run of loop.sh
STALL_LIMIT=${STALL_LIMIT:-8}      # stop after this many iterations with no gain in
                                   # either cards parsed or parser frontier
WORKER_TURNS=${WORKER_TURNS:-80}   # keep in sync with the Budget section of PROMPT_WORKER.md
REVIEWER_TURNS=${REVIEWER_TURNS:-30}
SESSION_TIMEOUT=${SESSION_TIMEOUT:-45m}
REVIEW_TIMEOUT=${REVIEW_TIMEOUT:-15m}
