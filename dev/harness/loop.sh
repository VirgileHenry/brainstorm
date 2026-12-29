#!/usr/bin/env bash
# The outer loop. Run from the repo root, inside `nix-shell dev/shell.nix`, in tmux.
#   MAX_ITERS=5 dev/harness/loop.sh
#
# One fresh Claude Code session per iteration, then gate.sh decides whether the
# iteration is kept. A rejected iteration is hard-reset away, so this refuses to
# run anywhere but a branch named "$BRANCH_PREFIX*".
#
# To stop it:
#   - Ctrl-C            kills the running session and exits without grading it
#   - Ctrl-C twice      forces the default action, immediately
#   - touch dev/state/STOP   from another terminal; it stops at the next safe
#                       point, which is the only way out that does not need the
#                       foreground while a 45 minute session holds it

set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

# Paths agents may or may not touch, and the limits. See config.sh.
source dev/harness/config.sh

echo "Running for ${MAX_ITERS} iterations"

H=dev/harness
S=dev/state
NOTES=dev/notes/NOTES.md

# Every tool the loop, the gate, the sandbox and the hooks need. jq in
# particular is only in dev/shell.nix, not in the root one: without it the
# PreToolUse hook cannot read the tool call, and guard_paths.sh fails closed on
# every call, which would burn a whole session doing nothing.
missing=()
for tool in jq python3 cargo claude bwrap systemd-run timeout git; do
  command -v "$tool" >/dev/null || missing+=("$tool")
done
(( ${#missing[@]} == 0 )) || {
  echo "loop.sh: missing tools: ${missing[*]}" >&2
  echo "Run inside 'nix-shell dev/shell.nix'." >&2
  exit 1
}

# The agent commits from inside the sandbox. A sandbox without a git identity
# cannot, so every iteration ends with a dirty tree and is rejected for
# "uncommitted changes left" -- 45 minutes of work at a time, which is exactly
# what happened to iterations 1, 2 and 3. Check it once, here, where it costs a
# second, rather than per iteration where it costs a session.
if ! ident=$($H/sandbox.sh git var GIT_AUTHOR_IDENT 2>&1); then
  echo "loop.sh: git has no usable identity inside the sandbox:" >&2
  echo "$ident" | sed 's/^/  /' >&2
  exit 1
fi
echo "sandbox git identity: $ident"

# This loop commits to HEAD and runs `git reset --hard` + `git clean -fd` on
# every rejection. Do not let it do that to a branch you are working on.
branch=$(git rev-parse --abbrev-ref HEAD)
case "$branch" in
  "$BRANCH_PREFIX"*) ;;
  *)
    echo "loop.sh: HEAD is on '$branch', which does not start with '$BRANCH_PREFIX'." >&2
    echo "The loop commits and hard-resets the working tree, so it only runs on a" >&2
    echo "branch set aside for it. Branch first, or change BRANCH_PREFIX in config.sh:" >&2
    echo "    git switch -c ${BRANCH_PREFIX}-$(date +%Y-%m-%d)" >&2
    exit 1
    ;;
esac
[[ -z $(git status --porcelain) ]] || {
  echo "loop.sh: the working tree is dirty. Commit or stash first." >&2
  exit 1
}

mkdir -p "$S/logs"

# --- How to get out of the loop -----------------------------------------
#
# Ctrl-C used to kill only the current session, never the loop: the session ran
# under `timeout`, which puts it in its own process group so terminal signals
# never reached it, and the `|| true` on that line swallowed the exit code the
# signal produced -- so the loop read a Ctrl-C as "the session is over" and
# walked straight on to the gate and then to the next iteration.
#
# Now the session runs as a background job and the loop sits in `wait`, which
# bash interrupts to run a trap. The handler kills the session's process group
# and sets a flag that every step below checks.
interrupted=0
session_pid=

on_signal() {
  interrupted=1
  echo >&2
  echo "loop.sh: interrupted. Stopping; press Ctrl-C again to force." >&2
  if [[ -n $session_pid ]]; then
    # `timeout` is its own process group leader, so the negative pid reaches
    # the sandbox and the session inside it, not just the timeout wrapper.
    kill -TERM -- "-$session_pid" 2>/dev/null || kill -TERM "$session_pid" 2>/dev/null || true
  fi
  # Restore the default action so a second Ctrl-C is not swallowed by this.
  trap - INT TERM
}
trap on_signal INT TERM

