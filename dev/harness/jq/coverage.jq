# The coverage table, as markdown. The snapshot run_oracle.sh keeps per
# iteration, and the one output here that is meant for a human to diff.
#
#   jq -rL dev/harness/jq -f dev/harness/jq/coverage.jq dev/state/oracle.json
#
# The four columns are the ladder a card climbs: it has to survive the JSON and
# the layout, then the lexer, then the parser. Each percentage is of the column
# to its left, so "Lexed 99%" means 99% of the cards whose JSON parsed also
# lexed -- not 99% of the corpus.
#
# To add a category, add a line to `rows` below. It costs a query, where it used
# to cost a recompile and a 3-minute corpus pass.

include "lib";

expect_schema(1)
| . as $report

# One row: the four counts over the cards this category selects.
| def category($name; pick):
    [$report.cards[] | select(pick)] as $in
    | ($in | length) as $total
    | ([$in[] | select(.stage != "failed")] | length) as $json
    | ([$in[] | select(.stage == "lexed" or .stage == "parsed")] | length) as $lexed
    | ([$in[] | select(.stage == "parsed")] | length) as $parsed
    | [ $name,
        ($total | tostring),
        "\($json) (\(pct($json; $total))%)",
        "\($lexed) (\(pct($lexed; $json))%)",
        "\($parsed) (\(pct($parsed; $lexed))%)" ];

  ["Category", "Cards total", "JSON Parsed", "Lexed", "Parsed"] as $headers
| [ category("Foundation set (FDN)";  .set == "fdn"),
    category("Last set (HOB)";        .set == "hob"),
    category("Standard-legal cards";  .legal.standard),
    category("Commander-legal cards"; .legal.commander),
    category("All paper cards";       true)
  ] as $rows

# Column widths, so a column reads as a column.
| ([$headers] + $rows) as $all
| [range(0; 5) as $i | [$all[] | .[$i] | length] | max] as $widths
| def row: [., $widths] | transpose | map(.[1] as $w | .[0] | " " + pad($w) + " ") | "|" + join("|") + "|";

  [ "",
    ($headers | row),
    ("|" + ([$widths[] | "-" * (. + 2)] | join("|")) + "|"),
    ($rows[] | row)
  ]
| .[]
