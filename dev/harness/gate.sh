#!/usr/bin/env bash
# usage: gate.sh <base-commit>
# Exit 0 = accept. On rejection, the reason goes to dev/state/gate_reason.txt.
# Runs on the host, outside the sandbox. Cheap checks first.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
source dev/harness/config.sh
base=$1; S=dev/state; H=dev/harness
fail() { echo "$1" > "$S/gate_reason.txt"; exit 1; }

# 1. Clean handoff, history intact, protected paths untouched
[[ -z $(git status --porcelain) ]] || fail "uncommitted changes left"
git merge-base --is-ancestor "$base" HEAD || fail "history rewritten"
git diff --quiet "$base" -- "${PROTECTED[@]}" || fail "protected file changed"
outside=$(git diff --name-only "$base" | grep -vE "^($SRC|dev/notes)/" || true)
[[ -z $outside ]] || fail "changes outside $SRC/ and dev/notes/: $(echo $outside)"

# 2. Builds, lints, no shortcuts
cargo build --quiet || fail "build failed"
cargo clippy --quiet -- -D warnings || fail "clippy warnings"
added=$(git diff "$base" -- "$SRC" | grep '^+[^+]' || true)
grep -qF -e 'todo!' -e 'unimplemented!' -e '#[ignore]' <<<"$added" && fail "new todo!/unimplemented!/#[ignore]"
grep -qFf "$S/card_names.txt" <<<"$added" && fail "card name in $SRC/"

# 3. Ratchet: no card that passed before may fail now
$H/run_oracle.sh > "$S/progress.new.json" || fail "oracle crashed"
passing() { jq -r '.cards | to_entries[] | select(.value == "pass") | .key' "$1" | sort; }
lost=$(comm -23 <(passing "$S/baseline.json") <(passing "$S/progress.new.json") | wc -l)
(( lost == 0 )) || fail "regression: $lost cards that passed now fail"

# 4. Holdout must not drop (its results never enter the repo)
$H/run_oracle.sh --corpus "$HOLDOUT/cards" > "$HOLDOUT/new.json" || fail "holdout run crashed"
(( $(jq .passed "$HOLDOUT/new.json") >= $(jq .passed "$HOLDOUT/baseline.json") )) || fail "holdout regression"

# 5. Skeptical review of the diff, read-only tools only
if [[ $(git rev-parse HEAD) != "$base" ]]; then
  review=$(timeout "$REVIEW_TIMEOUT" $H/sandbox.sh claude -p \
      "$(cat $H/AGENT.md $H/PROMPT_REVIEWER.md; echo; echo "BASE=$base")" \
      --max-turns "$REVIEWER_TURNS" \
      --allowedTools "Read,Grep,Glob,Bash(git diff:*),Bash(git log:*),Bash(git show:*)" \
      2>/dev/null | head -n1)
  [[ $review == "VERDICT: ACCEPT" ]] || fail "reviewer: ${review:-no verdict}"
fi

# Accepted: move both baselines forward
mv "$S/progress.new.json" "$S/baseline.json"
mv "$HOLDOUT/new.json" "$HOLDOUT/baseline.json"
