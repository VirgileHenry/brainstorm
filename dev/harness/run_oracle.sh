#!/usr/bin/env bash
# Oracle: run the parser over the whole card corpus and record what is failing.
# Run from the repo root, after `cargo build --release`.
#
# One binary, one pass, one JSON file, then every report is a `jq` query over
# it. Six binaries used to do this and they asked three questions between them,
# answering each two or three times: `parse_card` is `preprocess -> lex ->
# parse_ability_tree` plus the layout checks, which is the same call
# `parse_frontier` made, so the whole-text parse was computed three times per
# iteration and the per-ability parse twice. That was about 15 minutes an
# iteration. It is now one pass of about four.
#
# Writes, nothing on stdout:
#
# - dev/state/oracle.json: every per-card and per-ability fact from the pass.
#   The source of all four files below, and what `jq` queries by hand should go
#   to. ~14 MB; a query over it takes about a second.
#
# - dev/state/missing_tokens.txt: the words the lexer could not match, ordered
#   by how many cards each one blocks and classified by where the fix belongs
#   (an epithet-map gap, a named_*.rs table entry, or a real vocabulary gap). A
#   card stuck here never reaches the parser, so these come first.
#
#   Words blocking fewer than MIN_CARDS cards are dropped. They are not
#   interesting and they are not few: this list held 26 entries and 22 of them
#   were card names from one set worth one or two cards each, which the loop was
#   pasting into every worker prompt. Iteration 62 wrote "do not spend the
#   iteration on the missing-token list" in its handover, which is the harness
#   asking the agent to ignore what the harness just told it.
#
# - dev/state/missing_nodes.txt: the top SHOWN_NODES nodes that no rule could
#   parse, ordered by how many *abilities* each one blocks, with the shortest
#   examples of each. These are abilities that lexed fine and then had no rule
#   to merge the tokens.
#
#   Per ability, not per card. parse_ability_tree takes a card's whole text at
#   once, so a card was attributed to whichever token its hardest ability died
#   on -- which is how the top twenty came to be Be, Dot, Comma, Card, And, Of:
#   punctuation and copulas, 675 groups with flat counts, nothing to act on.
#   Counted per ability the same corpus reports Where (687) and Dot (462),
#   neither of which was visible before.
#
# - dev/state/numbers.txt: cards, abilities, frontier, tab-separated. What
#   loop.sh reads instead of running three more corpus passes.
#
# - dev/state/coverage/coverage_<timestamp>.txt: the markdown coverage table.
#   Not cleaned up between iterations, so the progression stays visible.
#
# With --reuse the pass is skipped and the four files are re-rendered from the
# oracle.json that is already there. gate.sh writes one as the ratchet it reads,
# and on an accepted iteration the tree has not changed since, so the loop
# re-renders rather than measuring the same tree twice.
#
# `oracle` lives in boseiju_bin, which is read-only to agents: it changes
# nothing and measures the lexer and the parser, which they do change. It picks
# up their changes because it links against them -- that is why the loop and the
# gate rebuild before calling this.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

S=dev/state
JSON=$S/oracle.json
JQ=dev/harness/jq

# How much of each list the worker's prompt gets. The lists themselves are whole
# in oracle.json; these only decide what is rendered.
SHOWN_TOKENS=${SHOWN_TOKENS:-50}
MIN_CARDS=${MIN_CARDS:-3}
SHOWN_NODES=${SHOWN_NODES:-20}
KEPT_EXAMPLES=${KEPT_EXAMPLES:-6}

reuse=0
[[ ${1:-} == --reuse ]] && reuse=1

if (( reuse )); then
  [[ -s $JSON ]] || {
    echo "run_oracle.sh: --reuse but $JSON is missing or empty" >&2
    exit 1
  }
else
  [[ -x ./target/release/oracle ]] || {
    echo "run_oracle.sh: ./target/release/oracle is missing, run 'cargo build --release'" >&2
    exit 1
  }
  echo "Corpus pass..."
  ./target/release/oracle --out "$JSON"
fi

mkdir -p "$S/coverage"

render() {
  jq -rL "$JQ" "${@:2}" -f "$JQ/$1.jq" "$JSON"
}

render tokens --argjson shown "$SHOWN_TOKENS" --argjson min_cards "$MIN_CARDS" \
  > "$S/missing_tokens.txt"
render nodes --argjson shown "$SHOWN_NODES" --argjson kept "$KEPT_EXAMPLES" \
  > "$S/missing_nodes.txt"
render numbers > "$S/numbers.txt"
render coverage > "$S/coverage/coverage_$(date '+%Y-%m-%d_%H-%M-%S').txt"
