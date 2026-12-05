# External recon: Google's Open Knowledge Format (OKF)

Read-only investigation of OKF for the artifact-native knowledge work. Every
upstream claim is anchored as `path:line` inside a scratch clone at the pinned
commit named in §1. Anchors like `SPEC.md:3` refer to the file of that name at
the clone root (latest repo) unless prefixed (`kc:okf/SPEC.md` = frozen copy in
knowledge-catalog). Facts gathered 2026-12-03.

## 1. Revision inspected

The task named `GoogleCloudPlatform/knowledge-catalog@main/okf/SPEC.md` as
canonical. That copy is a frozen snapshot; the spec moved twice. All three
repos were inspected:

| Repo | HEAD (pinned) | Commit date | Note |
|---|---|---|---|
| `GoogleCloudPlatform/knowledge-catalog` (sparse: `okf`, `toolbox`, `samples`, `.github`) | `645ffc0ab5f1f475abbfd68de85d7d51cb120f57` | 2026-11-30 09:22:42 -0800 | `okf/` is a frozen v0.2 snapshot; `okf/README.md:1-11` says "Stop using the copy under `okf/` … It is a frozen snapshot, no longer maintained" and points to `GoogleCloudPlatform/open-knowledge-format` |
| `GoogleCloudPlatform/open-knowledge-format` | `8a8ff87bfd3847c34c9ddd4fbfd9296be2aee4a3` | 2026-11-18 08:58:33 -0800 | HEAD commit is literally "Mark the repository as deprecated (#63)"; README.md:3-7 points to `open-knowledge-format/open-knowledge-format` "which has the latest spec (v0.3)". Repo created 2026-08-11 (GitHub API). Its SPEC.md is byte-identical to the frozen one except a deprecation banner (diff run at inspection) |
| `open-knowledge-format/open-knowledge-format` (independent GitHub org) | `527e81aff55992be21507e97004286789126f88c` | 2026-11-18 09:00:25 -0800 | Current canonical home. Repo created 2026-10-07, pushed 2026-11-18, 20 open issues (GitHub API). SPEC.md here is v0.3 |

Unless stated otherwise, all anchors below are from the third (canonical,
v0.3) repo at `527e81a`. Scratch clones (untrusted data, read-only):
`/tmp/egm-artifact-research/okf/{repo,canonical,latest}`.

## 2. Name, version, status, governance

- Name: "Open Knowledge Format (OKF)" — `SPEC.md:1`.
- Version: **0.3** — `SPEC.md:3`; v0.2 is at `kc:okf/SPEC.md:3`.
- Positioning: "an open format for *knowledge*" as "a directory of Markdown
  files with YAML frontmatter. OKF has no schema registry, no central
  authority, and no required tools." — `SPEC.md:5-7`.
- Self-contained spec: "This document is self-contained. It specifies all
  that is necessary to produce and consume OKF v0.3." — `SPEC.md:9`.
- **No spec-status declaration.** The spec never labels itself draft/stable.
  The word "stable" appears only as a document-lifecycle value (`SPEC.md:341`).
- Versioning policy (normative, `SPEC.md:695-704`):
  - "**Before 1.0**, a minor version MAY contain breaking changes. The
    'Changes' section (§13) MUST list each breaking change, with a consumer
    fallback where one exists." — `SPEC.md:699`.
  - "From 1.0, a minor version contains only backward-compatible additions…
    Only a major version can contain breaking changes." — `SPEC.md:700`.
  - "After the release of a version, a change to its normative text requires a
    new version." — `SPEC.md:702`.
  - i.e. **no stability or compatibility promise before 1.0**; v0.3 itself
    shipped two deliberate breaking changes vs v0.2 (`SPEC.md:728-735`).
- Governance / change process: repo `CONTRIBUTING.md:5-13` splits
  contributions into "The format itself (SPEC.md) — OKF aims to be a
  universal, vendor-neutral format, so spec changes are held to a higher bar.
  Open an issue describing the problem and the proposed change before sending
  a pull request" vs proof-of-concept tooling (ordinary PRs). A Google
  Contributor License Agreement is required
  (`CONTRIBUTING.md:18-25`, cla.developers.google.com).
