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
  boseiju_derive        # #[derive(Node)] and rule!: these generate the shape of
                        # every node and every new rule, so they are the parser's
                        # grammar once removed. Same standing as idris_derive.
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

# Assistant turns per worker session. Keep in sync with the Budget section of
# PROMPT_WORKER.md, which quotes it.
#
# This was 80, and 80 was too few: 43 of the first 64 iterations were killed at
# the ceiling. The split in what that costs is stark --
#
#   worker stopped cleanly   21 iterations   81% accepted   1493 cards
#   worker hit the ceiling   43 iterations   40% accepted   1211 cards
#
# -- because a session cut off mid-change leaves the tree half-edited, which the
# reviewer rightly rejects, and writes no handover, so the next session repeats
# its work. The turns go to mechanical fan-out: iteration 63 spent 38 of its 80
# on Edit calls spreading one new node variant across five enums, and died
# before the rules. The derive and the rule! macro are the real fix for that;
# this is the floor under it.
#
# Exported so hooks/turn_budget.sh, which sources this file from inside the
# session, reads the same number the loop passed to --max-turns.
export WORKER_TURNS=${WORKER_TURNS:-140}

# Turns for the reviewer. 30 was not enough for a 600-line diff: 6 of the first
# 30 rejections were the reviewer running out of turns on correct code, which
# cost two whole iterations of re-landing (61 re-landed 60, 63 re-landed 62 and
# then ran out of turns itself). gate.sh no longer treats exhaustion as a
# rejection either, but the budget was genuinely short.
REVIEWER_TURNS=${REVIEWER_TURNS:-60}

# Wall-clock ceiling per worker session. 60m was too close: sessions used to run
# 7-13 minutes, but once WORKER_TURNS went to 140 they settled at 43-58 (iteration
# 101 took 58 minutes, 105 took 57). A session killed by `timeout` gets no final
# turn, so it never reaches the Stop hook and writes no handover -- the same loss
# the turn ceiling used to cause, for the same reason. 90m restores the headroom.
#
# Note that this timer does not advance while the host is suspended: iteration 102
# spanned 4h34 of wall clock across an s2idle suspend and was not killed.
SESSION_TIMEOUT=${SESSION_TIMEOUT:-90m}
REVIEW_TIMEOUT=${REVIEW_TIMEOUT:-20m}
