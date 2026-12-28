#!/usr/bin/env bash
# usage: gate.sh <base-commit>
# Exit 0 = accept. On rejection, the reason goes to dev/state/gate_reason.txt.
# Runs on the host, outside the sandbox. Cheap checks first.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"

source dev/harness/config.sh

base=$1

S=dev/state
H=dev/harness

fail() { echo "$1" > "$S/gate_reason.txt"; exit 1; }

# Only written on rejection, so clear it first: a leftover reason from the
# previous iteration reads as if this one failed.
rm -f "$S/gate_reason.txt"

# 1. Clean handoff, history intact, protected paths untouched
[[ -z $(git status --porcelain) ]] || fail "uncommitted changes left"
git merge-base --is-ancestor "$base" HEAD || fail "history rewritten"

git diff --quiet "$base" -- "${PROTECTED[@]}" || fail "protected file changed"
editable=$(IFS='|'; echo "${SRC[*]}")
outside=$(git diff --name-only "$base" | grep -vE "^($editable|dev/notes)/" || true)
[[ -z $outside ]] || fail "changes outside ${SRC[*]} and dev/notes/: $(echo $outside)"

# 2. Builds, no shortcuts
#
# Release, not debug: the oracle this gate runs is the release build, and a
# debug build would leave it stale.
#
# The whole workspace, not `--bin oracle`: building one binary relinks only
# that one, so the rest of target/release keeps whatever parser it was built
# against. Two binaries in boseiju_bin can then disagree about the same tree by
# tens of cards.
cargo build --release --quiet || fail "build failed"

# boseiju_wasm depends on boseiju_parser with "spanned_tree" on, and cargo
# unifies features across a workspace build — so the line above only ever
# compiles the feature-on configuration. Build the three crates on their own to
# cover the #[cfg(not(feature = "spanned_tree"))] arms as well, which is what
# everything other than the webdemo uses.
#
# Its own target dir: the two feature configurations invalidate each other's
# artifacts, so sharing one would mean a full parser rebuild twice per iteration.
CARGO_TARGET_DIR=target/no-spans \
  cargo build --release --quiet -p boseiju_parser -p boseiju_lexer -p boseiju_tree \
  || fail "build failed without the spanned_tree feature"

# A rule module that is not in its parent's rules() list compiles, links and
# does nothing. AGENT.md calls that "the classic failure" and asked the reviewer
# to catch it by eye; a script catches it in a second and never gets tired.
$H/rule_registration.sh > "$S/rule_registration.txt" 2>&1 \
  || fail "a rule module is compiled and never consulted: $(grep -m1 'NOT CONSULTED' "$S/rule_registration.txt")"

added=$(git diff "$base" -- "${SRC[@]}" | grep '^+[^+]' || true)
if grep -qF -e 'todo!' -e 'unimplemented!' -e '#[ignore]' <<<"$added"; then
  fail "new todo!/unimplemented!/#[ignore]"
fi

# 3. No card names in parser code.
#
# Card names belong in exactly two places, both in the lexer: the named_*.rs
# token tables (names that other cards' oracle texts refer to, as in "a card
# named Command Tower") and epithets.rs (the generated short-name map). Anywhere
# else, a card name means a rule was keyed on one card instead of on the pattern.
#
# The bin/ directories are excluded too: generate_epithet_map.rs emits the name
# table and debug.rs holds a sample card, neither is parser logic.
#
# Only added string literals are scanned, lowercased, and only against
# multi-word names: that is where a hardcoded name can have any effect, since
# the lexer matches lowercased literals. Single-word names are excluded by
# card_names.txt itself — "elf", "imp" and "rat" occur as substrings of
# self/impl/iterator and would reject every iteration. See dev/README.md.
[[ -s $S/card_names.txt ]] || fail "dev/state/card_names.txt is missing: run loop.sh, it builds it"
literals=$(git diff "$base" -- "${SRC[@]}" \
    ':(exclude,glob)boseiju_lexer/src/token/terminal/named_*.rs' \
    ':(exclude)boseiju_lexer/src/epithets.rs' \
    ':(exclude)boseiju_lexer/bin' \
    ':(exclude)boseiju_parser/bin' \
  | grep '^+[^+]' | grep -oP '"[^"]*"' | tr -d '"' | tr 'A-Z' 'a-z' | grep -v '^$' | sort -u || true)
if [[ -n $literals ]]; then
  hits=$(grep -xFf "$S/card_names.txt" <<<"$literals" | grep -vxFf "$H/name_check_allow.txt" || true)
  [[ -z $hits ]] || fail "card name in parser code: $(tr '\n' ' ' <<<"$hits")"
fi

# 4. Ratchet: the number of fully parsed cards may not drop.
#
# One integer, out of one full corpus pass. It does not catch a trade (50 cards
# lost for 51 gained reads as +1), which is what the reviewer in step 5 is for.
#
# The pass writes the whole report, not just the integer: on an accepted
# iteration nothing changes the tree after this point -- the reviewer below has
# read-only tools -- so loop.sh re-renders the error lists from this file rather
# than measuring the same tree a second time. A rejection resets the tree and
# the loop measures again.
./target/release/oracle --out "$S/oracle.json" --quiet || fail "the corpus pass crashed"
new_count=$(jq -r '.totals.cards_parsed' "$S/oracle.json" 2>/dev/null) || fail "oracle.json is unreadable"
[[ $new_count =~ ^[0-9]+$ ]] || fail "oracle.json has no card count in it: $new_count"
base_count=$(cat "$S/baseline_count.txt" 2>/dev/null || echo 0)
(( new_count >= base_count )) || fail "regression: $base_count -> $new_count cards parsed"

