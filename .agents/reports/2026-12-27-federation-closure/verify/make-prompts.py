#!/usr/bin/env python3
"""Writes the questions for the independent checker, five requirements each.

    make-prompts.py <new folder> [ID ...]      without IDs: every requirement that needs only code, tests or the running programs

Before a new round, correct the revisions and the known failures in prompt-head.md, and fill results/ from GitHub for those revisions.
"""
import json, sys
from pathlib import Path
HERE = Path(__file__).resolve().parent; TOP = HERE.parent
req = {r["id"]: r for r in json.loads((TOP / "requirements.json").read_text())}
need = json.loads((TOP / "assurance.json").read_text())["needs"]; st = json.loads((TOP / "settlement.json").read_text())
out = Path(sys.argv[1]); out.mkdir(parents=True)
rows = sys.argv[2:] or [k for k in need if not {"human", "critic", "live-model"} & set(need[k])]
for n, i in enumerate(range(0, len(rows), 5), 1):
    t = (HERE / "prompt-head.md").read_text()
    for k in rows[i:i + 5]:
        r = req[k]
        t += f"\n{k} ({r['subsystem']}): {r['behavior']}\n  criterion: {r['criterion']}\n  evidence asked for: {r['evidence_required']}\n  needs: {', '.join(need[k])}\n  where the builder says it is: {st[k].get('implementation')}\n"
    (out / f"b{n:02}").write_text(t)
