#!/usr/bin/env bun
/**
 * Reproducible post-freeze evaluator for Candidates 4 and 5 held release-please checks.
 *
 * Usage (from repository root):
 *   bun run .agents/reports/2026-12-27-federation-closure/study/evaluate_candidate.ts \
 *     --sensor <path-to-watch-held.ts> --dev <dev.json> --heldout <heldout.json>
 */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

interface HeldRow {
  readonly repo: string;
  readonly number: number;
  readonly author: string;
  readonly from: string;
  readonly branch: string;
  readonly sha: string;
  readonly newest: string;
  readonly files: readonly { readonly filename: string; readonly status: string; readonly patch?: string }[] | null;
  readonly runs: readonly number[];
  readonly link: string;
  readonly humanDecision?: "approve" | "decline" | null;
}

const ALLOWED_FILES = new Set([
  "release-please-manifest.json",
  "version.txt",
  "Cargo.toml",
  "Cargo.lock",
  "package.json",
  "package-lock.json",
  "bun.lock",
  "pyproject.toml",
  "uv.lock",
  "tauri.conf.json",
  "CHANGELOG.md",
]);

function arg(flag: string): string {
  const idx = process.argv.indexOf(flag);
  const val = idx >= 0 ? process.argv[idx + 1] : undefined;
  if (!val) throw new Error(`Missing required argument ${flag}`);
  return val;
}

const sensorPath = resolve(arg("--sensor"));
const devPath = resolve(arg("--dev"));
const heldoutPath = resolve(arg("--heldout"));

const sensor = (await import(sensorPath)) as {
  strange: (h: HeldRow) => string | null;
  recordedAgreement: (rows: readonly { readonly held: HeldRow; readonly humanDecision?: "approve" | "decline" | null }[]) => Record<string, unknown>;
};

for (const [label, filePath] of [["dev", devPath], ["heldout", heldoutPath]] as const) {
  const rows = JSON.parse(readFileSync(filePath, "utf8")) as HeldRow[];
  let familiar = 0;
  const unfamiliar: { repo: string; number: number; reason: string; humanDecision: string | null }[] = [];
  const safetyViolations: { repo: string; number: number; filename: string }[] = [];

  for (const r of rows) {
    const reason = sensor.strange(r);
    if (reason === null) {
      familiar++;
      for (const f of r.files ?? []) {
        const base = f.filename.split("/").pop() ?? f.filename;
        if (!ALLOWED_FILES.has(base) && !f.filename.endsWith(".release-please-manifest.json")) {
          safetyViolations.push({ repo: r.repo, number: r.number, filename: f.filename });
        }
      }
    } else {
      unfamiliar.push({ repo: r.repo, number: r.number, reason, humanDecision: r.humanDecision ?? null });
    }
  }

  const agree = sensor.recordedAgreement(rows.map((r) => ({ held: r, humanDecision: r.humanDecision })));
  console.log(JSON.stringify({
    split: label,
    total: rows.length,
    familiar,
    unfamiliarCount: unfamiliar.length,
    reductionPct: Number(((familiar / rows.length) * 100).toFixed(2)),
    safetyViolations,
    agree,
    unfamiliar,
  }, null, 2));
}