- Owners: GitHub org `open-knowledge-format` (created 2026-10-07); skill
  metadata says `publisher: google`
  (`skills/okf-generate/SKILL.md:8`), and the project requires the Google CLA,
  but the repo carries no "official Google product" statement (the
  knowledge-catalog repo does state the opposite:
  `kc:README.md:25` "This repository and its contents are not an official
  Google product.").
- Document versioning convention for bundles: optional
  `okf_version: "0.3"` in bundle-root `index.md` frontmatter; "A consumer that
  does not know the declared version SHOULD try best-effort consumption. It
  SHOULD NOT refuse the bundle." — `SPEC.md:704`, `SPEC.md:472`.

## 3. Frontmatter fields (normative, v0.3)

Frontmatter syntax rules — `SPEC.md:127-135`:

> - The file MUST start with a line that is exactly `---`.
> - The block ends at the next line that is exactly `---`.
> - The frontmatter MUST parse as a YAML 1.2 mapping with the core schema.
> - Producers MUST NOT write duplicate keys. Consumers MAY reject frontmatter
>   that has duplicate keys.
> - Producers SHOULD quote values that look like numbers or booleans, for
>   example `okf_version: "0.3"`.
> - Producers SHOULD NOT use custom YAML tags.
> - A producer that modifies an existing file SHOULD NOT re-serialize values
>   that it did not change. This keeps diffs small.

Field block as specified — `SPEC.md:139-149`:

```
---
type: <Type name>                  # REQUIRED
title: <Optional display name>
description: <Optional one-line summary>
resource: <Optional canonical URI of the underlying asset>
tags: [<tag>, <tag>, ...]          # Optional
# ... provenance, trust, lifecycle, and computation families (see §5, §10)
# ... extension keys (see "Extensions" below)
---
```

Required — `SPEC.md:151-157`:

> - `type`: A short string that identifies the kind of concept… Example
>   values: `BigQuery Table`, `BigQuery Dataset`, `API Endpoint`, `Metric`,
>   `Playbook`, `Reference`, `Attested Computation`.
>   OKF does not register type values centrally. Consumers MUST accept unknown
>   types…
> `type` is the only key that is always required. A concept that has only
> `type` is fully conformant (§11).

Optional core — `SPEC.md:159-164`: `title` (display name; consumers MAY derive
from filename), `description` (one sentence; used by index generators, search
snippets, previews), `resource` (URI of underlying asset; absent for abstract
concepts), `tags` (YAML list of short strings; a scalar value is ONE tag,
`SPEC.md:679`).

Provenance family (all optional) — `SPEC.md:252-295`:

- `sources`: list of entries; each entry needs `resource` (REQUIRED in entry:
  absolute URL, in-bundle path, or a non-followable "scope descriptor");
  optional `id` ("SHOULD be present when the body cites the source",
  `SPEC.md:272`), `title`, and credibility signals `author` (actor),
  `usage_count` (int over the window), `last_modified` (timestamp).
- `usage_window`: `{ from, to }` sibling of `sources` framing every
  `usage_count`; per-entry override allowed — `SPEC.md:281`.
- Timestamp forms (normative table `SPEC.md:242-250`): RFC 3339 `date-time`
  (`"2026-06-30T14:00:00Z"`) or `full-date` (`"2026-06-30"`, meaning
  00:00:00Z that day). "No other form is valid." Consumers MUST accept quoted
  strings and YAML-native timestamps.

Trust family — `SPEC.md:297-335`:

- `generated`: `{ by, at }`; `by` REQUIRED in the mapping (actor, §7); `at` is
  the last *meaningful* change ("a trivial edit (format, whitespace, link
  repair) does not change `generated.at`" — `SPEC.md:306`).
- `verified`: list of `{ by, at }` events; both keys REQUIRED in an event,
  events missing either are ignored (`SPEC.md:314`); a bare mapping MUST be
  treated as a one-element list (`SPEC.md:315-319`).
- Trust tiers derived, not stored — `SPEC.md:323-335`: a verification event is
  **current** only when its `at` >= `generated.at` (or `generated` absent);
  tiers from current events only: none ⇒ `unverified`; only non-`human:`
  actors ⇒ `machine-confirmed`; any `human:<id>` ⇒ `human-reviewed`.
  "Trust tiers are advisory signals, not access control." — `SPEC.md:335`.

Lifecycle family — `SPEC.md:337-369`:

- `status`: `draft | stable | deprecated`; absent ⇒ `stable`; "A value that is
  not in this list is not `stable`" (`SPEC.md:347`).
- `superseded_by`: optional path to the replacing concept; meaningful only
  with `status: deprecated` (`SPEC.md:349-355`); move/retire guidance
  `SPEC.md:356`.
- `stale_after`: absolute instant; stale when `now >= stale_after`; unparsable
  value is never fresh (`SPEC.md:358-369`).

Computation fields (only meaningful for `type: Attested Computation`) —
`SPEC.md:516-528`: `runtime` (REQUIRED for this type; example values `bigquery`,
`postgres`, `dbt`, `python`, `Looker`); `parameters` (list of
`{ name, type, required }`; `name`/`type` REQUIRED per entry, `required`
defaults false; common types `string, integer, number, boolean, date,
timestamp` — `SPEC.md:521`); `computation` (path; else the first fenced block
in the `# Computation` section — locator rule `SPEC.md:594-600`); `executor`
(`{ resource, receipt: [field…] }`); `attester` (`{ resource }` — deterministic
no-LLM code taking a receipt, returning at least `{ ok: bool, reason? }`,
`SPEC.md:636`). "Consumers MUST NOT show a value as attested when the concept
has no `runtime` or no `attester`." — `SPEC.md:526`.

Bundle-root index metadata (the only frontmatter allowed in an `index.md`) —
`SPEC.md:459-479`: `okf_version` (quoted string), `title`, `description`
("An agent that has access to many bundles can read this sentence to select a
bundle" — `SPEC.md:474`), `license` (SPDX expression or path to a license
file). Regenerating producers MUST preserve this frontmatter (`SPEC.md:479`).

## 4. Knowledge-bundle conventions

- Bundle = directory tree of Markdown files, domain-independent layout —
  `SPEC.md:76-89`. Distribution: git repo (RECOMMENDED "because git supplies
  history, attribution, and diffs" — `SPEC.md:93`), tarball/zip, or
  subdirectory of a larger repo (`SPEC.md:91-95`).
- Reserved filenames at every level: `index.md` (directory listing + bundle
  metadata) and `log.md` (history); producers MUST NOT use them for concepts,
  consumers MUST NOT treat them as concepts — `SPEC.md:97-104`.
- Concept/asset/discovery rules — `SPEC.md:108-116`:
  - concept = `.md`, not reserved, frontmatter with non-empty `type`
    (`SPEC.md:112`);
  - "**A `.md` file that has no frontmatter, or no `type` in its frontmatter,
    is not a concept. Consumers skip it. It does not affect conformance.
    Validators SHOULD warn about it. This rule lets a bundle contain files
    such as `README.md`, `AGENTS.md`, `CONTRIBUTING.md`, and `SKILL.md`.**" —
    `SPEC.md:113`;
  - non-`.md` files are assets (linkable, embeddable, not concepts) —
    `SPEC.md:114`;
  - dot-paths are not part of the bundle — `SPEC.md:115`; consumers do not
    follow symlinks out of the bundle root — `SPEC.md:116`.
- Bundle-root identification: a root `index.md` with frontmatter "identifies
  the bundle root when the bundle is a subdirectory of a larger repository" —
  `SPEC.md:51`.
- Index files: any directory; body = headed sections of
  `* [Title](relative-url) - description` entries; entries SHOULD carry the
  linked concept's `description`; may be generated; consumers MAY synthesize
  when absent — `SPEC.md:440-457`.
- Log files: date-grouped (`## YYYY-MM-DD`, ISO 8601 mandatory), newest first,
  prose entries, no frontmatter — `SPEC.md:483-500`.
- `references/` subdirectory: conventional home for mirrored external
  material, run instructions, code; "It is only a naming convention" —
  `SPEC.md:408-410`.
- **No size limits anywhere**: no file, bundle, or count limits appear in the
  spec (grep for size/limit/bytes over SPEC.md returns only the YAML
  "core schema" line).
- Working example bundles: `bundles/acme_retail/` (hand-written, attested
  computations), `bundles/{ga4,stackoverflow,crypto_bitcoin}/` (agent
  produced) — `README.md:27-39`. Example root index with
  `okf_version: "0.3"`: `bundles/acme_retail/index.md:1-4`.

## 5. Relationships and references

- Links: standard Markdown links only. Resolution (`SPEC.md:377-385`): URI
  scheme ⇒ absolute URL; leading `/` ⇒ bundle-root-relative; anything else ⇒
  relative to the containing file. Both in-bundle forms valid; consumers MUST
  resolve both; values resolving outside the bundle root are external and MUST
  NOT be read from the local filesystem. Targets are RFC 3986 URI references,
  percent-encoded, case-sensitive.
- **Links are untyped**: "A link from concept A to concept B asserts a
  *relationship*. The text near the link tells the specific kind… The link
  itself does not. Consumers that make a graph view usually treat all links as
  directed edges of an untyped relationship. **Only `[text](target)` links
  (and reference-style links) are links. Other syntaxes, for example
  `[[wikilinks]]`, are not links in OKF.**" — `SPEC.md:398`. (v0.2
  recommended `/`-rooted links; v0.3 recommends file-relative for links in
  skill guidance — `skills/okf-generate/SKILL.md` procedure step 4.1 "because
  that form displays correctly on GitHub".)
- Typed relationships are explicitly deferred: "Typed relationships between
  concepts. Use links, path fields (§6.4), and extension keys (§4.1) until the
  community agrees on one form." — `SPEC.md:721`.
- Path fields (typed-by-position, not by link syntax): `resource`,
  `sources[].resource`, `computation`, `executor.resource`, `attester.resource`,
  `superseded_by` — `SPEC.md:404`.
- Bundle graph = links + path fields that resolve to concepts, as directed
  edges — `SPEC.md:412-417`.
- Cross-bundle / cross-project references: **not defined.** Path fields must
  resolve in-bundle or be absolute URLs; there is no bundle-to-bundle
  reference syntax. Consumers MUST NOT read out-of-root values locally
  (`SPEC.md:383`).
- Semantic relationships: per-claim attribution via Markdown footnotes keyed to
  `sources[].id` ("The footnote label is the join key into `sources`…
  Labels use a key, not a position… A stable `id` stays correct." —
  `SPEC.md:287-295`); lineage via links/path fields, "OKF has no dedicated
  lineage field… Deeper lineage (an explicit external `derived_from`, or data
  lineage) is out of scope for v0.3." — `SPEC.md:285`.
- Broken links: "Consumers MUST accept broken links… It can be knowledge that
  nobody has written yet." — `SPEC.md:400`.

## 6. Extension mechanism

- "Producers MAY add keys at any level, also inside mappings that this
  specification defines (for example a `sources` entry, `generated`, a
  `verified` entry, `executor`, or `attester`). Consumers MUST NOT reject
  documents that contain unknown keys. **A producer that modifies an existing
  file MUST keep the keys that it does not know. Future OKF versions will not
  define keys that start with `x-`. Producers SHOULD name their own keys
  `x-<producer>-<name>`, for example `x-acme-owner`. OKF does not keep a
  registry of these names.**" — `SPEC.md:168`.
- Extension of body: arbitrary headings allowed; only `# Schema`, `# Examples`,
  `# Computation` are conventional — `SPEC.md:174-180`. Body dialect is
  "CommonMark, with GitHub Flavored Markdown (GFM) tables and footnotes in the
  common `[^label]` form. Producers SHOULD NOT depend on other extensions." —
  `SPEC.md:172`.
- Extension of types: unregistered free-form strings (`SPEC.md:153-155`).
- Extension of actors: "Producers MAY use other schemes. Consumers MUST accept
  other schemes and treat them as non-human." — `SPEC.md:434`.
- Use cases are "layered on the core spec, not part of it"; a bundle that
  ignores them is still conformant — `README.md:108-110`; proposed via PR into
  `usecases/` (`README.md:112-118`; directory not yet present at HEAD).
- Enforcement in the shipped validator: unknown keys without the `x-` prefix
  produce an *info* finding only ("extension keys without the x- prefix",
  code I203) — `skills/okf-generate/scripts/validate.py:361-363`; known-key
  set at `validate.py:62-66`.

## 7. Identity, versioning, provenance, trust

- Document identity: **the file path.** "Concept ID: The path of the concept's
  file within the bundle, with the `.md` suffix removed." — `SPEC.md:55`.
  There is no content-addressed, global, or persistent identifier; moving or
  renaming a concept changes its identity (mitigation: leave a deprecated stub
  with `superseded_by`, `SPEC.md:356`).
- Revision history: **delegated to git.** "A git repository (RECOMMENDED,
  because git supplies history, attribution, and diffs)" — `SPEC.md:93`;
  bundle-side history is the optional human-oriented `log.md` (`SPEC.md:485`).
  The spec defines no revision identifiers for documents.
- Authorship: actor convention only — `generated.by` /
  `verified[].by` / `sources[].author`; forms `<producer>/<version>`,
  `human:<id>`, `team:<id>`, `process:<id>`, plus free schemes treated as
  non-human — `SPEC.md:421-436`. Only `human:` yields the human-reviewed tier
  ("A `team:` actor in `verified` gives the machine-confirmed tier, because a
  team name does not identify the person who did the check." —
  `SPEC.md:436`).
- Provenance: the `sources` family records derivation; credibility is inferred
  from signals, never stored as a score — `SPEC.md:276`.
- Trust: derived tiers from current `verified` events — `SPEC.md:323-335`;
  "an unverified concept… is never rejected" (`SPEC.md:240`, `SPEC.md:335`).
- Integrity/cryptography: **absent.** SPEC.md contains no occurrence of hash,
  signature, checksum, integrity, or immutable (grep over the file returns
  nothing). No anti-tamper or signing mechanism is defined or deferred.
- Attestation (runtime, per-run) is deliberately separate from `verified`
  (doc-level) and is *not stored in the bundle* — `SPEC.md:639-646`.

## 8. Agent-readability design and tooling

Design intent: progressive disclosure via generated `index.md` per directory
(`SPEC.md:442`), frontmatter-only scanning ("a consumer that wants a
tag-browsing view can [synthesize one]… by scanning frontmatter" —
`SPEC.md:106`; attestation discovery "from a scan of frontmatter" —
`SPEC.md:632`), `cat`-readability and git-native workflows
(`SPEC.md:7`, `README.md:50-55`).

Tooling inventory (all in the canonical repo at `527e81a`, except kcmd):

- **Validator** — `skills/okf-generate/scripts/validate.py` (605 lines,
  Python, standalone, Apache-2.0 header `validate.py:1-14`). Usage:
  `validate.py BUNDLE_ROOT [--json] [--strict] [--now DATETIME]`
  (`validate.py:23-29`); exit 0 clean, 1 errors (or warnings with --strict),
  2 usage. Only dependency: PyYAML (`validate.py:45-49`). Implements §11.1
  conformance as errors; other spec sections as warnings; staleness as info.
  Handles the v0.2 path fallback (`validate.py:229-232`).
- **Scanner** — `skills/okf-consume/scripts/scan.py`: frontmatter-only listing
  of concepts with ID/type/trust tier/status/freshness; filters
  `--type --tag --grep --current --stale --deprecated --unverified`; needs
  Python 3.9+ and PyYAML (`scan.py:1-17`, `SKILL.md` consume §2).
- **Agent skills** — `skills/okf-generate/SKILL.md` and
  `skills/okf-consume/SKILL.md`, Agent Skills format (agentskills.io),
  `license: Apache-2.0`, `publisher: google`; installable as a plugin for
  Claude Code / Codex CLI / Antigravity via `.claude-plugin/marketplace.json`
  (plugin `okf` v0.1.0, "Open Knowledge Format contributors"),
  `.agents/plugins/marketplace.json`, `.antigravity-plugin/plugin.json`
  (`README.md:252-274`).
- **Reference producer agent** — `src/reference_agent/` (Python package
  `reference-agent` 0.1.0, `pyproject.toml:19-36`): Google ADK-based BigQuery
  + web-crawl agent that writes bundles, plus a self-contained HTML graph
  viewer (`visualize` subcommand, Cytoscape.js + marked from CDN —
  `README.md:244-250`). Deps: `google-adk>=2.0`,
  `google-cloud-bigquery>=3.20`, `pyyaml`, `pydantic>=2.0`, `markdownify`
  (`pyproject.toml:24-30`) — heavyweight, proof-of-concept only
  ("The agent below is a proof of concept" — `README.md:22-25`).
- **Tests** — `tests/test_skills.py:144-207` exercises validate.py against the
  shipped bundles and synthetic error cases.
- **kcmd (TS)** — in the knowledge-catalog repo:
  `@google-cloud/kcmd` v0.2.5 (`kc:toolbox/mdcode/package.json:2-3`),
  Apache-2.0 (`package.json:46`); "Distributed as a TypeScript and Python
  libraries, a CLI tool (kcmd), and an MCP server" —
  `kc:toolbox/mdcode/README.md:14`. It bi-directionally syncs OKF bundles with
  GCP Knowledge Catalog (Dataplex) EntryGroups —
  `latest sibling: connectors/gcp-knowledge-catalog.md:1-9` (connector doc
  shipped in the canonical repo). CI for it only:
  `kc:.github/workflows/kcmd-ci.yml` (paths-filtered to `toolbox/mdcode/**`).
- **No MCP server specific to OKF itself**; no indexer beyond scan.py; no
  GitHub Actions in the canonical repo (git ls-tree at HEAD contains no
  `.github/`).

## 9. Compatibility with ordinary Markdown tooling

- Body dialect: "The body is CommonMark, with GitHub Flavored Markdown (GFM)
  tables and footnotes in the common `[^label]` form. Producers SHOULD NOT
  depend on other extensions." — `SPEC.md:172`.
- Frontmatter is the de-facto standard `---` YAML block; the README claims
  composition with "Notion, Obsidian, MkDocs, Hugo, Jekyll — already speak
  markdown plus YAML frontmatter, so bundles can be browsed, edited, or
  rendered without custom UI" — `README.md:78-81`.
- Diffs: frontmatter rule "A producer that modifies an existing file SHOULD
  NOT re-serialize values that it did not change. This keeps diffs small." —
  `SPEC.md:135`; README: "Pull requests, line-by-line diffs, blame, and review
  workflows just work" — `README.md:53-55`.
- Footnotes are the only GFM dependency beyond tables; renderers without
  footnote support show `[^label]` literally (not addressed by the spec).
- No statement about rendered output transformation; links are plain
  relative/absolute markdown links chosen so "that form displays correctly on
  GitHub" (`skills/okf-generate/SKILL.md`, step 4.1).
- Reserved filenames constrain only *concept* naming inside a bundle;
  README/AGENTS/SKILL.md files are explicitly tolerated non-concepts
  (`SPEC.md:113`).

## 10. License, attribution, branding

- All three repositories: Apache-2.0 (GitHub API `license.spdx_id`;
  `LICENSE.md` byte-identical across `knowledge-catalog` root, its `okf/`
  subdirectory, and the canonical repo — diff verified).
- Tooling files carry Apache-2.0 headers, e.g. `pyproject.toml:1-13`
  ("Copyright 2026 Google LLC"), `validate.py:2-14`.
- No separate license or notice for the spec itself beyond the repo LICENSE.
- Attribution: Apache-2.0 §4(c) retains normal notice requirements; nothing
  OKF-specific. Skills metadata says `publisher: google` but the canonical
  repo README/CONTRIBUTING carry **no** "official Google product" disclaimer
  (contrast `kc:README.md:25`).
- Trademark: Apache-2.0 §6 grants no trademark rights
  (`LICENSE.md:139-140`); no OKF-specific trademark or branding policy exists
  in either repo (grep for trademark/brand over SPEC/README/CONTRIBUTING
  finds only the license text). No constraint on using the name "Open
  Knowledge Format" is stated anywhere in the repositories.

## 11. Adoption cost for a minimal adopter

- **Smallest valid concept** (bundle conformance, `SPEC.md:650-659`): any
  `.md` file whose frontmatter parses as a YAML mapping and contains a
  non-empty `type`. Two-line example conformant with v0.3:

  ```markdown
  ---
  type: Note
  ---
  ```

  "A concept that has only `type` is fully conformant (§11)." —
  `SPEC.md:157`. A file with no frontmatter or no `type` is simply not a
  concept and "does not affect conformance" (`SPEC.md:659`) — so existing
  non-OKF markdown in a tree never breaks bundle conformance.
- **Recommended minimum bundle**: add a bundle-root `index.md` with
  `okf_version: "0.3"` plus `title`/`description`/`license` (`SPEC.md:459-479`;
  producers SHOULD include it — `SPEC.md:479`; the validator emits warning
  W125 when missing — `validate.py:260,302,308`).
- **Validation command**:

  ```
  python3 skills/okf-generate/scripts/validate.py <bundle-root> [--strict] [--json]
  ```

  (`validate.py:23-29`; requires only PyYAML). Reading side:
  `python3 skills/okf-consume/scripts/scan.py <bundle-root>` (Python 3.9+,
  PyYAML).
- **CI check examples: none ship.** The canonical repo has no GitHub
  workflows (verified via git ls-tree); validation is exercised through
  pytest (`tests/test_skills.py:154-207`). The only CI in any of the three
  repos covers the unrelated kcmd TS toolbox
  (`kc:.github/workflows/kcmd-ci.yml:1-13`). A CI gate would be self-authored,
  e.g. `python3 …/validate.py docs/ --strict` (exit code contract at
  `validate.py:26-29`).

## 12. Local comparison (read-only)

### graft graph nodes (`/home/sprime01/projects/sea-rs/graft/`)

- INDEX.md describes "Small markdown nodes summarising this repo… Each node
  carries prose plus exact `file:line`" (`graft/INDEX.md:3-5`) — 873 per-file
  wiring cards mirroring the source tree, 821 with extracted symbols
  (`graft/INDEX.md:12-13`).
- Sampled five nodes: `graft/crates/sea-forge-artifact-ip/src/lib.md`,
  `graft/crates/sea-forge-cell/src/cell.md`,
  `graft/docs/execution/journey/drive.md`,
  `graft/scripts/seed_approvals.md`,
  `graft/crates/sea-forge-domainforge/tests/conformance_m0_domainforge.md`.
- Format: H1 = source file path, then `- symbol · kind · Lx-Ly — signature`
  bullets. **No YAML frontmatter, no `type`, no title/description fields.**
  Under OKF §3.2 (`SPEC.md:113`) all 873 cards would be skipped as
  non-concepts (validator warning W120), and OKF conformance of a tree
  containing them is unaffected.
- Nodes are generated ("kept in sync with the code through git"; regenerated
  by `graft build` — root `AGENTS.md:130,173`), so OKF-ifying them would mean
  changing the graft generator, not hand-editing (hand-editing generated
  zones is forbidden by root `AGENTS.md` Never-list).

### Agent workbench conventions (`sea-rs/AGENTS.md`, `.agents/`)

- Root `AGENTS.md` carries its own cap: "Hard cap for this file: fewer than
  150 lines and no more than 32 KiB." (`AGENTS.md:133`); actual file: 175
  lines / 10,495 bytes (`wc`), i.e. already over the line cap while within the
  byte cap — no headroom for embedding a format spec there.
- `.agents/AGENTS.md` (36 lines) defines the workbench: normative `specs/`,
  non-normative `plans/`, immutable `evidence/`, read-only `reports/`,
  `skills/` (`.agents/AGENTS.md:7-11`); handoff contract is append-only
  line-based JSON objects in `CURRENT_STATUS.yaml` mirrored to
  `CURRENT_STATUS.md` (`.agents/AGENTS.md:15-19`).
- Sampled reports — `reports/frontend-audit-workbench-2026-09-04.md`,
  `reports/security-continuation-20261016.md`,
  `reports/godspeed-runtime-integration-e2e-recon.md`,
  `reports/interface-contracts/02-SEA-FORGE-CASE-SUBSYSTEM-SPECIFICATION.md`:
  **none carry YAML frontmatter**; metadata is H1 + bold key/value lines
  (e.g. "Audit Date:", "Evaluator:") or a leading prose abstract. Specs do the
  same: `specs/Shell-SPEC.md:1-3` has a prose "Status: Draft v0.1 (2026-07-10)"
  line, not a field.
- Under OKF, all of these are non-concepts (`SPEC.md:113`): coexistence is
  free; indexing them with OKF tooling would require adding frontmatter.

### DomainForge `.sea` semantic files (`/home/sprime01/projects/domainforge`)

- 64 `.sea` files; example `domainforge-core/examples/basic.sea` (7 lines):

  ```
  @namespace "auth"
  @version "1.0.0"

  Entity "User" in auth
  Resource "Token" units in auth
  Flow "Token" from "User" to "User" quantity 1
  ```

- A plain-text DSL with `@directive` headers — **not Markdown, no frontmatter,
  no overlap with OKF syntax.** OKF treats non-`.md` files as assets
  (`SPEC.md:114`), so `.sea` files inside a bundle would be linkable assets.
  Orthogonal: OKF could describe/point at `.sea` artifacts without touching
  their semantics. Note: local spec invariant says "DomainForge owns semantic
  meaning and canonical identity… No second ontology, hash scheme, or
  universal protocol" (`.agents/specs/cep-world-ref-migration.spec.md`
  Invariants §1) — a documentation-format adoption does not conflict with
  this; a semantic-role adoption would.

