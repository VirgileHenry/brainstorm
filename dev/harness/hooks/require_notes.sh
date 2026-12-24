#!/usr/bin/env bash
# Stop hook: the session can't end before it has written its NOTES.md entry.
# Lets the stop through on the second try so the agent can't get stuck.
#
# loop.sh touches dev/state/iter_start at the start of every iteration; the check
# below is "NOTES.md was written after this iteration began". Bash treats
# "-nt <missing file>" as true, so a missing iter_start would turn this hook
# into a no-op: refuse instead.
in=$(cat)

command -v jq >/dev/null || {
  echo "require_notes.sh: jq is not on PATH. Run inside nix-shell dev/shell.nix." >&2
  exit 1
}
[[ -f dev/state/iter_start ]] || {
  echo "require_notes.sh: dev/state/iter_start is missing, so this hook cannot tell whether NOTES.md was updated. Did loop.sh start this session?" >&2
  exit 1
}

[[ $(jq -r '.stop_hook_active' <<<"$in") == true ]] && exit 0
[[ dev/notes/NOTES.md -nt dev/state/iter_start ]] && exit 0
echo '{"decision":"block","reason":"Append your iteration entry to dev/notes/NOTES.md and commit it before stopping."}'
