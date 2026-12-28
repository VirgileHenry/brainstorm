# The nodes that block the most abilities: dev/state/missing_nodes.txt.
#
#   jq -rL dev/harness/jq --argjson shown 20 \
#      -f dev/harness/jq/nodes.jq dev/state/oracle.json
#
# Counted per ability, not per card. `parse_ability_tree` takes a card's whole
# text at once, so a card used to be attributed to whichever token its *hardest*
# ability died on -- which is how the top of this list came to be `Be`, `Dot`,
# `Comma`, `Card`, `And`, `Of`: punctuation and copulas, 675 groups, counts
# within a factor of two of each other, and nothing a session could act on.
# Splitting first means a card with nine working abilities and one gap reports
# the gap, which is what "which construction is missing" was always about.

include "lib";

expect_schema(1)
| .totals.abilities_blocked as $blocked_total
| [blocked_abilities]
| group_by(.outcome.group)
| map({group: .[0].outcome.group, count: length, examples: shortest_per_wording($kept)})
| sort_by(-.count, .group)
| . as $groups
| ($shown | if . > ($groups | length) then ($groups | length) else . end) as $shown
| [$groups[:$shown][].count] as $counts

| if ($groups | length) == 0 then
    ["You're all good my guy, no nodes required :)"]
  else
  [ "",
    "Most required nodes: showing \($shown) of \($groups | length) groups.",
    "Counted per ability. Between them these cover \($counts | add // 0) of the \($blocked_total) abilities",
    "that lexed and then had no rule to parse them.",
    "",
    "Two things to know before picking one.",
    "",
    "A group is named after the token the parse was *sitting on*, which is not the",
    "thing that is missing and is often punctuation. Read the examples, not the name:",
    "they are the shortest abilities in the group, one per wording, shown as",
    "preprocessed text -- lowercased, the card's own name as `~`, reminder text in",
    "parentheses stripped -- with `@N` the character it gave up at.",
    "",
    "The counts are flat: the largest group is a few percent of the failures and the",
    "next ten are within a factor of two of it. There is no group whose size makes it",
    "the obvious choice, so pick the one whose examples show you a construction you",
    "can state as a rule. For more abilities in a group, with the verdict on each,",
    "run `cargo run --release --bin debug_many -- --group <name>`.",
    "",
    ( $groups[:$shown][]
      | "`\(.group)` (\(.count) abilities) as in:",
        (.examples[] | " - @\(.outcome.at) \(.card | tojson): \(.text | tojson)"),
        ""
    )
  ]
  end
| .[]
