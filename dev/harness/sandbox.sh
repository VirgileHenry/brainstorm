#!/usr/bin/env bash
# usage: sandbox.sh <command...>
# Runs a command with bubblewrap: only the repo and Claude's own config are visible,
# protected paths are read-only, the holdout and the rest of $HOME are invisible.
# Network stays on (Claude needs the API).
set -euo pipefail
source "$(dirname "$0")/config.sh"
repo=$(git rev-parse --show-toplevel)

args=(
  --die-with-parent --unshare-all --share-net
  --ro-bind /nix /nix
  --ro-bind /etc /etc
  --ro-bind-try /bin /bin
  --ro-bind-try /usr /usr
  --ro-bind-try /run/current-system /run/current-system
  --proc /proc --dev /dev --tmpfs /tmp
  --bind "$repo" "$repo"
  --bind "$HOME/.claude" "$HOME/.claude"
  --bind-try "$HOME/.claude.json" "$HOME/.claude.json"
  --bind-try "$HOME/.cargo" "$HOME/.cargo"
  --ro-bind-try "$HOME/.gitconfig" "$HOME/.gitconfig"
)
for p in "${PROTECTED[@]}" dev/state; do
  args+=(--ro-bind "$repo/$p" "$repo/$p")
done
args+=(--chdir "$repo")

exec bwrap "${args[@]}" "$@"
