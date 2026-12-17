#!/usr/bin/env bash
# One-time setup, after run_oracle.sh works and the holdout exists.
# Run from the repo root inside `nix-shell dev/shell.nix`.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
source dev/harness/config.sh
S=dev/state
mkdir -p "$S/logs"

[[ -d $HOLDOUT/cards ]] || { echo "No holdout at $HOLDOUT/cards. See dev/README.md, step 3." >&2; exit 1; }

dev/harness/run_oracle.sh > "$S/baseline.json"
dev/harness/run_oracle.sh --corpus "$HOLDOUT/cards" > "$HOLDOUT/baseline.json"

# Multi-word card names only: one-word names (Shock, Fear, Island) are ordinary rules words.
jq -r '.cards | keys[]' "$S/baseline.json" | grep ' ' | sort -u > "$S/card_names.txt"

echo "Visible: $(jq .passed $S/baseline.json) / $(jq .total $S/baseline.json) cards pass"
echo "Holdout: $(jq .passed $HOLDOUT/baseline.json) / $(jq .total $HOLDOUT/baseline.json) cards pass"
