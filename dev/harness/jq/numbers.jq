# The three numbers the loop tracks, as one tab-separated line for `read`.
#
#   read cards abilities frontier < <(jq -rL dev/harness/jq \
#     -f dev/harness/jq/numbers.jq dev/state/oracle.json)
#
# One query rather than three, because each one re-parses the whole report.

include "lib";

expect_schema(1)
| .totals
| [.cards_parsed, .abilities_parsed, .frontier]
| @tsv