# The out-of-band stop: `touch dev/state/STOP` from any other terminal.
STOP=$S/STOP
rm -f "$STOP"

stop_requested() {
  # Written as plain ifs on purpose: `(( interrupted )) && return 0` is a failing
  # && list when the flag is 0, which `set -e` would act on if this were ever
  # called outside a condition.
  if (( interrupted )); then return 0; fi
  if [[ -e $STOP ]]; then
    rm -f "$STOP"
    echo "loop.sh: $STOP was created, stopping."
    return 0
  fi
  return 1
}

# The card-name list for gate.sh step 3. Rebuilt whenever the corpus is newer.
#
# Only multi-word names, minus anything that is also MTG vocabulary: single-word
# names like "elf", "imp" and "rat" appear as substrings of self, impl and
# iterator, and names like "battle cry" or "cycling" are mechanics the lexer has
# every right to spell out.
if [[ ! -s $S/card_names.txt || $CORPUS -nt $S/card_names.txt ]]; then
  echo "building $S/card_names.txt from $CORPUS ..."
  python3 - "$CORPUS" > "$S/card_names.txt" <<'PY'
import glob, json, sys

mechanics = set()
for path in glob.glob("mtg_data/data/*.txt"):
    with open(path) as handle:
        mechanics.update(line.strip().lower() for line in handle if line.strip())

names = set()
with open(sys.argv[1]) as handle:
    for line in handle:
        name = json.loads(line)["name"].lower()
        if (" " in name or "," in name) and name not in mechanics:
            names.add(name)

print("\n".join(sorted(names)))
PY
  echo "  $(wc -l < "$S/card_names.txt") names"
fi

# Baseline for the ratchet, measured on the tree as it stands right now.
#
# One corpus pass gives all three numbers. They used to be three binaries and
# three passes, on top of the three run_oracle.sh made for the error lists --
# six passes over the same corpus asking three distinct questions. See the head
# of boseiju_bin/bin/oracle.rs.
#
# The three are not interchangeable:
#
#  - cards is the goal and the gate's ratchet, and a coarse working signal: most
#    cards need several errors fixed before it moves at all, so an iteration
#    that genuinely advanced reads as a stall.
#  - abilities is the one to read. The card count is all-or-nothing over a unit
#    that is usually several abilities, so it moves like the square of what the
#    work actually changes: 64% of abilities parse against 44% of cards.
#  - frontier sums how far into its text the parser got on every card that still
#    fails, so fixing the first of three blockers shows up immediately.
cargo build --release
$H/run_oracle.sh

# Written down beside the count because check.sh, which runs inside the session,
# compares against these and cannot measure a baseline of its own.
read -r count abilities frontier < "$S/numbers.txt"
echo "$count" > "$S/baseline_count.txt"
echo "$abilities" > "$S/baseline_abilities.txt"
echo "$frontier" > "$S/baseline_frontier.txt"
echo "baseline: $count cards, $abilities abilities, frontier $frontier"

stall=0
start=$(( $( [[ -f $S/history.jsonl ]] && wc -l < "$S/history.jsonl" || echo 0) + 1 ))

