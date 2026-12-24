#!/usr/bin/env bash
# PreToolUse hook: blocks edits to protected paths with a clear message.
# The read-only mounts in sandbox.sh are the real lock; this explains it to the agent.
source dev/harness/config.sh

# Fail closed: without jq this hook cannot read the tool call, and letting it
# through would silently remove the guard. loop.sh checks for jq before starting
# a session, so reaching this means the session was launched by hand outside
# nix-shell dev/shell.nix.
command -v jq >/dev/null || {
  echo "guard_paths.sh: jq is not on PATH, refusing the tool call. Run inside nix-shell dev/shell.nix." >&2
  exit 2
}

in=$(cat)
path=$(jq -r '.tool_input.file_path // empty' <<<"$in")
cmd=$(jq -r '.tool_input.command // empty' <<<"$in")

names="($(IFS='|'; echo "${PROTECTED[*]}")|dev/state)"
prot="(^|/)$names(/|$)"
cprot="(^|[[:space:]/=\"'])$names(/|$|[[:space:]\"'])"
write='(rm|mv|cp|sed -i|tee|>|chmod|git checkout|git restore)'

if [[ -n $path && $path =~ $prot ]]; then
  echo "$path is read-only for agents. Work in $(IFS=", "; echo "${SRC[*]}") and dev/notes/ only." >&2
  exit 2
fi
if [[ -n $cmd && $cmd =~ $write.*$cprot ]]; then
  echo "That command touches a protected path. Work in $(IFS=", "; echo "${SRC[*]}") and dev/notes/ only." >&2
  exit 2
fi
exit 0
