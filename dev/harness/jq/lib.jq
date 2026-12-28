# Helpers shared by the views over dev/state/oracle.json.
#
# Included, not pasted: `jq -L dev/harness/jq 'include "lib"; …'`.

# Refuse a report this view does not understand, rather than reading the wrong
# field out of it and printing a plausible number.
def expect_schema($want):
  if .partial then
    "oracle.json was written by a partial pass (\(.partial)), so the numbers in "
    + "it are not the corpus's. Re-run: dev/harness/run_oracle.sh"
    | error
  elif .schema == $want then .
  else
    "oracle.json has schema \(.schema // "none"), this view expects \($want). "
    + "Rebuild it: cargo build --release --bin oracle && dev/harness/run_oracle.sh"
    | error
  end;

# Integer percentage, the way the Rust did it: truncated, and 100% of nothing.
def pct($num; $den): if $den > 0 then ($num * 100 / $den | floor) else 100 end;

# Left-justify in a column `$n` wide. `" " * 0` is null in jq, hence the `//`.
def pad($n): . + ((" " * ($n - length)) // "");

# Every ability of every card that lexed and then had no rule, with its card's
# name attached. The unit the node list counts.
def blocked_abilities:
  .cards[]
  | .name as $card
  | .abilities[]
  | select(.outcome.kind == "parse")
  | . + {card: $card};

# The shortest `$kept` of these, one per wording.
#
# Shortest first because a short ability is one a single rule can finish, and
# one per signature because shortest-first clusters hard: the six shortest
# members of the `Comma` group were the Obelisk cycle saying "add {g}, {w}, or
# {u}" six times over, which tells a session one thing about 446 cards and
# spends five lines of its prompt doing it.
def shortest_per_wording($kept):
  reduce (sort_by(.length, .card, .text)[]) as $ability ([];
    if (length >= $kept) or any(.[]; .signature == $ability.signature)
    then .
    else . + [$ability]
    end);
