#!/usr/bin/env bash
# Runs a command in a bubblewrap sandbox that can only modify the current repo
# (plus Claude's and Cargo's own folders). Protects against accidents, not
# against a hostile agent.
#
# Usage, from inside the agent's clone:
#   /path/to/sandbox.sh claude -p "..." --dangerously-skip-permissions --max-turns 50

# Stop on any error (-e), undefined variable (-u) or failure inside a pipe.
set -euo pipefail

# Loads PROTECTED: repo-relative paths the agent may read but not change.
source "$(dirname "$0")/config.sh"

# Refuse to start if PROTECTED is missing, misspelled or empty.
# Without this, bash would carry on and protect nothing.
[[ ${#PROTECTED[@]} -gt 0 ]] || { echo "sandbox: PROTECTED is empty" >&2; exit 1; }

# Root of the repo you launch from: the agent's clone, not your main copy.
repo=$(git rev-parse --show-toplevel)

# Environment variables hidden from the agent. Adjust to the ones you have.
HIDDEN_ENV=(DATABASE_URL GITHUB_TOKEN GH_TOKEN AWS_ACCESS_KEY_ID AWS_SECRET_ACCESS_KEY)

# Memory cap for everything in the sandbox, so a runaway build can't freeze the machine.
MEMORY_MAX=8G

# The sandbox starts with an empty filesystem: a path not listed here does not
# exist inside. That is what hides ~/.ssh, your documents and your other projects.
args=(
  # --- Isolation ---
  --die-with-parent   # kill the sandbox if this script or its terminal dies
  --unshare-all       # separate processes, users, IPC, hostname and network
  --share-net         # give the network back: needed for the Claude API and crates.io
                      # (also reaches services on your localhost)

  # --- System, read-only: tools and libraries ---
  --ro-bind /nix /nix                                      # Nix store
  --ro-bind /etc /etc                                      # DNS, certificates, users
  --ro-bind-try /bin /bin                                  # "-try" = skip if missing
  --ro-bind-try /usr /usr
  --ro-bind-try /run/current-system /run/current-system    # NixOS system packages

  # --- Virtual filesystems ---
  --proc /proc        # shows only the sandbox's own processes
  --dev /dev          # minimal devices (null, random, tty), no disks
  --tmpfs /tmp        # private /tmp in memory, erased on exit

  # --- Writable: changes here are real and permanent ---
  --bind "$repo" "$repo"                                   # the code, including .git
  --bind "$HOME/.claude" "$HOME/.claude"                   # Claude login, settings, history
  --bind-try "$HOME/.claude.json" "$HOME/.claude.json"     # Claude global config
  --bind-try "$HOME/.cargo" "$HOME/.cargo"                 # crate cache

  # --- Your files, read-only ---
  --ro-bind-try "$HOME/.gitconfig" "$HOME/.gitconfig"      # name and email for commits
)

# Mount protected paths read-only on top of the writable repo. This must come
# after the repo bind, because later mounts win. A path that doesn't exist makes
# bwrap refuse to start, which is deliberate: no silently missing protection.
for p in "${PROTECTED[@]}" dev/state; do
  args+=(--ro-bind "$repo/$p" "$repo/$p")
done

# Remove the hidden variables from the sandbox environment.
for v in "${HIDDEN_ENV[@]}"; do
  args+=(--unsetenv "$v")
done

# Start in the repo root.
args+=(--chdir "$repo")

# systemd-run applies the memory cap, bwrap builds the sandbox, "$@" is your command.
# exec replaces this script, so your loop gets the command's own exit code.
exec systemd-run --user --scope --quiet -p MemoryMax="$MEMORY_MAX" bwrap "${args[@]}" "$@"
