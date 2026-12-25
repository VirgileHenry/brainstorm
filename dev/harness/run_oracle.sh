#!/usr/bin/env bash
# Oracle: run the parser over the whole card corpus and record what is failing.
# Run from the repo root, after `cargo build --release`.
#
# Writes three files, nothing on stdout:
#
# - dev/state/missing_tokens.txt: the words the lexer could not match, ordered by
#   how many cards each one blocks and classified by where the fix belongs (an
#   epithet-map gap, a named_*.rs table entry, or a real vocabulary gap). A card
#   stuck here never reaches the parser, so these come first.
#
#   Words blocking fewer than --min-cards cards are dropped. They are not
#   interesting and they are not few: this list held 26 entries and 22 of them
#   were card names from one set worth one or two cards each, which the loop was
#   pasting into every worker prompt. Iteration 62 wrote "do not spend the
#   iteration on the missing-token list" in its handover, which is the harness
#   asking the agent to ignore what the harness just told it.
#
# - dev/state/missing_nodes.txt: the top 20 nodes that no rule could parse,
#   ordered by how many *abilities* each one blocks, with the shortest examples
#   of each. These are abilities that lexed fine and then had no rule to merge
#   the tokens.
#
#   Per ability, not per card. parse_ability_tree takes a card's whole text at
#   once, so a card was attributed to whichever token its hardest ability died
#   on -- which is how the top twenty came to be Be, Dot, Comma, Card, And, Of:
#   punctuation and copulas, 675 groups with flat counts, nothing to act on.
#   Counted per ability the same corpus reports Colons (585: planeswalker
#   loyalty abilities, "discard a card: add {B}") and SagaChapterNumber (467:
#   "ii — scry 2"), neither of which was visible before.
#
# - dev/state/coverage/coverage_<timestamp>.txt: the markdown coverage table.
#   Not cleaned up between iterations, so the progression stays visible.
#
# The three binaries live in boseiju_bin, which is read-only to agents: they
# change the lexer and the parser, the binaries only measure them. They do pick
# up parser changes, because they link against it — that is why the loop and the
# gate rebuild before calling this.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

for bin in most_required_tokens most_required_nodes card_coverage; do
  [[ -x ./target/release/$bin ]] || {
    echo "run_oracle.sh: ./target/release/$bin is missing, run 'cargo build --release'" >&2
    exit 1
  }
done

mkdir -p dev/state/coverage

# Each of these is a full pass over ~30k cards, about 20s wall each.
echo "Coverage for missing tokens..."
./target/release/most_required_tokens 50 --min-cards 3 > dev/state/missing_tokens.txt
echo "Coverage for missing nodes..."
./target/release/most_required_nodes 20 > dev/state/missing_nodes.txt
echo "Total card coverage..."
./target/release/card_coverage > "dev/state/coverage/coverage_$(date '+%Y-%m-%d_%H-%M-%S').txt"