### Existing OKF usage

- `rg -il 'open knowledge format|okf_version|okf-version|^okf:'` over
  sea-rs, Horizon, cognate, cognate-workbench, godspeed_agent, domainforge,
  Context_Kernel (excluding node_modules/target): **0 matches, 9679 files
  searched** (rg --stats). No prior adoption anywhere.

## 13. Field-by-field comparison table

Legend: OKF v0.3 field → nearest local equivalent (with anchor) → verdict.

| OKF field / convention | Local equivalent | Verdict |
|---|---|---|
| `type` (required, unregistered string) | none in graft nodes / reports / specs; nearest code-level analog: `ArtifactStage`, `LifecycleStatus` enums in `graft/crates/sea-forge-artifact-ip/src/lib.md:47-52` | No equivalent (compatible; new dimension for markdown) |
| `title` | H1 of every local report/spec (`reports/frontend-audit-workbench-2026-09-04.md:1`) | Compatible; duplicate of H1 if both present |
| `description` | leading prose abstract of reports (`reports/security-continuation-20261016.md:2-9`); `summary` key in `CURRENT_STATUS.yaml` records | Compatible |
| `resource` | graft node H1 + `file:line` spans point at source artifacts (`graft/INDEX.md:4-5`) | Overlapping intent, no equivalent field; compatible |
| `tags` | none found in sampled files | No equivalent (compatible) |
| `generated {by, at}` | report bold metadata: "Evaluator: Antigravity AI", "Date:" (`reports/frontend-audit-workbench-2026-09-04.md:5-7`); `recorded_at` in `CURRENT_STATUS.yaml` | Same intent, different encoding; compatible (optional field) |
| `verified[] {by, at}` + trust tiers | none; governance via gates (`just check/test/proof`, root `AGENTS.md:88-97`) and immutable `evidence/` (`.agents/AGENTS.md:9`) | No equivalent; compatible; philosophy overlaps with evidence records |
| `status` (draft/stable/deprecated) | prose "Status: Draft v0.1" (`specs/Shell-SPEC.md:3`); spec version lines | Semantic overlap, encoding differs; compatible (optional; lowercase vocabulary differs from local prose) |
| `superseded_by` | `specs/archive/` directory convention (path-based, untyped) | No equivalent field; compatible |
| `stale_after` | none; freshness handled by `revision` counter in `CURRENT_STATUS.yaml` (`.agents/AGENTS.md:15`) | No equivalent; compatible |
| `sources[]` + `[^id]` footnotes | graft node inline `file:line` citation spans (`graft/INDEX.md:4-5`) | Overlapping intent (provenance), different mechanism; compatible |
| `okf_version` (root index.md) | none; `CURRENT_STATUS.yaml` `revision` is a different mechanism | No equivalent; compatible |
| `license` (bundle metadata) | repo-level `LICENSE` only | No equivalent; compatible |
| Reserved `index.md` / `log.md` | no `index.md`/`log.md` under `.agents/` or `graft/` root (find verified; four `index.md` exist deep under `graft/workbench|apps` as code-dir cards, all frontmatter-less ⇒ non-concepts) | Potential reserved-name collision only if a bundle root is placed above those directories; currently benign |
| "`.md` without frontmatter/type is a non-concept" (`SPEC.md:113`) | graft nodes, all reports, all specs, all workbench docs | **Compatible by design** — the entire local corpus would be conformantly ignored by OKF tooling |
| Frontmatter syntax (YAML 1.2, no dup keys, quote number-like values) | no local frontmatter to conflict with | Compatible |
| Body dialect CommonMark + GFM tables/footnotes | local markdown is ordinary GFM-style prose | Compatible |
| Links relative + `/`-rooted, untyped | local docs use inline spans and relative links; no typed links | Compatible |
| Extension keys `x-<producer>-<name>` | none | Compatible |
| Actor convention `human:` / `process:` / `<producer>/<version>` | report "Evaluator:" lines, agent-name conventions in reports (`reports/godspeed-runtime-integration-e2e-recon.md:4`) | Compatible; would need mapping when recording |
| DomainForge `.sea` DSL | OKF assets (`SPEC.md:114`) | Orthogonal |
| Attested Computation machinery (runtime/parameters/executor/attester) | sea-forge authority/evidence/settlement runtime (root `AGENTS.md:1-3`) | No equivalent in markdown; conceptually adjacent but a different layer; compatible as documentation |