# 5. Skeptical review of the diff, read-only tools only
#
# PROMPT_REVIEWER.md asks for a verdict line and then "at most 10 lines of
# reasons". Those ten lines used to be thrown away: the call was piped through
# `head -n1` with stderr sent to /dev/null, so 16 of the first 30 rejections
# were recorded as the bare string "reviewer: VERDICT: REJECT" and nothing else.
# Neither you nor the next worker ever learned what was wrong, and a worker that
# cannot see why its predecessor was reverted will write the same diff again.
#
# So the whole answer is kept now, and the session itself is logged the way the
# worker's is -- under dev/state/logs/<n>.review.jsonl, with its own stderr
# beside it. loop.sh reads the reasons back into the rejection entry in NOTES.md
# and into the next worker's prompt.
rm -f "$S/review_reasons.txt" "$S/needs_review.txt"

# A reviewer that never answered is not a reviewer that said no.
#
# Six of the first 30 rejections were "reviewer: Error: Reached max turns (30)"
# -- correct, already-reviewed code reverted because the grader ran out of
# budget. It is not a cheap mistake either: iteration 61 spent its whole session
# re-landing iteration 60, and iteration 63 opened by re-landing 62 and then ran
# out of turns itself, which is the 62-63-64 run of rejections this was written
# for. Nothing was wrong with any of that code.
#
# So an unanswered review is retried once, with the reviewer told to work from
# the diff rather than from the tree, and if it still cannot answer the
# iteration is **accepted and flagged**. That is the right default: every
# mechanical check above has already passed, so the worst case is an unreviewed
# diff on a branch you merge by hand, against the certain cost of throwing good
# work away. The flag lands in history.jsonl and in NOTES.md so the morning
# check can find it.

if [[ $(git rev-parse HEAD) != "$base" ]]; then
  review=
  review_subtype=
  verdict=

  for attempt in 1 2; do
    review_log=$S/logs/${ITER:-unknown}.review.jsonl
    (( attempt > 1 )) && review_log=$S/logs/${ITER:-unknown}.review.retry.jsonl

    # The retry is the same job with the budget spelled out and the cheapest
    # path to an answer named. The first attempt is left unhinted on purpose:
    # reading the tree is how the reviewer catches what the diff alone does not
    # show -- a rule that only fits the example cards, or a node used in a way
    # its definition does not support. (It used to be how an unregistered rule
    # module was caught; rule_registration.sh does that now and the gate rejects
    # on it, so that bullet is no longer the reviewer's to check.)
    retry_note=
    if (( attempt > 1 )); then
      retry_note="Your previous attempt at this review ran out of turns before it answered, and an unanswered review costs the iteration. You have $REVIEWER_TURNS turns. Work from the diff: 'git diff --stat $base..HEAD' then 'git diff $base..HEAD', which is usually the whole case. Open a file only to settle one specific check you cannot settle from the diff, and if you are running short, answer on what you have rather than not answering."
    fi

    # Not `set -e`-fatal: a non-zero exit here is the reviewer failing to
    # answer, which is a verdict problem to report, not a gate crash.
    timeout "$REVIEW_TIMEOUT" $H/sandbox.sh claude -p \
        "$(cat $H/AGENT.md $H/PROMPT_REVIEWER.md; echo; echo "BASE=$base"; echo; echo "$retry_note")" \
        --max-turns "$REVIEWER_TURNS" \
        --allowedTools "Read,Grep,Glob,Bash(git diff:*),Bash(git log:*),Bash(git show:*)" \
        --output-format stream-json --verbose \
        > "$review_log" 2> "${review_log%.jsonl}.stderr" || true

    # stream-json so the outcome is a field rather than a sentence: an exhausted
    # reviewer used to arrive as the English string "Error: Reached max turns
    # (30)" in the same slot a verdict goes, which is why it read as one.
    review=$(jq -rs 'map(select(.type == "result")) | last | .result // empty' \
      "$review_log" 2>/dev/null || true)
    review_subtype=$(jq -rs 'map(select(.type == "result")) | last | .subtype // empty' \
      "$review_log" 2>/dev/null || true)

    printf '%s\n' "$review" > "$S/review_reasons.txt"
    verdict=$(head -n1 <<<"$review")

    # Anything that is a verdict is final, accept or reject. Anything else --
    # max turns, the timeout, a crash -- is the reviewer not answering.
    [[ $verdict == "VERDICT: ACCEPT" || $verdict == "VERDICT: REJECT" ]] && break
    echo "gate: reviewer attempt $attempt gave no verdict (${review_subtype:-no result at all})" >&2
  done

  case "$verdict" in
    "VERDICT: ACCEPT") ;;
    "VERDICT: REJECT") fail "reviewer: VERDICT: REJECT" ;;
    *)
      {
        echo "The reviewer did not answer, twice: ${review_subtype:-no result at all}."
        echo "Every mechanical check passed, so the iteration was accepted unreviewed."
        echo "Read the diff yourself: git diff $base..HEAD"
      } > "$S/needs_review.txt"
      echo "gate: accepting iteration ${ITER:-?} unreviewed, see $S/needs_review.txt" >&2
      ;;
  esac
fi

# Accepted. loop.sh owns baseline_count.txt: it re-measures and writes it after
# the verdict, so that an accepted and a rejected iteration are recorded the
# same way.
exit 0
