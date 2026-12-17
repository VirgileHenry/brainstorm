# MTG Oracle grammar notes

Read this when a fix touches how card text is structured. Hippo keeps it
current: it is the agents' map of the domain. Fill in every <…>.

## Card text structure
<How a card's text splits into abilities: one per line, keyword lines,
activated "cost: effect", triggered "When/Whenever/At …, effect", static
abilities, spell effects.>

## Rule families
Names used in error kinds and in the code.

| Family | What it covers | Code |
| --- | --- | --- |
| <lexer: costs> | <mana symbols, {T}, {Q}, other costs> | <path> |
| <parser: triggers> | <When / Whenever / At> | <path> |

## Known tricky areas
- Costs: <…>
- Replacement effects ("instead", "as … enters"): <…>
- Modal spells ("Choose one —"): <…>
- Self-references (the card's own name, "this creature"): <…>
- Reminder text in parentheses: <…>

## Conventions
- <naming of tokens and nodes, error message format, …>
