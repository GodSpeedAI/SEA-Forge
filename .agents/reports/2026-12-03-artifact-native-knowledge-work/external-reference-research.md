# External reference research

Brief sections 14 and 15 (external systems, absorption candidates). Date: 2026-12-03.
Status: research input to the EGM brainstorm. No architecture is decided here.

Evidence tags used throughout:

| Tag | Meaning |
|---|---|
| [SRC] | I read the line myself, in the source clone or the local repository, at the revision named |
| [DOC] | Official documentation states it; URL and saved copy are cited |
| [RECON] | A read-only research agent recorded it with a `path:line` anchor in `recon/`; I did not re-read that line |
| [ABSENT] | Searched for and not found; the searches are listed in the recon file |
| [UNVERIFIED] | Could not be established from the material inspected |

Detailed inventories are in `recon/`. Every anchor I re-read is recorded in
`recon/first-hand-checks.md`.

## 1. The references at the revisions inspected

| Reference | Revision inspected | License | Size and activity |
|---|---|---|---|
| Claude Artifacts | official pages saved 2026-12-03 | proprietary; documentation only | not applicable |
| Plannotator, main repo `backnotprop/plannotator` | `f89a6aaa42208de6de607691fd26b51ccf30b4d0`, 2026-12-03 | `MIT OR Apache-2.0` [SRC] | about 880k non-blank non-test lines, 4,291 source files, 3,654 test files [RECON]; 14,978 commits, 10,572 of them in November 2026 [RECON] |
| Plannotator guides `plannotator/guides` | `3fc8c845ef66f0743ec472785aa5f9b7fcda9e21`, 2026-10-22 | **no license file, no license field, no SPDX identifier** [SRC] | two skills and a builder [RECON] |
| Open Knowledge Format | `open-knowledge-format/open-knowledge-format` @ `527e81aff55992be21507e97004286789126f88c`, 2026-11-18, spec v0.3 | Apache-2.0 [SRC] | `SPEC.md` 943 lines [SRC] |
| `JimLiu/open-artifact` | `c4b5a6162a25cfac6defe91cd0c0eb65c1fa863f`, 2026-12-03 | Apache-2.0 [SRC] | about 510k lines, 1,018 test files [RECON] |
| `13point5/open-artifacts` | `c032aeb738dfe15777d9b75fabe9eb5adb76906c`, 2024-07-24 | MIT [SRC] | archived; no test files found [SRC] |
| `xiagaohui/local-artifacts-for-claude-code` | `ddb479689c3d3d5f3b935b4cadf0cc23fe931bb3`, 2026-06-20 | MIT [SRC] | 517 lines of Python [RECON] |
| `anthropics/skills` | `6e83444ffacecd38b93d1be8381967de84a427f6`, 2026-12-01 | Apache-2.0 per skill, except `doc-coauthoring`, which has no license file in its directory [SRC] | official Agent Skills |

## 2. Claude Artifacts (official documentation only)

Source: `recon/external-claude-artifacts.md`; pages saved under `/tmp/egm-artifact-research/claude-artifacts/`.
Unofficial copies of system prompts were not used.

### 2.1 Documented mechanisms