for (( i = start; i < start + MAX_ITERS; i++ )); do
  stop_requested && { echo "loop.sh: stopping before iteration $i."; exit 0; }

  base=$(git rev-parse HEAD)
  before=$count
  frontier_before=$frontier
  abilities_before=$abilities

  # require_notes.sh blocks the session from stopping until NOTES.md is newer
  # than this file.
  touch "$S/iter_start"

  # The previous iteration's plan, injected as this session's starting target.
  #
  # Fixing one card usually takes several rules, found over several iterations,
  # and the agent that just hit the wall knows best what comes next -- its
  # "Next iteration should" is the most informed sentence in the whole harness.
  # It used to be left for the next agent to find by reading NOTES.md, so every
  # session restarted from the top of the error list and three of them in a row
  # independently rediscovered the same fix. Hand it over explicitly instead.
  plan=$(awk '
    /^## / { if (cap) { out = buf; cap = 0 } }
    /^- Next iteration should:/ { cap = 1; buf = "" }
    cap { buf = buf $0 "\n" }
    END { if (cap) out = buf; printf "%s", out }
  ' "$NOTES")

  # The prompt: architecture, this session's task, the handover, then the
  # current error lists.
  {
    cat "$H/AGENT.md"
    echo
    cat "$H/PROMPT_WORKER.md"
    echo
    if [[ -n $plan ]]; then
      echo "### Handover from the previous iteration"
      echo
      echo "This is where the last session stopped and what it judged to come"
      echo "next. Start here unless the error lists below show it is no longer"
      echo "the biggest group, and say in your notes which you chose and why."
      echo
      echo "$plan"
      echo
    fi
    if [[ -s $S/last_rejection.txt ]]; then
      echo "### Why the previous iteration was rejected"
      echo
      echo "The iteration before you was reverted. Its notes, decisions and proposals"
      echo "survived but its code did not, so the tree you have does not contain what"
      echo "it wrote. Read this before you start: if its target is still the right one"
      echo "you will be writing a similar diff, and this is what was wrong with the"
      echo "last one."
      echo
      cat "$S/last_rejection.txt"
      echo
    fi
    echo "### Missing tokens (lexer)"
    cat "$S/missing_tokens.txt"
    echo
    echo "### Missing nodes (parser)"
    cat "$S/missing_nodes.txt"
  } > "$S/prompt.md"

  # Backgrounded on purpose: `wait` is a point where bash will run the INT trap,
  # so Ctrl-C reaches on_signal immediately instead of after the session ends.
  timeout "$SESSION_TIMEOUT" $H/sandbox.sh claude -p "$(cat "$S/prompt.md")" \
    --settings "$H/claude-settings.json" \
    --permission-mode acceptEdits \
    --max-turns "$WORKER_TURNS" \
    --output-format stream-json --verbose \
    > "$S/logs/$i.jsonl" 2>&1 &
  session_pid=$!

  set +e
  wait "$session_pid"
  session_rc=$?
  set -e
  session_pid=

  # 130 = SIGINT, 143 = SIGTERM: you stopped this session, so do not grade it.
  # Its tree is whatever it had half-written, and judging that would be noise.
  # The working tree is left exactly as it is, for you to look at.
  if (( session_rc == 130 || session_rc == 143 )) || stop_requested; then
    echo "iteration $i: interrupted, not graded. The working tree is left as it is:"
    git status --porcelain | sed 's/^/  /'
    echo "Commit or 'git reset --hard $base && git clean -fd' before running the loop again."
    exit 130
  fi

  # --- The handover always advances, even when the session could not ---------
  #
  # require_notes.sh is a Stop hook, and a session that runs out of turns never
  # reaches Stop: it is killed mid-work, the hook never fires, and it writes no
  # NOTES entry at all. That was not an edge case. Of the first 64 iterations,
  # 43 ended on `error_max_turns` and 38 left no entry -- and every one of those
  # 38 is a max-turns iteration, so the two sets are the same set.
  #
  # It matters because `plan` above is the *last* "Next iteration should" block
  # in NOTES.md. A silent session does not move it, so the next session is
  # handed the same target again, and the one after that, until some session
  # finally stops cleanly. Iteration 14's handover went to 17 consecutive
  # sessions (15 through 31); iteration 36's to 8; iteration 62's to 63 and 64,
  # which is the run that prompted this. Each of them opened on a target that
  # had already been worked, and several rediscovered the same fix.
  #
  # So write the entry here when the session did not. It is a record, not a
  # handover -- the session is gone and cannot tell us what it learned -- but it
  # carries the previous target forward with a warning attached, which is enough
  # for the chain to keep moving and for you to see in the morning which
  # iterations were cut off.
  session_subtype=$(jq -rs 'map(select(.type == "result")) | last | .subtype // empty' \
    "$S/logs/$i.jsonl" 2>/dev/null || true)

  if [[ $session_subtype == error_max_turns ]] && ! grep -qxF "## Iteration $i" "$NOTES"; then
    {
      echo
      echo "## Iteration $i"
      echo "- **Ran out of turns. The harness wrote this entry, not the session.**"
      echo "  It was killed at the $WORKER_TURNS-turn ceiling before it could write its own,"
      echo "  so nothing below is its judgement: there is no \"tried, didn't work\" and"
      echo "  no \"learned\" for this iteration, and whatever it was mid-way through is"
      echo "  not described anywhere."
      echo "- Commits it managed to make:"
      if [[ -n $(git log --oneline "$base..HEAD") ]]; then
        git log --oneline "$base..HEAD" | sed 's/^/  - /'
      else
        echo "  - none"
      fi
      echo "- The last thing it said before it was cut off:"
      jq -r 'select(.type == "assistant") | .message.content[]? | select(.type == "text") | .text' \
        "$S/logs/$i.jsonl" 2>/dev/null | tail -n 3 | cut -c1-300 | sed 's/^/  > /'
      echo "- Next iteration should: **re-verify the target below before trusting it.**"
      echo "  Iteration $i ran out of turns without reporting, so what follows is the"
      echo "  target it was *given*, repeated verbatim. It may be half-done, already"
      echo "  landed, or no longer the biggest group. Check it against the error lists"
      echo "  in your prompt and against the tree itself before you start -- and"
      echo "  remember that a DECISIONS.md entry is not evidence the node exists."
      if [[ -n $plan ]]; then
        echo
        echo "  The target it was given:"
        echo
        sed -e 's/^- Next iteration should: */  /' -e 's/^/  /' <<<"$plan"
      else
        echo
        echo "  It was given no target: it opened on the top group of the error lists."
      fi
    } >> "$NOTES"
    git add "$NOTES"
    git commit -qm "harness: handover stub for iteration $i, which ran out of turns

The session was killed at the turn ceiling before the Stop hook could require
its NOTES entry, so the harness recorded what it could and repeated the target
it was given. Without this the next session is handed the same handover again."
    echo "iteration $i: ran out of turns and wrote no notes; recorded a stub handover"
  fi

  # A session that forgot `git commit` used to be rejected for "uncommitted
  # changes left" and hard-reset away. That is how iterations 1, 2 and 3 each
  # lost a working, debug-verified fix to a bookkeeping slip. Commit the
  # leftovers and let the gate judge the code: every other check still applies
  # to the result, so this forgives the bookkeeping, not the code.
  if [[ -n $(git status --porcelain) ]]; then
    git add -A
    git commit -qm "wip(iter $i): leftovers committed by the harness

The session ended without committing these. They are committed here so the gate
grades the code instead of discarding it."
    echo "iteration $i: the session left changes uncommitted; committed them"
  fi

  # A session that left the tree unbuildable is rejected without paying for the
  # reviewer: gate.sh would reject it anyway, three corpus passes later.
  if ! cargo build --release --quiet 2> "$S/build_error.txt"; then
    echo "build failed, see $S/build_error.txt" > "$S/gate_reason.txt"
    verdict=rejected
  elif ITER=$i $H/gate.sh "$base"; then
    verdict=accepted
  else
    verdict=rejected
  fi

  # gate.sh accepts an iteration whose review never came back rather than
  # reverting code that passed every mechanical check. That is the right call
  # but it must not be silent, so it leaves a note and the loop records it.
  #
  # Guarded on the verdict as well as the file: gate.sh clears the file when it
  # starts, but a build failure above means it never ran, and a stale flag from
  # an earlier iteration would then be read as this one's.
  review=reviewed
  if [[ $verdict == accepted && -f $S/needs_review.txt ]]; then
    review=inconclusive
    {
      echo
      echo "## Iteration $i · ACCEPTED UNREVIEWED"
      sed 's/^/  /' "$S/needs_review.txt"
    } >> "$NOTES"
    # Committed here and not left for the next iteration's leftovers sweep,
    # which would fold a harness note into a worker's wip commit.
    git add dev/notes
    git commit -qm "harness: iteration $i was accepted without a review"
    echo "iteration $i: accepted without a review, see $S/needs_review.txt"
  fi
  rm -f "$S/needs_review.txt"

  if [[ $verdict == rejected ]]; then
    # Keep the whole of dev/notes/, drop the code.
    #
    # Only NOTES.md used to survive, by grepping its diff out before the reset.
    # PROPOSALS.md and DECISIONS.md went with the code -- so iteration 3 opened
    # to an empty PROPOSALS.md even though iterations 1 and 2 had each filed the
    # same proposal into it, and each wasted part of a session rediscovering it.
    # PROPOSALS.md is a worker's only channel to the user and DECISIONS.md is how
    # the next worker learns which designs are already settled: both have to
    # outlive a rejection or they are write-only.
    keep=$(mktemp -d)
    cp -a dev/notes/. "$keep/"
    git reset -q --hard "$base"
    git clean -qfd
    cp -a "$keep/." dev/notes/
    rm -rf "$keep"
    # The reasons, not just the verdict. The reviewer is asked for up to ten
    # lines explaining itself and gate.sh now keeps them; without this they go
    # no further than dev/state, which is gitignored and which the next worker
    # cannot read anyway (the sandbox mounts it read-only but the prompt is what
    # it actually sees). 16 of the first 30 rejections said only
    # "reviewer: VERDICT: REJECT".
    reasons=$(tail -n +2 "$S/review_reasons.txt" 2>/dev/null | sed '/^$/d' || true)
    {
      echo
      echo "## Iteration $i · REJECTED: $(cat "$S/gate_reason.txt")"
      echo "Iteration $i's code was reverted. Its notes, proposals and decisions were kept;"
      echo "its own entry is above."
      if [[ -n $reasons ]]; then
        echo
        echo "What the reviewer said:"
        echo
        sed 's/^/  > /' <<<"$reasons"
      fi
    } >> "$NOTES"
    git add dev/notes
    git commit -qm "harness: log rejected iteration $i"

    # Handed to the *next* session as a prompt section. NOTES.md records this
    # too, but a worker reads the tail of NOTES by hand and may not reach it;
    # the single most useful thing it can know at the start is why the diff it
    # is about to write again was thrown away.
    {
      echo "Iteration $i was rejected: $(cat "$S/gate_reason.txt")"
      if [[ -n $reasons ]]; then
        echo
        echo "$reasons"
      fi
    } > "$S/last_rejection.txt"

    # Back to the accepted tree, so the oracle below measures that and not the
    # rejected build.
    cargo build --release --quiet
  else
    rm -f "$S/last_rejection.txt"
  fi

  # Refresh the error lists and the three numbers from whatever tree we ended
  # up on.
  #
  # An accepted iteration is already measured: gate.sh made the pass for the
  # ratchet and wrote the whole report, nothing has changed the tree since (the
  # reviewer has read-only tools), so the lists are re-rendered from that file
  # rather than measured again. A rejection reset the tree, so that one needs a
  # pass of its own -- as does a build failure, where the gate never got as far
  # as measuring anything.
  if [[ $verdict == accepted ]]; then
    $H/run_oracle.sh --reuse
  else
    $H/run_oracle.sh
  fi
  read -r after abilities frontier < "$S/numbers.txt"
  count=$after
  echo "$after" > "$S/baseline_count.txt"
  echo "$abilities" > "$S/baseline_abilities.txt"
  echo "$frontier" > "$S/baseline_frontier.txt"

  echo "{\"iter\":$i,\"before\":$before,\"after\":$after,\"abilities_before\":$abilities_before,\"abilities\":$abilities,\"frontier_before\":$frontier_before,\"frontier\":$frontier,\"verdict\":\"$verdict\",\"review\":\"$review\",\"time\":\"$(date -Is)\"}" >> "$S/history.jsonl"
  echo "iteration $i: $verdict, $before -> $after cards, $abilities_before -> $abilities abilities, frontier $frontier_before -> $frontier"

  # Any of the three counts as progress. A card usually needs several rules
  # before it parses at all, so an iteration that finished an ability, or merely
  # got further into one, did real work and must not spend one of STALL_LIMIT's
  # lives. Only card_count can reject an iteration; the other two can only keep
  # the run alive.
  if (( after > before || abilities > abilities_before || frontier > frontier_before )); then
    stall=0
  else
    stall=$((stall + 1))
  fi
  if (( stall >= STALL_LIMIT )); then echo "No gain in cards or frontier for $STALL_LIMIT iterations, stopping."; break; fi
done
