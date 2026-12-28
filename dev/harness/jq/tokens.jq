# The words the lexer could not match: dev/state/missing_tokens.txt.
#
#   jq -rL dev/harness/jq --argjson shown 50 --argjson min_cards 3 \
#      -f dev/harness/jq/tokens.jq dev/state/oracle.json
#
# A card stuck here never reaches the parser, so these come first.
#
# `min_cards` drops every word blocking fewer than that many cards. They are not
# interesting and they are not few: this list held 26 entries and 22 of them
# were card names from one set worth one or two cards each, which the loop was
# pasting into every worker prompt. Iteration 62 wrote "do not spend the
# iteration on the missing-token list" in its handover, which is the harness
# asking the agent to ignore what the harness just told it.
#
# The classification -- the card's own name, another card's name, or a real
# vocabulary gap -- is decided in the binary, because it is the one question
# here that is not a per-card fact: it needs every name in the corpus.

include "lib";

expect_schema(1)
| .missing_tokens as $all
| ($all | length) as $total_groups
| [$all[] | select(.cards >= $min_cards)] as $tokens
| ($tokens | length) as $kept

| if $kept == 0 then
    [ "",
      "No word blocks \($min_cards) cards or more: the lexer is not what is holding the corpus back.",
      "(\($total_groups) words fail on fewer cards than that. Re-run this view with",
      "--argjson min_cards 1 to see them, but they are almost all card names worth one",
      "or two cards each.)"
    ]
  else
    [ "",
      "Most required tokens: (showing \(if $shown < $kept then $shown else $kept end) out of \($kept) words blocking at least \($min_cards) card(s), \($total_groups) in total)",
      "",
      ( $tokens[:$shown][]
        | "`\(.word)` (\(.cards) cards) — \(.fix), as in",
          (.examples[] | " - \(.name | tojson): \(.oracle_text | tojson)"),
          ""
      )
    ]
  end
| .[]