| Mechanism | Documented behaviour | Anchor |
|---|---|---|
| When to create one | "It's significant and self-contained, typically over 15 lines. It's something you're likely to want to edit, iterate on, or reuse outside the conversation." | [DOC] `support-17153992-what-are-artifacts.txt:101-102` |
| When to create one, coding agent | "Use an artifact when terminal text is the wrong medium for what Claude produced: output that is easier to look at and interact with than to read line by line." | [DOC] `code-claude-com-artifacts.md:19` |
| Targeted edit | highlight the text, choose "Edit with Claude"; the edit is made where the text was marked | [DOC] recon section 3 |
| Concurrent editing | "Nothing is locked while Claude works. You can edit alongside Claude at any time, and the final say is always yours." | [DOC] `support-16923645-claude-docs.txt:58` |
| Stale publish | "If an editor publishes while Claude holds an older copy of the page, Claude Code refuses a publish built on that copy. Claude then merges its changes onto the newer version and publishes again." | [DOC] `code-claude-com-artifacts.md:149` |
| Versions | viewers "see each version you publish"; restoring an earlier version is recorded as its own entry | [DOC] `code-claude-com-artifacts.md:145`; recon section 5 |
| Live page | "a live, interactive web page that Claude Code publishes from your session to a private URL on claude.ai … updates in place as the session continues" | [DOC] `code-claude-com-artifacts.md:13` |
| Persistence | artifacts are saved to the account and can be found from any conversation | [DOC] recon section 6 |
| Network | Google Fonts plus `cdnjs.cloudflare.com`, `cdn.jsdelivr.net`, `cdn.tailwindcss.com`, `code.jquery.com`, `unpkg.com`, "and from no other external host" | [DOC] `code-claude-com-artifacts.md:416,492` |
| Size | "The rendered page must be 16 MiB or smaller." | [DOC] `code-claude-com-artifacts.md:421` |
| Origin | "a sandboxed `*.claudeusercontent.com` origin" | [DOC] `code-claude-com-artifacts.md:488` |
| Credentials | "The page never sees anyone's credentials; claude.ai makes the calls on the page's behalf." | [DOC] `code-claude-com-artifacts.md:229` |
| Source file | "must be `.html`, `.htm`, or `.md`" | [DOC] `code-claude-com-artifacts.md:419` |
| Codebase documents | "A document that belongs in the codebase, such as a README, stays a file." | [DOC] `code-claude-com-artifacts.md:356` |
| Sharing | private by default; Viewer, Commenter and Editor roles; external sharing off until an Owner enables it | [DOC] recon section 9 |

### 2.2 What is not public

No official statement was found for: per-conversation opt-out, several artifacts created in one
reply, the rule for choosing a type, default retention and the effect of deleting a chat, where
the coding agent keeps its source file before publishing, version granularity for chat artifacts,
and how connected capabilities behave inside the Agent SDK. `recon/external-claude-artifacts.md`
section 13 lists the pages checked.

### 2.3 Architectural distinctions from GodSpeed