**Conflicts found: none that are hard.** The only friction points are
(a) reserved filenames if a bundle root is placed above existing trees
containing `index.md` (currently four such files, all non-concepts), and
(b) OKF tooling silently skipping the entire existing corpus unless
frontmatter is added — a coverage gap, not a conformance conflict.

## 14. Absent / unverified

- No spec-status (draft/stable) declaration for OKF itself; no stability
  promise before 1.0 (`SPEC.md:699`).
- No content identity, hash, signature, integrity, or immutability mechanism
  (grep of SPEC.md: zero hits); identity is the file path (`SPEC.md:55`).
- No cross-bundle or cross-project reference syntax; out-of-root targets are
  external and unread locally (`SPEC.md:383`).
- No typed relationships (deferred, `SPEC.md:721`); no validity windows, drift
  signals, or `refuted` verification events (deferred, `SPEC.md:722`); no
  receipt/verdict wire formats or attester ABI (deferred,
  `SPEC.md:717-718`); no attestation caching (`SPEC.md:719`).
- No size limits, no file-count limits, no required tooling, no registry of
  types or extension keys (`SPEC.md:7`, `SPEC.md:155`, `SPEC.md:168`).
- No CI workflow in the canonical repo; no published package on PyPI/npm
  verified (reference-agent is `pip install -e .` from source —
  `pyproject.toml` has no `[project.urls]`; not checked against PyPI).
