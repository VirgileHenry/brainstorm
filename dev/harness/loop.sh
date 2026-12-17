#!/usr/bin/env bash
# The outer loop. Run from the repo root, inside `nix-shell dev/shell.nix`, in tmux.
#   MAX_ITERS=5 dev/harness/loop.sh
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
source dev/harness/config.sh
H=dev/harness; S=dev/state; NOTES=dev/notes/NOTES.md
mkdir -p "$S/logs"

stall=0
start=$(( $( [[ -f $S/history.jsonl ]] && wc -l < "$S/history.jsonl" || echo 0) + 1 ))

for (( i = start; i < start + MAX_ITERS; i++ )); do
  base=$(git rev-parse HEAD)
  before=$(jq .passed "$S/baseline.json")
  python3 $H/make_task.py "$i" > "$S/task.md"
  touch "$S/iter_start"

  timeout "$SESSION_TIMEOUT" $H/sandbox.sh claude -p "$(cat $H/AGENT.md $H/PROMPT_WORKER.md)" \
    --settings $H/claude-settings.json \
    --max-turns "$WORKER_TURNS" \
    --dangerously-skip-permissions \
    --output-format stream-json --verbose \
    > "$S/logs/$i.jsonl" 2>&1 || true

  if $H/gate.sh "$base"; then
    verdict=accepted
  else
    verdict=rejected
    notes=$(git diff "$base" -- "$NOTES" | grep '^+[^+]' | cut -c2- || true)
    git reset -q --hard "$base"
    git clean -qfd
    { echo; echo "## Iteration $i · REJECTED: $(cat "$S/gate_reason.txt")"; echo "$notes"; } >> "$NOTES"
    git add "$NOTES"
    git commit -qm "harness: log rejected iteration $i"
  fi

  after=$(jq .passed "$S/baseline.json")
  echo "{\"iter\":$i,\"before\":$before,\"after\":$after,\"verdict\":\"$verdict\",\"time\":\"$(date -Is)\"}" >> "$S/history.jsonl"
  echo "iteration $i: $verdict, $before -> $after"

  if (( after > before )); then stall=0; else stall=$((stall + 1)); fi
  if (( stall >= STALL_LIMIT )); then echo "No gain in $STALL_LIMIT iterations, stopping."; break; fi
done
