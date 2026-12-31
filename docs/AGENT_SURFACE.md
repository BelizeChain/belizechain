# Agent surface — what loads, when, and which copy wins

Written 2026-12-12 after measuring the whole surface. It exists because the same
questions kept being answered from memory: *are those files used? are they one system?
are they current?* All three had the answer "no", and nothing recorded the fact.

Re-verify with the commands in each section rather than trusting the tables.

## What loads, and when

| Type | Location | Loaded | Consequence |
|---|---|---|---|
| `copilot-instructions.md` | `<repo>/.github/` | **Every turn**, every repo in the workspace | Must be small and correct. 8 of them load simultaneously in a multi-root window. |
| `*.instructions.md` | `<repo>/.github/instructions/` | **Every turn**, if `applyTo` matches | Same. `applyTo: "**"` means always. |
| `*.instructions.md` | `~/.config/Code/User/prompts/` | **Every turn, in every workspace** — `applyTo` does not scope them | This is the trap. See below. |
| `*.agent.md` | repo or user prompts folder | **Only when that agent is selected** | Body is not loaded during normal chat. Descriptions appear as choices. |
| `*.prompt.md` | `.github/prompts/` | **Only when invoked** | Not loaded otherwise. |
| `SKILL.md` | `.github/skills/<name>/` | Description only; body on demand | Only `belizechain` carries skills (36 files). |
| `hooks/*.json` | `.github/hooks/`, `~/.copilot/hooks/` | At **request start** for every event they declare | Deterministic. See `.github/hooks/README.md`. |

**Nothing in the tables is automatic truth — verify with:**

```bash
# What loads every turn in a workspace:
ls <repo>/.github/copilot-instructions.md <repo>/.github/instructions/
# What loads in EVERY workspace, regardless of repo:
ls ~/.config/Code/User/prompts/*.instructions.md
```

## The user-level trap

`~/.config/Code/User/prompts/*.instructions.md` load into **every** workspace. Measured
2026-12-12: all 11 were present in a BelizeChain session's context, including
`KANEK_AUDIT.instructions.md` (64K), `trading.instructions.md` (32K) and
`WEBSITE_AUDIT.instructions.md` (28K).

The cost is not only context. A user-level file competes with the repo's own rules and
wins by position, so a stale one overrides correct repo guidance. That is exactly what
`~/.config/Code/User/prompts/belizechain.agent.md` did: 358 lines claiming 16 pallets,
18-decimal DALLA, an AKS cluster and port 8002 — none of which existed any more.

**Rule: a user-level file holds conduct rules and routers. Never live project facts.**

Project-specific files belong in the repo they describe, under
`.github/instructions/`; CAD drafting instead uses an on-demand skill. See the dated
resolution table below for what remains at user level.

## Which copy wins — the split is deliberate

Not everything should be byte-identical. Measured 2026-12-12:

| File | Variants | Verdict |
|---|---|---|
| `agents/belizechain.agent.md` | 5 | **Intentional.** Each describes its own repo (belizechain = pallets, pakit = DAG/CID, ui = wallet/portal). Do not unify. |
| `agents/belizechain-ops.agent.md` | 3 | Intentional where repo paths differ. |
| `agents/belizechain-review.agent.md` | 3 | Intentional where severity domains differ. |
| `instructions/belizechain_instructions.instructions.md` | 4 | **Intentional.** `belizechain` adds Rust/pallet determinism rules; siblings carry multi-repo rules with their own `applyTo` globs. |
| `copilot-instructions.md` | 8 | Must differ. Repo-specific by definition. |
| `hooks/belizechain-ops-guard.py` | 1 | **Must be identical.** Was 3 variants from formatting drift; unified 2026-12-12. |
| `hooks/conduct-guard.py` | 1 | One copy only, in `belizechain`. One hook file is expanded once per workspace folder — 8 copies would be 8 processes per event. |

The distinction: files that encode *repo knowledge* differ on purpose. Files that encode
*a mechanism* (hooks) must have one definition, or they drift into different behaviour.

## Tooling migration, 2026-12-27

- Repo agents have unique `BelizeChain <repo>`, `<repo> Ops`, and `<repo> Review` names.
  Review agents declare only `[read, search, web]`.
- Copilot's single registration for conduct and ops hooks is
  `~/.copilot/hooks/agent-conduct.json`. Redundant repository `copilot-*.json` files
  were removed to avoid duplicate Copilot events. Local PascalCase registrations remain
  active because this session's measured runtime is Local; the scripts support both.
- The MarkItDown MCP uses Python 3.12 and `markitdown-mcp==0.0.1a9`; Python 3.15 cannot
  resolve its `onnxruntime` dependency.
- PowerShell 7.7.1 is installed and the PR-autopilot `Assert-GhReady` check passes.
- Infra no longer recommends or configures the retired Kubernetes/Helm workflow.
- `validate_surface.py` checks unique repo-agent names, reviewer permissions, canonical
  ops-guard bytes, native-hook duplicate suppression, and configuration syntax.
- Hook runtime execution still requires a fresh-session check; static tests are not
  proof of execution. See `.github/hooks/README.md` for the residual verification gaps.

## Snapshot of the surface, 2026-12-12

