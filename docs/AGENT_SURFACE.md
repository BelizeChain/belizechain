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

`trading.instructions.md` still has no frontmatter, so it cannot be scoped even if
someone wants to. Project-specific files (`KANEK_AUDIT`, `WEBSITE_AUDIT`,
`creedava-instructions`, `kaylee-cad-drafting`, `nawal_instructions`,
`sauce_audit_guide`, `ai_audit_instructions`, `master_instructions`, `trading`) belong
in the repo they describe, under `.github/instructions/`.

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

- Nine project-specific files still sit at user level and load into every workspace.
  Moving them to their own repos needs the owner's approval, because it changes which
  workspace they are active in.
- `belizechain.org/.github/copilot-instructions.md` is 1142 lines and loads every turn
  in this workspace. Largest single block in the surface; worth splitting.
