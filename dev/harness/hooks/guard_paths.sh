#!/usr/bin/env bash
# PreToolUse hook: blocks edits to protected paths with a clear message.
# The read-only mounts in sandbox.sh are the real lock; this explains it to the agent.
source dev/harness/config.sh
in=$(cat)
path=$(jq -r '.tool_input.file_path // empty' <<<"$in")
cmd=$(jq -r '.tool_input.command // empty' <<<"$in")

names="($(IFS='|'; echo "${PROTECTED[*]}")|dev/state)"
prot="(^|/)$names(/|$)"
cprot="(^|[[:space:]/=\"'])$names(/|$|[[:space:]\"'])"
write='(rm|mv|cp|sed -i|tee|>|chmod|git checkout|git restore)'

if [[ -n $path && $path =~ $prot ]]; then
  echo "$path is read-only for agents. Work in $SRC/ and dev/notes/ only." >&2
  exit 2
fi
if [[ -n $cmd && $cmd =~ $write.*$cprot ]]; then
  echo "That command touches a protected path. Work in $SRC/ and dev/notes/ only." >&2
  exit 2
fi
exit 0
