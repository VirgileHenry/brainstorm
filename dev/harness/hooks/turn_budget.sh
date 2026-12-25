#!/usr/bin/env bash
# PostToolUse hook: tell the session how much of its budget is left.
#
# A session is killed hard at --max-turns. It does not get a warning, it does
# not get to commit, and it does not get to write its NOTES entry -- the Stop
# hook never fires. That is how 43 of the first 64 iterations ended, and 38 of
# them left no handover at all (see "The handover chain" in dev/README.md).
#
# PROMPT_WORKER.md asks the session to start nothing new past ~70% of its
# budget, but a session has no way to know where it is: nothing in the
# transcript counts turns for it. So count here and say so.
#
# What is counted is **tool calls**, not assistant turns, because a PostToolUse
# hook is the only per-step event available and it fires once per call. The two
# are close but not equal -- a turn that issues two calls in parallel counts
# twice -- so the count runs ahead of the real turn number and the warnings fire
# early. That is the safe direction: a session that starts wrapping up a little
# before it had to still lands its fix, and one that is cut off mid-edit loses
# everything.
#
# The counter lives in /tmp, keyed by session id. Inside the sandbox /tmp is a
# private tmpfs that is erased on exit, so it resets per iteration on its own;
# the session id keeps a hand-launched session outside the sandbox from reading
# a previous one's count.

in=$(cat)

command -v jq >/dev/null || exit 0   # nothing to count with; stay out of the way

source dev/harness/config.sh

session=$(jq -r '.session_id // "unknown"' <<<"$in" | tr -c 'A-Za-z0-9_-' '_')
counter=/tmp/harness_turn_budget_$session

n=$(( $(cat "$counter" 2>/dev/null || echo 0) + 1 ))
echo "$n" > "$counter"

budget=$WORKER_TURNS
soft=$(( budget * 70 / 100 ))
hard=$(( budget * 85 / 100 ))

# One notice per threshold, not one per call after it: a reminder on every
# single tool call would be noise, and noise is ignored.
case "$n" in
  "$soft")
    cat <<JSON
{"hookSpecificOutput":{"hookEventName":"PostToolUse","additionalContext":"Harness budget notice: you are about $n tool calls into a session that is killed at $budget turns. This is the 70% mark PROMPT_WORKER.md refers to. Start nothing new. Finish the fix in progress or revert it with 'git checkout -- .', commit, and write your dev/notes/NOTES.md entry -- put real care into 'Next iteration should', it is handed to the next session. A session cut off at the ceiling writes nothing and the next one repeats its work."}}
JSON
    ;;
  "$hard")
    # Past here, finishing the code matters less than leaving a usable handover,
    # so this one is loud: "block" on PostToolUse does not undo the call, it
    # just puts the reason in front of the model.
    cat <<JSON
{"decision":"block","reason":"Harness budget notice -- not a tool error, the call above succeeded. You are about $n tool calls into a session that is killed at $budget turns, and a session killed at the ceiling loses everything it has not committed and writes no handover. Stop writing code now. Commit what builds (or 'git checkout -- .' if it does not), then append your dev/notes/NOTES.md entry and commit that. Nothing else this session."}
JSON
    ;;
esac

exit 0
