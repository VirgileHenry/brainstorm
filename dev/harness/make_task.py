#!/usr/bin/env python3
"""Current baseline -> task.md for the next worker. Usage: make_task.py <iteration>"""
import json
import pathlib
import sys

TOP, EXAMPLES, STUCK_AFTER = 100, 4, 3
S = pathlib.Path("dev/state")
prog = json.loads((S / "baseline.json").read_text())


def lines(p):
    return [json.loads(l) for l in p.read_text().splitlines() if l] if p.exists() else []


groups = sorted(prog["groups"], key=lambda g: -g["count"])[:TOP]
top5 = [g["kind"] for g in groups[:5]]
recent = lines(S / "topkinds.jsonl")[-STUCK_AFTER:]
stuck = {k for k in top5 if len(recent) == STUCK_AFTER and all(k in r for r in recent)}
with (S / "topkinds.jsonl").open("a") as f:
    f.write(json.dumps(top5) + "\n")

hist = lines(S / "history.jsonl")
delta = f" ({hist[-1]['after'] - hist[-1]['before']:+d} last iteration)" if hist else ""

print(f"# Iteration {sys.argv[1]}")
print(f"Corpus: {prog['passed']:,} / {prog['total']:,} cards parse{delta}")
print()
for n, g in enumerate((g for g in groups if g["kind"] not in stuck), 1):
    print(f"## {n}. {g['kind']} — {g['count']} cards")
    for e in g["examples"][:EXAMPLES]:
        print(f"- {e['card']}: {json.dumps(e['text'])}")
    print()
if stuck:
    print("## Stuck (skip: Hippo handles these)")
    for k in sorted(stuck):
        print(f"- {k}: top 5 for the last {STUCK_AFTER} iterations")