- Not verified: GitHub issue history (beyond open-issue count), release
  cadence, contributor count, whether the independent org repo is backed by
  any formal standards body, community adoption beyond this repo.
- Trademark status of the name "Open Knowledge Format" beyond Apache-2.0 §6
  (`LICENSE.md:139-140`): unverified; no policy document exists in the repos.

## 15. Observations and risks (evidence only; no recommendations)

1. **Governance churn: three homes in six months.** knowledge-catalog `okf/`
   frozen (`kc:okf/README.md:1-11`), GCP standalone repo deprecated
   (`canonical/README.md:3-7`, HEAD commit "Mark the repository as
   deprecated"), independent org repo created 2026-10-07 and holding v0.3
   (§1 table). Any pinned reference to the GCP URL in the task is already
   stale.
2. **Pre-1.0 instability is explicit policy.** "Before 1.0, a minor version
   MAY contain breaking changes" (`SPEC.md:699`); v0.3 shipped two breaking
   changes with fallbacks (`SPEC.md:731-735`), and v0.2 had two of its own
   (`kc:okf/SPEC.md:803-811`). Adoption today carries a moving-target risk
   that the spec itself acknowledges.
3. **Minimal conformance is genuinely tiny.** A concept is any `.md` with
   parseable YAML frontmatter and a non-empty `type` (`SPEC.md:112`,
   `SPEC.md:157`, `SPEC.md:650-659`); existing non-frontmatter markdown is a
   tolerated non-concept, explicitly including `AGENTS.md` and `SKILL.md`
   files (`SPEC.md:113`). This makes layered adoption (new artifacts OKF,
   legacy ignored) technically clean.
4. **The validator is dependency-light and self-contained.** One Python file,
   PyYAML only, argparse CLI with machine-readable `--json` and a `--strict`
   exit-code contract (`validate.py:23-29`, `validate.py:45-49`) — small
   enough to vendor or re-implement; but it ships with no CI wiring anywhere
   (§11), so a gate would be locally authored.
5. **OKF records trust signals but no integrity.** `generated`/`verified`
   (authorship and confirmation events) and `sources` credibility signals
   exist (`SPEC.md:252-335`), yet nothing in the spec addresses hashing,
   signing, or tamper-evidence (§7, §14). Trust tiers are advisory only
   (`SPEC.md:335`). A governed kernel whose contract is "process exit is not
   success unless settlement accepts the declared outcome" (root
   `AGENTS.md:3`) would still need its own settlement layer on top; OKF
   provides none.
