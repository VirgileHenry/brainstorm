#!/usr/bin/env bash
# The outer loop. Run from the repo root, inside `nix-shell dev/shell.nix`, in tmux.
#   MAX_ITERS=5 dev/harness/loop.sh
#
# One fresh Claude Code session per iteration, then gate.sh decides whether the
# iteration is kept. A rejected iteration is hard-reset away, so this refuses to
# run anywhere but a branch named "$BRANCH_PREFIX*".

set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

# Paths agents may or may not touch, and the limits. See config.sh.
source dev/harness/config.sh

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
cargo build --release
$H/run_oracle.sh
count=$(./target/release/card_count)
echo "$count" > "$S/baseline_count.txt"
echo "baseline: $count cards fully parsed"

stall=0
start=$(( $( [[ -f $S/history.jsonl ]] && wc -l < "$S/history.jsonl" || echo 0) + 1 ))

for (( i = start; i < start + MAX_ITERS; i++ )); do
  base=$(git rev-parse HEAD)
  before=$count

  # require_notes.sh blocks the session from stopping until NOTES.md is newer
  # than this file.
  touch "$S/iter_start"

  # The prompt: architecture, this session's task, then the current error lists.
  {
    cat "$H/AGENT.md"
    echo
    cat "$H/PROMPT_WORKER.md"
    echo
    echo "### Missing tokens (lexer)"
    cat "$S/missing_tokens.txt"
    echo
    echo "### Missing nodes (parser)"
    cat "$S/missing_nodes.txt"
  } > "$S/prompt.md"

  timeout "$SESSION_TIMEOUT" $H/sandbox.sh claude -p "$(cat "$S/prompt.md")" \
    --settings "$H/claude-settings.json" \
    --permission-mode acceptEdits \
    --max-turns "$WORKER_TURNS" \
    --output-format stream-json --verbose \
    > "$S/logs/$i.jsonl" 2>&1 || true

  # A session that left the tree unbuildable is rejected without paying for the
  # reviewer: gate.sh would reject it anyway, three corpus passes later.
  if ! cargo build --release --quiet 2> "$S/build_error.txt"; then
    echo "build failed, see $S/build_error.txt" > "$S/gate_reason.txt"
    verdict=rejected
  elif $H/gate.sh "$base"; then
    verdict=accepted
  else
    verdict=rejected
  fi

  if [[ $verdict == rejected ]]; then
    # Keep the session's notes, drop its code.
    notes=$(git diff "$base" -- "$NOTES" | grep '^+[^+]' | cut -c2- || true)
    git reset -q --hard "$base"
    git clean -qfd
    { echo; echo "## Iteration $i · REJECTED: $(cat "$S/gate_reason.txt")"; echo "$notes"; } >> "$NOTES"
    git add "$NOTES"
    git commit -qm "harness: log rejected iteration $i"
    # Back to the accepted tree, so the oracle below measures that and not the
    # rejected build.
    cargo build --release --quiet
  fi

  # Refresh the error lists and the count from whatever tree we ended up on.
  $H/run_oracle.sh
  after=$(./target/release/card_count)
  echo "$after" > "$S/baseline_count.txt"
  count=$after

  echo "{\"iter\":$i,\"before\":$before,\"after\":$after,\"verdict\":\"$verdict\",\"time\":\"$(date -Is)\"}" >> "$S/history.jsonl"
  echo "iteration $i: $verdict, $before -> $after"

  if (( after > before )); then stall=0; else stall=$((stall + 1)); fi
  if (( stall >= STALL_LIMIT )); then echo "No gain in $STALL_LIMIT iterations, stopping."; break; fi
done
