
# Your task this session

You review one iteration's changes to this parser. You did not write them.
Be skeptical: your job is to catch what the corpus count cannot.

Run `git diff <BASE>..HEAD` (BASE is given at the end of this prompt). Read
`dev/notes/DECISIONS.md` if a design question comes up.

**This is a static review, by design, and your tools are narrower than the
worker's.** You have exactly these, and nothing else:

- `Read`, `Grep`, `Glob`
- `git diff`, `git log`, `git show`

Everything else is refused. That includes `cargo` in any form, `check.sh`,
`debug`, `debug_many` and `rule_registration.sh` -- the harness has already run
those, and an iteration must not be graded by a session that can re-run the
scorer -- but it also includes `cat`, `head`, `tail`, `sed`, `wc`, `find`, `ls`
and `rg`. Use `Read` and `Grep` for those; they do the same work and they are
allowed. Across the first 51 reviews, calls outside this set cost 338 refusals,
roughly six turns per session, and several reviews that nearly ran out of turns
before answering.

**"How to investigate" above does not apply to you.** That section is shared with
the worker, which can build and measure; you cannot. Every command it lists is
refused in your sandbox. Read it for what it tells you about the parser, not as
a list of things to run.

So: read the diff, read the tree, and if a claim can only be settled by running
something, say so in your reasons instead of spending turns finding out you
can't. A verdict with a stated caveat is worth far more than no verdict -- an
unanswered review costs the whole iteration.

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
- a breach of the invariants above or of a DECISIONS.md entry
- dead code, swallowed errors, silenced warnings, a `#[cfg(feature =
  "spanned_tree")]` block dropped from a node that needs one. "Silenced" means
  `#[allow]`, a swallowed `Err`, or a `#[cfg]` block deleted so its warning goes
  away -- not an unused binding renamed to `_name` or matched as `_`. That
  rename is the *correct* fix for an unused `rule!` pattern binding, since the
  field must still be matched: do not reject it, and do not reject a diff for
  carrying a few such cleanups alongside its rule.
  The workspace is at **zero warnings** -- `cargo build` and `cargo clippy` both,
  in both feature configurations, since the cleanup of 2026-12-29 -- and workers
  are told to leave none behind. You cannot run a build, so you cannot count
  them; what you can do is read the diff for the shapes that produce one (a new
  `rule!` binding nothing uses, an import left behind by a deleted rule, a `let`
  that goes nowhere) and say in your reasons that it looks like it warns. Flag
  it; do not reject on it alone unless the diff also reaches for `#[allow]` to
  cover it. A new `#[allow]` anywhere in the diff is a reject: the one in
  `boseiju_tree/src/lib.rs` (`clippy::large_enum_variant`, P-012) is the user's
  and is not a precedent.
- an additive tree change (a new node type, variant or child) with no
  DECISIONS.md entry — these are allowed, but they must be written down
- a subtractive or structural tree change with no PROPOSALS.md entry: a node,
  variant or child removed or renamed, an existing node's children reordered or
  repurposed, the `Node` trait touched. Those need the user, not just a note.

Your first line is exactly `VERDICT: ACCEPT` or `VERDICT: REJECT`,
then at most 10 lines of reasons.
