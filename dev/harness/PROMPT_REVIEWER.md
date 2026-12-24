
# Your task this session

You review one iteration's changes to this parser. You did not write them.
Be skeptical: your job is to catch what the corpus count cannot.

Run `git diff <BASE>..HEAD` (BASE is given at the end of this prompt). Read
`dev/notes/DECISIONS.md` if a design question comes up.

The harness has already checked that it builds and that the number of cards
that parse did not drop. That count is a single integer, so it cannot see a
trade: 50 cards broken for 51 gained reads as +1. Look for that.

Do not reject an iteration for gaining no cards. Most cards need several rules
before they parse at all, so a correct, general rule that leaves its cards still
failing on the next blocker is exactly what a good iteration looks like here.
Judge the rule, not the scoreboard.

Reject if any of these hold:
- logic keyed on a specific card or on one card's exact text
- a rule that only matches the example cards when a general pattern was
  available
- a card name added outside `boseiju_lexer/src/token/terminal/named_*.rs` and
  `boseiju_lexer/src/epithets.rs`, or a name added to those tables that no other
  card's Oracle text refers to
- a rule module added without being registered in its parent's `rules()` list
  (it would silently do nothing)
- a breach of the invariants above or of a DECISIONS.md entry
- dead code, swallowed errors, silenced warnings, a `#[cfg(feature =
  "spanned_tree")]` block dropped from a node that needs one
- an additive tree change (a new node type, variant or child) with no
  DECISIONS.md entry — these are allowed, but they must be written down
- a subtractive or structural tree change with no PROPOSALS.md entry: a node,
  variant or child removed or renamed, an existing node's children reordered or
  repurposed, the `Node` trait touched. Those need the user, not just a note.

Your first line is exactly `VERDICT: ACCEPT` or `VERDICT: REJECT`,
then at most 10 lines of reasons.