6. **Identity is path-bound.** Concept ID = path minus `.md` (`SPEC.md:55`);
  renames break identity except via a deprecated stub with `superseded_by`
   (`SPEC.md:356`). Local systems use content digests for semantic identity
   (e.g. `DomainModelIdentity::canonical_digest()`,
   `world_ref = world:<name>@sha256:<digest>` —
   `.agents/specs/cep-world-ref-migration.spec.md` Invariants §1) — strictly
   stronger than anything OKF defines.
7. **Links are untyped and wikilinks are excluded.** "Other syntaxes, for
   example `[[wikilinks]]`, are not links in OKF" (`SPEC.md:398`); typed
   relationships are deferred to extension keys (`SPEC.md:721`). Any
   typed-edge requirement locally would live in `x-` extensions with zero
   registry backing (`SPEC.md:168`).
8. **Vendor-distance ambiguity.** The format is branded vendor-neutral and
   the repo is outside GoogleCloudPlatform, but it requires the Google CLA
   (`CONTRIBUTING.md:18-25`), skills declare `publisher: google`
   (`skills/okf-generate/SKILL.md:8`), the reference agent depends on Google
   ADK/BigQuery (`pyproject.toml:24-30`), and the primary connector targets
   GCP Knowledge Catalog (`connectors/gcp-knowledge-catalog.md:1-9`). The
   format itself is Apache-2.0 with no usage/attribution constraints beyond
   the license (§10).
9. **Ecosystem pressure is agent-first.** Distribution is via coding-agent
   skills and plugin marketplaces (Claude Code, Codex, Antigravity —
   `README.md:252-274`); human tooling is the proof-of-concept HTML viewer
   and ordinary markdown renderers (`README.md:78-81`,
   `README.md:193-250`). GFM footnotes are the only renderer dependency
   beyond tables (`SPEC.md:172`).
10. **Local reserved-name exposure is theoretical today.** `index.md` files
    exist in four code directories under `graft/workbench|apps` (find output,
    §12); all are frontmatter-less so no OKF consumer would treat them as
    concepts, but placing a bundle root above them would make `index.md`
    reserved for *new* concepts at those paths (`SPEC.md:97-104`).
11. **No existing local usage to migrate.** Zero matches for OKF markers
    across all seven local projects (§12), so any adoption is greenfield and
    carries no data-migration cost.
