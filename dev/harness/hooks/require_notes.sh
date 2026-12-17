#!/usr/bin/env bash
# Stop hook: the session can't end before it has written its NOTES.md entry.
# Lets the stop through on the second try so the agent can't get stuck.
in=$(cat)
[[ $(jq -r '.stop_hook_active' <<<"$in") == true ]] && exit 0
[[ dev/notes/NOTES.md -nt dev/state/iter_start ]] && exit 0
echo '{"decision":"block","reason":"Append your iteration entry to dev/notes/NOTES.md and commit it before stopping."}'