| Repo | copilot-instructions | instructions | prompts | agents | skills | hooks |
|---|---|---|---|---|---|---|
| belizechain | 123 lines | 1 | 3 | 3 | 36 files | 3 |
| ui | 109 | 1 | 1 | 3 | — | 1 |
| infra | 183 | 1 | 1 | 3 | — | 1 |
| kinich-quantum | 81 | 1 | 1 | 3 | — | 1 |
| nawal-ai | 85 | 1 | 1 | 3 | — | 1 |
| pakit-storage | 127 | 1 | 1 | 3 | — | 1 |
| gem | 80 | 1 | 1 | 3 | — | 1 |
| belizechain.org | 1142 | 1 | 1 | 3 | — | 1 |

Re-count before quoting these numbers:

```bash
for r in belizechain ui infra kinich-quantum nawal-ai pakit-storage gem belizechain.org; do
  echo "$r $(wc -l < $r/.github/copilot-instructions.md)"
done
```

## Drift found and fixed 2026-12-12

- `~/.config/Code/User/prompts/belizechain.agent.md`: 358 lines of stale facts → a
  64-line router. Old copy at `/tmp/belizechain.agent.md.bak` (not durable).
- `hooks/belizechain-ops-guard.py`: 3 formatting variants across 8 repos → 1.
- `hooks/belizechain-ops-guard.py` was **silently dead** — see its note in
  `docs/ECOSYSTEM_STATE.md` §4.4.2.
- `ui/.github/instructions/`: differed from `infra` by trailing whitespace only; now identical (`335f445d`).

## What is still open

- ~~Nine project-specific files still sit at user level and load into every workspace.~~
  **Done 2026-12-12** — see the next section.
- ~~`belizechain.org/.github/copilot-instructions.md` is 1142 lines and loads every turn
  in this workspace. Largest single block in the surface; worth splitting.~~
  **Done 2026-12-12** — 1145 → 400 lines.

## Resolved 2026-12-12

### User-level surface: ~207 KB → 67 KB

Every one of the 11 files in `~/.config/Code/User/prompts/` carried a **byte-identical
1536-byte copy** of the overriding-rules block that `universal-agent-rules.instructions.md`
already publishes with `applyTo: "**"`. Ten redundant copies, 14.9 KB per turn, each free
to drift on its own — the same defect class as a stale doc claim. They are now a 7-line
pointer, verified byte-identical before the rewrite (one md5 across all ten).

| File | Was | Now | Owner |
|---|---|---|---|
| `KANEK_AUDIT` | user | `kanek/.github/instructions/` | kanek (cross-repo: kanek + kanek.bz) |
| `nawal_instructions` | user | `nawal-ai/.github/instructions/` | nawal-ai |
| `creedava-instructions` | user | `CreedaVA/.github/instructions/` | CreedaVA |
| `trading` | user | `wicked-trading/.github/instructions/` | wicked-trading |
| `sauce_audit_guide` | user | `wicked-trading/.github/instructions/` | wicked-trading (Sauce is its trading system) |
| `WEBSITE_AUDIT` | user | stays | generic methodology, no project |
| `ai_audit_instructions` | user | stays | generic methodology, no project |
| `master_instructions` | user | stays | generic, by definition |
| `kaylee-cad-drafting` | user | `~/.copilot/skills/kaylee-cad-drafting/` | manual-only skill; migrated 2026-12-27 |
| `belizechain-shared` | user | stays | fallback for BelizeChain windows with no repo-local copy |
| `universal-agent-rules` | user | stays | `applyTo: "**"` — the one authoritative copy |

Backup of the pre-rewrite files: `/tmp/prompts-backup-20261212/` (**not durable**).
`trading.instructions.md` also gained the frontmatter it never had.

### `belizechain.org` split: 1145 → 400 lines

Reference material moved to `docs/`, rules that must be in context stayed:

- `docs/frontend-conventions.md` (570 lines) — §3 design system, §6 code conventions,
  §7 components, §8 CSS, §12 file layout.
- `docs/ecosystem-reference.md` (186 lines) — §5 sibling repos, Appendix A–D.
- Verified lossless: 1145 original lines, the only ones not carried across are the 13
  rows of the old table of contents.

### The machine-wide hook does load — measured

Open question from the earlier audit is closed. `~/.copilot/hooks/agent-conduct.json`
runs. Evidence, not assumption: the Code hook log shows `[Stop] Executing 1 hook` for the
event whose request began before the config was written at 20:40:45, then
`Executing 2 hook(s)` for all five events after it; `/tmp/conduct-guard.log` holds
11 entries = 5 × 2 + 1. The earlier `"cwd": "<user-level>"` marker was never going to
work — `cwd` comes from the request payload, not the config that launched the hook.

**Still unproven:** the `SessionStart` half. This session started before the config
existed, so it has not fired yet. It fires on the next new session.

## Memory reachability — fixed 2026-12-12

`/memories/repo/` held 71 files (~1.1 MB, `ceiba-deploy.md` alone 201 KB) that a new
session sees as **filenames only**. Nothing loaded their content, and a search for
`memories/repo` across all eight repos' `.github/` found exactly **one** reference.
The knowledge existed; the path to it did not.

- `/memories/repo/INDEX.md` — every file mapped to the trigger that should make it
  be read, grouped by domain (Ceiba ops, chain, gem, UI, services, CI, audits).
- `conduct-rules.py` (SessionStart) now names that index, so it is delivered rather
  than merely existing.

**This is the honest limit of the mechanism.** An index can tell a new session where
to look. Nothing can make it look, and nothing can catch it stating a wrong fact
confidently — there is no regex for a plausible claim. That is why CHECK 9 in
`check-doc-claims.sh` only checks values with a machine-readable source. Everything
else still depends on the reader.
