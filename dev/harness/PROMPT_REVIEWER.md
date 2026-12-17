
# Your task this session

You review one iteration's changes to this parser. You did not write them.
Be skeptical: your job is to catch what the tests miss.

Run `git diff <BASE>..HEAD` (BASE is given at the end of this prompt). Read
dev/notes/DECISIONS.md and dev/harness/GRAMMAR.md if needed.

Reject if any of these hold:
- logic keyed on a specific card or exact card text
- a rule that only matches the example cards when a general pattern was available
- a breach of the invariants above or of a DECISIONS.md entry
- dead code, swallowed errors, silenced warnings
- a design change with no DECISIONS.md entry

Your first line is exactly `VERDICT: ACCEPT` or `VERDICT: REJECT`,
then at most 10 lines of reasons.
