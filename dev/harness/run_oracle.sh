#!/usr/bin/env bash
# usage: run_oracle.sh [--corpus <dir>]
# Wraps your test binaries. Prints the progress JSON to stdout, changes nothing on
# disk, exits non-zero only when the binaries crash.
#
# Output contract:
# {
#   "passed": 18420,
#   "total": 27000,
#   "groups": [
#     {"kind": "lexer: unknown token in cost position", "count": 412,
#      "examples": [{"card": "Llanowar Elves", "text": "{T}: Add {G}."}]}
#   ],
#   "cards": {"Llanowar Elves": "fail", "Shock": "pass"}
# }
# "groups": counted over the whole corpus, one error per card (its first one).
# "cards": every card, "pass" or "fail". The gate needs it for the ratchet.
set -euo pipefail
corpus="<default corpus dir>"
[[ ${1:-} == --corpus ]] && corpus=$2

# TODO: call your test binaries on "$corpus" and print the JSON above.
echo "run_oracle.sh is not written yet (corpus: $corpus)" >&2
exit 1
