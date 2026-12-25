#!/usr/bin/env bash
# Did it work? Builds both feature configurations, runs the corpus, and compares
# against the baseline the iteration started from.
#
#   dev/harness/check.sh                 build + the three counts        (~2 min)
#   dev/harness/check.sh --nodes         ... and the top blockers        (~2.5 min)
#   dev/harness/check.sh --nodes 40      ... showing 40 of them
#
# This is for the agent, and it is new. A session used to have no way to find
# out whether its rule had done anything: AGENT.md told it not to run the corpus
# ("a ~20s pass over 30k cards"), so it verified by running single cards through
# `debug` one turn at a time, guessed, stopped, and found out fifteen minutes
# later by being reverted. A regression it could have seen in 30 seconds cost a
# whole iteration instead.
#
# 20 seconds was never the real objection -- 28 on this machine, against a
# session that spends ten minutes. The objection was that the agent must not be
# able to grade itself, and that still holds: the binaries this calls live in
# boseiju_bin, which is mounted read-only, so a session can read the score and
# cannot touch the scorer.
#
# Writes nothing. dev/state is read-only inside the sandbox, which is why the
# numbers go to stdout and the blocker list is printed rather than refreshed.

set -uo pipefail
cd "$(git rev-parse --show-toplevel)"

source dev/harness/config.sh

S=dev/state

show_nodes=0
shown=20
while (( $# )); do
  case "$1" in
    --nodes)
      show_nodes=1
      if [[ ${2:-} =~ ^[0-9]+$ ]]; then shown=$2; shift; fi
      ;;
    -h|--help)
      sed -n '2,7p' "$0" | sed 's/^# \?//'
      exit 0
      ;;
    *)
      echo "check.sh: unknown argument '$1'" >&2
      exit 1
      ;;
  esac
  shift
done

# Both configurations, because only one of them is what you were compiling.
#
# A plain workspace build unifies features and turns spanned_tree *on* (via
# boseiju_wasm), so every #[cfg(not(feature = "spanned_tree"))] arm in your diff
# is uncompiled until the second build below. The gate runs both; five of the
# first 30 rejections were "build failed", and finding that out here costs 20
# seconds rather than an iteration.
echo -n "build, spanned_tree on (the workspace) ... "
if ! cargo build --release --quiet 2>/tmp/check_build_on.txt; then
  echo "FAILED"
  echo
  sed 's/^/  /' /tmp/check_build_on.txt
  exit 1
fi
echo "ok"

echo -n "build, spanned_tree off (the three crates) ... "
if ! CARGO_TARGET_DIR=target/no-spans cargo build --release --quiet \
     -p boseiju_parser -p boseiju_lexer -p boseiju_tree 2>/tmp/check_build_off.txt; then
  echo "FAILED"
  echo
  sed 's/^/  /' /tmp/check_build_off.txt
  echo "  (Every span field and every span merge goes inside"
  echo "   #[cfg(feature = \"spanned_tree\")]. This is the arm the workspace build hides.)"
  exit 1
fi
echo "ok"
echo

# Before the corpus, because this is the one failure a corpus run cannot see: a
# rule module absent from its parent's rules() list contributes nothing, and the
# numbers below would simply not move.
echo -n "rule registration ... "
if registration=$(dev/harness/rule_registration.sh 2>&1); then
  echo "ok"
  grep -q 'not in the module tree' <<<"$registration" && sed 's/^/  /' <<<"$registration"
else
  echo "FAILED"
  echo
  sed 's/^/  /' <<<"$registration"
  echo
  echo "  The gate rejects this. A module missing from its parent's rules() list is"
  echo "  compiled and never consulted, so your rule is simply not in the grammar."
  exit 1
fi
echo

base_count=$(cat "$S/baseline_count.txt" 2>/dev/null || echo "")
base_abilities=$(cat "$S/baseline_abilities.txt" 2>/dev/null || echo "")
base_frontier=$(cat "$S/baseline_frontier.txt" 2>/dev/null || echo "")

echo -n "corpus ... "
count=$(./target/release/card_count 2>/dev/null)
abilities=$(./target/release/ability_count 2>/dev/null)
frontier=$(./target/release/parse_frontier 2>/dev/null)
echo "done"
echo

# `delta <label> <before> <after>`: one aligned line, and the sign is the point.
delta() {
  local label=$1 before=$2 after=$3
  if [[ -z $before ]]; then
    printf '  %-16s %s (no baseline to compare against)\n' "$label" "$after"
    return
  fi
  local diff=$(( after - before ))
  local sign=
  (( diff > 0 )) && sign="+"
  printf '  %-16s %s -> %s  (%s%s)\n' "$label" "$before" "$after" "$sign" "$diff"
}

delta "cards parsed" "$base_count" "$count"
delta "abilities parsed" "$base_abilities" "$abilities"
delta "parse frontier" "$base_frontier" "$frontier"
echo

# The two signals are not interchangeable, and the difference decides whether
# you should keep going or stop and write it up. See "What the oracle measures"
# in dev/README.md.
if [[ -n $base_count ]] && (( count < base_count )); then
  echo "  The card count dropped. The gate's ratchet is this number and it may not drop,"
  echo "  so this will be rejected and reverted as it stands. Something that used to parse"
  echo "  does not any more -- most often a new rule whose reduction can return Err, which"
  echo "  fails the whole card rather than dropping the derivation."
  echo "  Find it: dev/harness/check.sh --nodes, and look for a group that grew."
elif [[ -n $base_count ]] && (( count > base_count )); then
  echo "  Cards gained. That is the goal and the ratchet."
elif [[ -n $base_abilities ]] && (( abilities > base_abilities )); then
  echo "  No new cards, but abilities that did not parse now do. That is what progress"
  echo "  normally looks like here -- a card needs every one of its abilities before it"
  echo "  counts, and most cards have two or more -- and the harness counts it as"
  echo "  progress. Say in your notes which blocker is next."
elif [[ -n $base_frontier ]] && (( frontier > base_frontier )); then
  echo "  No new abilities finished, but the parser gets further into them than it did."
  echo "  That is still progress and the harness counts it as such. It usually means the"
  echo "  construction you fixed sits in front of another gap in the same ability; say in"
  echo "  your notes what that next gap is."
elif [[ -n $base_count ]]; then
  echo "  Nothing moved. Either the rule is not reached (check it is registered in its"
  echo "  parent's rules() list -- a module that is not in the parent's 'mod' list is dead"
  echo "  code too), or it covers a wording the corpus does not use."
fi

if (( show_nodes )); then
  echo
  echo "--- top blockers now ---"
  ./target/release/most_required_nodes "$shown" 2>/dev/null
fi
