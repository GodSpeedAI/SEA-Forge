#!/usr/bin/env python3
"""Verify DUR-2 recurring-lessons inventory covers every recorded lesson and points to real checks."""
import argparse
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
DEFAULT_SEA_ROOT = HERE.parents[2]


def check_inventory(inventory_path: Path, repo_roots: dict[str, Path], allow_partial: bool = False) -> list[str]:
    problems: list[str] = []
    data = json.loads(inventory_path.read_text())
    lessons = data.get("lessons", [])
    if not isinstance(lessons, list) or not lessons:
        return ["inventory contains no lessons"]

    seen_ids: set[str] = set()
    sf_mapped_headings: set[str] = set()
    df_mapped_files: set[str] = set()
    missing_repos: set[str] = set()

    for entry in lessons:
        lid = entry.get("id", "<missing>")
        if lid in seen_ids:
            problems.append(f"duplicate lesson id: {lid}")
        seen_ids.add(lid)
        for field in ("repo", "source", "heading", "summary", "check_type", "test_file", "command"):
            if not entry.get(field):
                problems.append(f"{lid}: missing required field '{field}'")

        repo = entry.get("repo")
        if repo == "sea-forge":
            sf_mapped_headings.add(entry.get("heading", ""))
        elif repo == "domainforge" and str(entry.get("source", "")).startswith(".agents/lessons/"):
            df_mapped_files.add(Path(entry["source"]).name)

        root = repo_roots.get(repo)
        if root is None:
            problems.append(f"{lid}: unknown repository '{repo}'")
            continue
        if not root.exists():
            missing_repos.add(repo)
            continue

        if repo in ("sea-forge", "domainforge"):
            src_path = root / entry["source"]
            if not src_path.exists():
                problems.append(f"{lid}: missing lesson source file {repo}:{entry['source']}")
            elif repo == "sea-forge":
                headings = {line.strip() for line in src_path.read_text(errors="replace").splitlines() if line.startswith("## ")}
                if entry["heading"].strip() not in headings:
                    problems.append(f"{lid}: declared heading not found in {repo}:{entry['source']}: {entry['heading']}")

        tf = root / entry["test_file"]
        if not tf.exists():
            problems.append(f"{lid}: missing test/check file {repo}:{entry['test_file']}")
            continue
        needle = entry.get("symbol_or_assertion", "")
        if needle and needle not in tf.read_text(errors="replace"):
            problems.append(f"{lid}: assertion/symbol {needle!r} not found in {repo}:{entry['test_file']}")

    if not allow_partial:
        for repo in sorted(missing_repos):
            problems.append(f"unavailable repository checkout: {repo}")

    # Every `## ` heading in SEA-Forge/.agents/LESSONS.md must be mapped.
    sf_root = repo_roots.get("sea-forge")
    if sf_root and sf_root.exists():
        sf_lessons = sf_root / ".agents/LESSONS.md"
        if not sf_lessons.exists():
            problems.append("missing canonical lesson source: sea-forge:.agents/LESSONS.md")
        else:
            for line in sf_lessons.read_text().splitlines():
                if line.startswith("## ") and line.strip() not in sf_mapped_headings:
                    problems.append(f"unmapped SEA-Forge lesson heading: {line.strip()}")

    # Every markdown file in DomainForge/.agents/lessons/ must be mapped.
    df_root = repo_roots.get("domainforge")
    if df_root and df_root.exists():
        df_lessons_dir = df_root / ".agents/lessons"
        if not df_lessons_dir.is_dir():
            problems.append("missing canonical lesson source directory: domainforge:.agents/lessons")
        else:
            for p in sorted(df_lessons_dir.glob("*.md")):
                if p.name not in df_mapped_files:
                    problems.append(f"unmapped DomainForge lesson file: {p.name}")

    return problems


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--inventory", type=Path, default=HERE / "dur2-lessons-inventory.json")
    parser.add_argument("--sea-forge", type=Path, default=DEFAULT_SEA_ROOT)
    parser.add_argument("--domainforge", type=Path, default=DEFAULT_SEA_ROOT.parent / "domainforge")
    parser.add_argument("--cognate-workbench", type=Path, default=DEFAULT_SEA_ROOT.parent / "cognate-workbench")
    parser.add_argument("--horizon", type=Path, default=DEFAULT_SEA_ROOT.parent / "Horizon")
    parser.add_argument("--allow-partial", action="store_true", help="Allow absent sibling checkouts (does not claim full verification)")
    args = parser.parse_args()

    roots = {
        "sea-forge": args.sea_forge,
        "domainforge": args.domainforge,
        "cognate-workbench": args.cognate_workbench,
        "horizon": args.horizon,
    }
    problems = check_inventory(args.inventory, roots, allow_partial=args.allow_partial)
    present = [k for k, p in roots.items() if p.exists()]
    missing = [k for k, p in roots.items() if not p.exists()]
    count = len(json.loads(args.inventory.read_text()).get("lessons", []))
    print(f"DUR-2 lessons mapped: {count} (repos inspected: {', '.join(present) or 'none'}; absent: {', '.join(missing) or 'none'})")
    if problems:
        for p in problems:
            print(f"PROBLEM {p}")
        sys.exit(1)
    if missing:
        print("DUR-2 lessons inventory check: PARTIAL (not all repositories inspected)")
    else:
        print("DUR-2 lessons inventory check: OK")


if __name__ == "__main__":
    main()
