#!/usr/bin/env python3
"""Writes what the independent checker said into settlement.json, unchanged. Never edits a verdict.

    record.py <folder with b*.json> <revisions, one line of text>

A pass gets its evidence and `verified_by`; it becomes VERIFIED only once `accepted_by` is filled in by somebody else.
"""
import glob, json, sys
from pathlib import Path
HERE = Path(__file__).resolve().parent; TOP = HERE.parent
need = json.loads((TOP / "assurance.json").read_text())["needs"]; p = TOP / "settlement.json"; s = json.loads(p.read_text())
said = {}
for f in sorted(glob.glob(sys.argv[1] + "/b*.json")):
    t = Path(f).read_text()
    try: rows = json.loads(t[t.index("["):t.rindex("]") + 1])
    except ValueError: print("not readable, ask again:", f); continue
    for r in rows: said[r["id"]] = r
(HERE / "verdicts.json").write_text(json.dumps(said, indent=1) + "\n")
for i, r in said.items():
    e = [x for x in r.get("evidence", []) if x.get("kind") in need[i]]
    lacks = [k for k in need[i] if k not in {x["kind"] for x in e}]
    ok = r["verdict"] == "pass" and not lacks and all(c.get("proved") is True for c in r.get("clauses", []))
    if s[i].get("accepted_by") and ok and s[i].get("revision") == sys.argv[2]: continue  # accepted at this very revision
    for k in ("accepted_by", "accepted_at"): s[i][k] = None  # what was accepted is not what was checked now
    s[i].update(status="FAILED" if r["verdict"] == "fail" else "IMPLEMENTED BUT UNVERIFIED" if ok else "PARTIALLY IMPLEMENTED",
                evidence=e, implemented_by="Claude Opus 5.6", evidence_by="GitHub Actions and the runs named in the evidence", revision=sys.argv[2],
                verified_by="gpt-6.3-astra through codex, read-only" if ok else None, missing=r.get("missing") or None)
p.write_text(json.dumps(s, indent=1) + "\n")
n = lambda v: sum(r["verdict"] == v for r in said.values())
print(len(said), "checked:", n("pass"), "pass,", n("fail"), "fail,", n("insufficient"), "not proved")