| Dimension | Claude Artifacts | GodSpeed today |
|---|---|---|
| Where content lives | Anthropic's service (`claude.ai/artifacts`) | Horizon store records, Workbench PostgreSQL, Project files |
| Who can change content | the person directly, and Claude, on the same page | in Horizon a person may answer, pin, close and open; no operation changes content (H9.4) |
| Embedded apps | allowed inside a sandboxed third-party origin with a CDN allowlist | `iframe` and `script` are "not reachable states" in the surface grammar (H9.1); #146 plans a null-origin frame with `connect-src 'none'` |
| Network for generated content | fonts and five script CDNs | none by default (#146) |
| Identity of a revision | a published version | content digest (SDK `contentHash`, SEA-Forge `artifact-identity-v2`, Git blob ids) |
| Authority | plan-level settings and share roles | a closed operation catalog with P0 to P3 classes and separation of duty (H1 to H3) |

GodSpeed is stricter on network and richer on authority. Claude is ahead on one thing only: the
person and the agent edit the same object, and a stale write is refused rather than applied.

### 2.4 What transfers, and what does not

Transfers, as policy text rather than code:

1. **A stated creation rule.** Two sentences decide when an agent should externalise content.
   GodSpeed already has the place to put such a rule: the panel catalogue an agent reads before
   building a panel (`GET /desk/panels/catalogue`, described in `hz-int/src/app.ts:3511` as "The
   parts catalogue, in plain words, for agents choosing how to build a panel").
2. **Human precedence with stale-write refusal.** A write built on an older revision is refused
   and the writer merges. Horizon already applies this to answers (`ANSWER_NEEDS_REVISION`,
   H9.4); it does not apply it to content.
3. **Selection as the edit instruction.** The person marks the text and says what to change.

Does not transfer: the hosted service, the share-link model, the CDN allowlist (weaker than
#146), and any assumption from section 2.2.

## 3. Plannotator (source inspected)

Source: `recon/external-plannotator.md`.

### 3.1 What it is

A review tool for agent-produced plans and documents. When a coding agent asks for approval of a
plan, Plannotator replaces the approval dialog with a review page over the plan's Markdown file.
The person marks deletions, writes comments, answers questions, and approves or rejects. The
verdict returns to the agent as the approval decision. The plan file is never converted; it stays
the artifact. [SRC] `apps/hook/hooks/hooks.json`; `apps/hook/server/index.ts:3746-3780`.

### 3.2 Mechanism, in order

1. A `PermissionRequest` hook on `ExitPlanMode` starts the tool; a `PreToolUse` hook on
   `EnterPlanMode` improves context; a `SessionStart` hook prints an inbox reminder. [SRC]
2. The plan text arrives on the hook's standard input as JSON. [RECON]
3. A local HTTP server serves the review page. [RECON]
4. Approve prints an allow decision carrying the reviewed plan as `updatedInput`, "so the approval
   names the version the user saw, not a stale inline snapshot". [SRC]
5. Reject prints a deny decision whose message is the person's feedback. [SRC]
6. On the hook path the feedback is Markdown composed in the browser
   (`exportAnnotations`, default title `Plan Feedback`), not a structured payload. [SRC]
   `packages/ui/utils/parser.ts:1608-1625`.
7. A non-blocking variant writes a versioned host-result record to a side file that becomes the
   agent's next turn. [RECON]

The annotation record has three types (`DELETION`, `COMMENT`, `GLOBAL_COMMENT`) and optional
anchors for diffs, HTML elements, diagrams, image regions and question answers. [SRC]
`packages/ui/types.ts:23-27,83-118`.

### 3.3 License and dependencies

- Main repository: `MIT OR Apache-2.0`; contributions are dual licensed "without any additional
  terms or conditions", so there is no contributor agreement. [SRC] `package.json:7`,
  `CONTRIBUTING.md:5-18`.
- Guides repository: no license of any kind. [SRC] Its skills and builder must not be copied.
- The lockfile is Bun's and records no licenses, so transitive dependency licenses are
  unverified. [RECON]
- No copyleft licence was found in the inventory; vendored assets are Apache-2.0, OFL, CC0 and
  CC-BY-3.0 (one needs a credit line). [RECON]

### 3.4 Security posture

- "In remote mode the server listens on every interface (`0.0.0.0`) with no login, so anyone who
  can reach the port can use it". [SRC] `README.md:446`.
- Daily ping, usage reporting and a share URL are wired into the hook server. [SRC]
  `apps/hook/server/index.ts:107-108,1215-1221,1246`.
- Pages ship without a Content Security Policy by design; input is sanitised with DOMPurify.
  [RECON]

### 3.5 Separability

| Part | Size | Coupling | Reusable without the rest? |
|---|---|---|---|
| Annotation user interface | about 140k lines in `packages/ui` | React 19 and context heavy | no |
| Review-request protocol | about 200 lines of shape | the implementation sits in a 15-mode CLI | the shape, yes; the code, no |
| Markdown rendering | `parser.ts` 2,004 lines, `sanitizeHtml.ts` 131 lines | moderate | technically yes, but see 3.6 |
| Agent bridge | `host-result.ts` 340, `prompts.ts` 396, `exportFeedback.ts` 580 lines | low | yes, as a pattern |

Sizes from [RECON]. The conclusion of the inventory is that the patterns are more reusable than
the code.

### 3.6 Fit against existing primitives

| Plannotator element | GodSpeed primitive that already does this job | Gap |
|---|---|---|
| Intercept an approval gate | the `Decide` flow and P2 `human.answer` in Horizon's operation catalog (H3) | the Decide card shows text, not the artifact under decision |
| Review surface over the plan file | `document` block bound to a `file:` source in `horizon.surface/3` (H9.2) | `file:` may address only six frozen in-repo directories; no Project file |
| Comments anchored to text | the `ask` block and `annotate` | `annotate` is agent-only and panel-level |
| Diff view | `compare` block in both grammars (H11.3) | not wired to file revisions |
| Verdict returns to the agent | answers flow back through `GET /agent/panels/answers` | `answer.route`, which closes an answer, is refused at the door (R5-01) |

The surface grammar today states "Nothing here renders markup (REQ-UI-001)" and forbids `iframe`
and `script` (H9.1). Those are current properties with a security purpose (no string becomes
code), not permanent limits. Owner ruling R1 (2026-12-03) says Horizon's contract changes by
necessity; the necessity test for each candidate change is in `cross-reference-synthesis.md`
section 5.1.

### 3.7 Verdict on the four options in the brief

| Option | Assessment |
|---|---|
| Integrate as an optional Cognate Workbench capability | Not recommended. It brings its own CLI, HTTP server, hooks for about fifteen harnesses, telemetry and share service. That is a second host application beside Horizon and Workbench, which #135's two-surface decision and the no-silent-fallback rule both argue against. |
| Reuse selected components | Not recommended as code. The only cleanly separable pieces are the bridge prompts, and their value is the pattern they encode. The Markdown renderer cannot be used inside surfaces (3.6). |
| Adapt its interaction patterns through Horizon and Cognate primitives | **Recommended.** The pattern is: approval gate, review surface over the ordinary file, structured feedback, verdict as the decision. Each element has an existing GodSpeed primitive; the gaps are listed in 3.6 and are small. |
| Use solely as an external reference | Acceptable fallback if the adaptation in 3.6 is judged unnecessary or too costly for its benefit. Whether Horizon's contract may change is not the question (ruling R1). |

Maintenance obligation of any code reuse: the upstream project made 10,572 commits in one month.
A vendored copy would diverge within weeks.

## 4. Open Knowledge Format (spec v0.3)

Source: `recon/external-okf.md`; anchors below re-read by me (H5).

### 4.1 The canonical location in the brief is stale

- `GoogleCloudPlatform/knowledge-catalog/okf/` (the link in the brief) says of itself: "**Stop
  using the copy under `okf/` in this repository.** It is a frozen snapshot, no longer maintained".
  [SRC] `repo/okf/README.md:1-11`.
- `GoogleCloudPlatform/open-knowledge-format` says: "This repository is deprecated. OKF
  development has moved to open-knowledge-format/open-knowledge-format, which has the latest
  spec (v0.3)". [SRC] `canonical/README.md:4-7`.
- Current: `open-knowledge-format/open-knowledge-format`, `SPEC.md` line 3: "**Version 0.3**".

### 4.2 What a minimal adopter must do

| Requirement | Wording | Anchor |
|---|---|---|
| Shape | "a directory of Markdown files with YAML frontmatter. OKF has no schema registry, no central authority, and no required tools." | `SPEC.md:7` |
| Concept | a non-reserved `.md` file with frontmatter carrying a non-empty `type` | `SPEC.md:112` |
| Other files | "A `.md` file that has no frontmatter, or no `type` in its frontmatter, is not a concept. Consumers skip it. It does not affect conformance. … This rule lets a bundle contain files such as `README.md`, `AGENTS.md`, `CONTRIBUTING.md`, and `SKILL.md`." | `SPEC.md:113` |
| Minimum | "`type` is the only key that is always required. A concept that has only `type` is fully conformant" | `SPEC.md:159` |
| Optional keys | `title`, `description`, `resource`, `tags`; the provenance, trust and lifecycle families | `SPEC.md:161-166` |
| Extensions | "Producers MAY add keys at any level … Consumers MUST NOT reject documents that contain unknown keys." | `SPEC.md:168` |
| Bundle marker | a bundle-root `index.md` with `okf_version`, `title`, `description`, `license` | `SPEC.md:459-482` |
| History | a `log.md` of date-grouped prose entries, no frontmatter | `SPEC.md:483-502` |
| Distribution | git is recommended "because git supplies history, attribution, and diffs" | `SPEC.md:92` |

So the minimum change to support the canonical specification on a Markdown file is one
frontmatter key. The minimum change to mark a directory as a bundle is one `index.md`.

### 4.3 What OKF says about trust, and what it refuses to define

OKF separates the writer from the confirmer: `generated: { by, at }` and `verified: [{ by, at }]`,
"because the actor that *wrote* a concept is not necessarily the actor that *confirmed* it"
(`SPEC.md:299-305`). A trust tier is computed only from verification events at or after
`generated.at`: "When an agent rewrites a concept after a human review, the human did not read the
new text. Thus the concept is not human-reviewed until a human confirms it again."
(`SPEC.md:323-331`). And: "Trust tiers are advisory signals, not access control."
(`SPEC.md:335`).

It does not define:

| Concern | OKF position | Anchor |
|---|---|---|
| Content identity | "Concept ID" is the file path | `SPEC.md:55` |
| Integrity | no digest, signature or integrity field anywhere in the spec | [RECON] |
| Cross-bundle references | a target outside the bundle root "is external. Consumers MUST NOT read it from the local file system." | `SPEC.md:383` |
| Typed relationships | deferred: "Use links, path fields (§6.4), and extension keys (§4.1) until the community agrees on one form." | `SPEC.md:721` |
| Attestation | about a run; "it occurs at runtime, and the bundle does not record it" | `SPEC.md:643` |
| Stability | "Before 1.0, a minor version MAY contain breaking changes." | `SPEC.md:699` |

This matches the brief's rule exactly. An OKF `verified` entry is a line in a file. Whoever can
edit the file can write it. It describes; it does not settle.

### 4.4 Tooling and governance

- Validator: one Python script depending on PyYAML [RECON]. A default Cell install excludes
  Python (#135, NG4), so validation cannot ride on it.
- Two agent skills distributed through plugin marketplaces [RECON].
- The reference producer agent needs Google ADK and BigQuery and is a proof of concept [RECON].
- Spec changes need an issue-first review and a Google contributor agreement [RECON].
- The specification has had three homes in about six months [RECON].
- No existing OKF usage in the seven local projects searched [RECON].

### 4.5 Adoption boundary

| Artifact class | OKF? | Reason |
|---|---|---|
| Markdown written to be read again by people and agents: specifications, reports, research records, playbooks, design notes, skill documentation | yes, with `type` plus the optional families | the format was designed for this; adoption is one frontmatter key |
| `AGENTS.md`, `README.md`, `SKILL.md`, `CURRENT_STATUS.md` | no change needed | OKF skips files without `type` (`SPEC.md:113`) |
| Source code, `.sea` files, formal models | no | loss on conversion; OKF's own non-goal ("It does not replace them", `SPEC.md:43`) |
| Binary assets, spreadsheets, diagrams | no | an OKF concept may *point* at them with `resource` |
| Horizon panels, answers, notes, drafts | no | they are store records, not files |
| Cognate SDK artifact blobs | no | content-addressed bytes, not Markdown |
| graft nodes | no | generated by a third-party tool that owns their format (H4) |
| SEA-Forge registrations, RealityTrace rows | no | governed records with their own integrity rules |

### 4.6 Relationship to each GodSpeed mechanism named in the brief

| Mechanism | Relationship | Boundary rule |
|---|---|---|
| DomainForge and `.sea` | orthogonal. DomainForge has no document or artifact concept; "artifact" names emitted projection files | OKF may reference a `.sea` file; it never describes its semantics |
| Cognate artifact primitives | orthogonal. `ArtifactRecord` holds bytes and digests | OKF frontmatter is metadata on a file; the SDK record is metadata on bytes |
| Horizon and Workbench knowledge surfaces | consumer. A `type` lets a surface list concepts by kind | surfaces read frontmatter; they do not write it on the user's behalf without a P1 row |
| Context Kernel | consumer. It indexes documents for retrieval | whether its adapters ignore or parse frontmatter is unverified |
| GodSpeed-Agent developmental memory | none. It has no artifact primitive (recon H7 context) | not a dependency |
| SEA-Forge artifact identity, lineage and maturity | complementary. OKF `sources` can echo `derived_from`; `status` can echo lifecycle | identity, stage and attestation come only from SEA-Forge |
| RealityTrace evidence and provenance | complementary. An OKF `verified` event may cite a RealityTrace reference in an extension key | the citation is a claim until RealityTrace confirms it |

The actor convention maps without change: a person is `human:<id>`, a team `team:<id>`, a
process `process:<id>`, an agent `<producer>/<version>`; "Producers MAY use other schemes.
Consumers MUST accept other schemes and treat them as non-human." (`SPEC.md:434-436`). A GodSpeed
identity therefore has to be written under `human:` to earn the human-reviewed tier.

### 4.7 Risks of adoption

1. Pre-1.0 breaking changes. Mitigation: pin `okf_version: "0.3"` per bundle and revalidate on
   each minor release.
2. Governance churn. The specification moved twice in six months.
3. Path-only identity. GodSpeed identifies content by digest; OKF by path. A renamed file keeps
   its OKF identity only if a deprecated stub is left behind (`SPEC.md:356`).
4. No integrity. Nothing in OKF detects an edited `verified` line.
5. Vendor adjacency: contributor agreement, ADK-based tooling, a BigQuery reference agent.

## 5. External implementation candidates

### 5.1 The three repositories

| Repository | What it is, from the source | License | Reusable core | Why not absorb |
|---|---|---|---|---|
| `JimLiu/open-artifact` | a product: the agent writes a folder of files, a local Node daemon serves one editable page with comments, comments return to the agent through MCP tools and hooks; nine types; ids `art_<time><hex>` [RECON] | Apache-2.0 [SRC] | `@open-artifact/protocol`, folder-marker file formats, the comment-loop pattern [RECON] | about 510k lines; its daemon, harness integrations and model gateway duplicate Horizon and Workbench; multiplies maintained surface |
| `13point5/open-artifacts` | an archived chat clone; the model emits XML tags that are parsed into a panel; React artifacts point at an external renderer not in the repository [RECON] | MIT [SRC] | about 80 lines of tag parser [RECON] | the iframe has no `sandbox` attribute and messages are posted with `"*"` as target origin (`components/artifact/html.tsx:27-32,121-126`) [SRC]; archived since 2024; its prompt is unofficial copied text; depends on `@ffmpeg/core` [SRC] |
| `xiagaohui/local-artifacts-for-claude-code` | a Python MCP server holding one current artifact, served over loopback with live refresh [RECON] | MIT [SRC] | about 250 lines of publish-and-serve [RECON] | Python is excluded from default Cell installs (NG4); one artifact at a time; no identity or history |

### 5.2 What Anthropic publishes officially

| Item | Status | Evidence |
|---|---|---|
| Open-source implementation of the Artifact tool | none found | 119 repositories in the `anthropics` organisation, none named for artifacts; no package under Anthropic's npm scope [RECON] |
| The Artifact tool itself | official and closed | documented at `code.claude.com/docs/en/artifacts`; "Off by default in the Agent SDK" [DOC] |
| Agent Skills for producing artifacts | official and open | `web-artifacts-builder`, `frontend-design`, `canvas-design`, `algorithmic-art`, `theme-factory`, `brand-guidelines`, `docx`, `pptx`, `xlsx`, `pdf`, `webapp-testing`, `slack-gif-creator`, each with an Apache `LICENSE.txt` [SRC]; `doc-coauthoring` has no license file in its directory [SRC] |
| Agent Skills standard | official and open | required `name` and `description`; optional `license`, `compatibility`, `metadata`, `allowed-tools` [RECON] |

Third-party reproductions are everything in 5.1 and every `claude-artifacts` package on npm.

One bundled dependency needs care: `anthropics/skills` ships FFmpeg 7.0.2 under GPL-3.0
(`THIRD_PARTY_NOTICES.md:31`). A skill that pulls FFmpeg into a default install would break the
Rust-plus-Bun rule and add a copyleft obligation.

### 5.3 Absorption verdicts

| Candidate | Verdict | Obligation if taken |
|---|---|---|
| `web-artifacts-builder` and the design skills | absorb selectively through the existing Workbench skill mechanism, after a per-skill license check | each bundled script and dependency is reviewed; `doc-coauthoring` is not taken without a license |
| The build-then-bundle pattern (`init-artifact.sh`, `bundle-artifact.sh`, single HTML output) | reference for the generated-app path in #146 | none |
| `JimLiu/open-artifact` protocol | reference only | none |
| `13point5/open-artifacts` | reject | none |
| `xiagaohui/local-artifacts-for-claude-code` | reject | none |
| Plannotator code | reject; adapt the pattern (section 3.7) | none |

No candidate supplies anything that GodSpeed lacks except one pattern (concurrent human and
agent editing with stale-write refusal), and that pattern is documented by Anthropic rather than
implemented in any permissively licensed project of a size worth taking.

## 6. Corrections made to research drafts

| Draft claim | Correction | Record |
|---|---|---|
| Claude Code "writes the page to an HTML or Markdown file in a temporary directory outside your project" | Not present in the saved page or on a live re-fetch. Annotated as unverified in the recon file. | H8 |
| "Each publish becomes a version" | Not on the page in those words. The page says viewers "see each version you publish". | H8 |
| Context Kernel `Document` has a "stable content-hash id" | The id hashes `(source_id, external_id, uri)`, a location. Content is the separate `checksum` field. | H7 |
| OKF at the URL in the brief | Stale; v0.3 lives in a different organisation. | H5 |

## 7. Not verified

- Transitive dependency licenses of Plannotator (Bun lockfile records none).
- Whether Context Kernel adapters parse or ignore YAML frontmatter.
- Whether `ArtifactRecord.representations` is populated by any producer.
- Exact retention and deletion behaviour of Claude Artifacts (not documented).
- The number of block types the desk can draw on `main` as opposed to the integration branch.
