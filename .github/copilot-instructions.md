# BelizeChain — Core Blockchain Node

## Project Identity
- **Repo**: `BelizeChain/belizechain`
- **Role**: Layer 1 sovereign blockchain node (Substrate-based)
- **Language**: Rust
- **Branch**: `belizechain` (default)

## ⚠️ Live state — read this first

**This file holds conventions, not live values.** No spec versions, no host IPs, no
container counts — those drift, and a restated value is a second copy that cannot be
verified. This file previously said `spec_version = 110` and `10.0.0.229`; both had gone
stale by 2026-10-14.

→ **Read [`../docs/ECOSYSTEM_STATE.md`](../docs/ECOSYSTEM_STATE.md) before any claim about live
state and before starting work in this repo.** It carries the current chain / host /
endpoint facts (each with the date verified), the authority order for when documents
disagree, and the open workstreams.
**If this file and that one disagree about a live value, that one wins.**

### How to work here

- **Verify, don't infer.** Read the source or query the live system. Say "not verified"
rather than asserting — an unsourced factual claim is a defect, not a shortcut.
- **When a doc contradicts the code, the code wins**, and the doc is a bug to fix.
- **Put volatile facts in `ECOSYSTEM_STATE.md`, not here.** Conventions stay here.
- **Prove a fix changes behaviour** (test fails on the old code, passes on the new)
rather than only passing on the new.

## Agent conduct is enforced by hooks, not by asking

`.github/hooks/` contains three deterministic hooks — `preToolUse` ops guard,
`Stop` conduct guard, `SessionStart` rule injection. They are not suggestions and not
optional. Two consequences:

- A turn whose final message announces work without a tool call is **blocked** and you
  are forced to run the tool. Do not narrate intent; call the tool.
- High-impact Ceiba commands (`sudo`, `systemctl`, `docker compose up/down`, `rm -rf`,
  `ssh` to Ceiba) return `ask`, so state target, blast radius and rollback first.

Contract details, the two times this guard was silently dead, and how to verify it is
alive: `.github/hooks/README.md`. Test a hook only with a payload captured from
`GitHub Copilot Chat Hooks.log` — an invented payload tests nothing.

Which customization files load, when, and which copy wins: `docs/AGENT_SURFACE.md`.
A user-level `~/.config/Code/User/prompts/*.instructions.md` loads in **every**
workspace and overrides repo guidance by position — never put live project facts there.

## Architecture
- Core workspace: `node/`, `runtime/`, `pallets/`, `scripts/`, `tests/`, `docs/`
- 21 Belize-specific pallets in `pallets/` plus shared `pallets/common`: belizex, bns, community, compliance, consensus, economy, governance, identity, interoperability, justice, landledger, mesh, moderation, oracle, payroll, proximity, quantum, staking, storage-proof, whistleblower, zk-attestation
- Runtime topology source of truth: `Cargo.toml` workspace members plus `runtime/src/lib.rs` `construct_runtime!`
- Substrate runtime in `runtime/src/lib.rs`
- Node binary in `node/src/`
- Multi-stage Docker build: `paritytech/ci-linux:production` → `debian:bookworm-slim`
- Ports: 30333 (P2P), 9944 (RPC, unified HTTP+WS), 9615 (Prometheus). Legacy 9933 is not exposed by current SDK.

## Production Deployment (LIVE)
- **Primary Host**: `ceiba` (`100.119.97.38` over Tailscale; LAN `10.0.0.19`) — the stack moved here 2026-10-06, provisioned as `ceiba2` and renamed 2026-10-07. The original host (`100.81.45.25`, LAN `10.0.0.222`) is **decommissioned** — it ran the dead Chain C and runs no containers. Current host/chain/container facts live in `../docs/ECOSYSTEM_STATE.md`.
- **Runtime**: Docker Compose at `/opt/belizechain` (not `--dev`, not raw systemd)
- **Live Chain**: **Chain D ("Jade")** — see `docs/operations/CHAIN_LINEAGE.md`
- **Live Genesis**: `0xb2664568b41503c0661d576c08198ef3152b04ea76fee2c8a59216e88830b5ef` — **identical to Chain C's**, because D was re-genesised from C's spec. The hash alone does **not** identify the chain; use host + head height.
- **Live Epoch**: `BabeEpochDuration = 300` slots (~30 min). This is the **`testnet-fast-epoch` build feature**, used so a session rotation can be observed in minutes; the default build keeps 14,400 slots (~24 h) for mainnet
- **Live Runtime**: the current `spec_version` and the active upgrade/rollback blob hashes are recorded in **`../docs/ECOSYSTEM_STATE.md` §2.1** rather than here, because this line had drifted six versions behind before 2026-10-14. The durable part: upgrades ship as a hot `sudo.sudo(System::set_code(…))`, never a regenerated spec, and the genesis runtime embedded in `testnet-spec.json` is **107**, so a re-genesis boots at 107 and upgrades forward.
- ⚠️ **Any forward runtime upgrade MUST be built with `--features testnet-fast-epoch`.** A blob built without it silently changes the epoch length from 300 to 14,400 and permanently halts block import — that is exactly how Chain C died on 2026-10-04. `scripts/upgrade-runtime.py` refuses to proceed if the duration would change; always run its dry run first.
- ✅ `scripts/upgrade-runtime.py` no longer carries a default endpoint: `--rpc` is required (or `CEIBA_RPC_URL`), so it can never silently target a dead host. Pass `--rpc ws://100.119.97.38:9944` explicitly.
- **Primary Access**: `ssh wicked@ceiba` or `ssh wicked@100.119.97.38` (Tailscale)
- **LAN Fallback**: `ssh wicked@10.0.0.19` (wired; `10.0.0.229` was the WiFi address, disabled 2026-10-07)
- **Node Args**: `--chain /data/chain/testnet-spec.json --base-path /data/chain --rpc-port 9944 --prometheus-port 9615`
- **Chain Data**: `/data/chain/chains/belizechain_testnet`
- **Binding Note**: RPC is exposed on the host's Tailscale address (not localhost)
- **Runtime Ports**: `30333` (P2P), `9944` (RPC), `9615` (Prometheus)

## GitHub Secrets (on this repo)
Do not maintain a list here. Secret names are configuration, they drift, and a
stale list is how the Azure/ACR set survived a cleanup that was supposed to
remove them.

- Query the truth: `gh secret list`.
- The one secret this repo's CI actually needs and does **not** have is
  `BELIECHAIN_CI_TOKEN` (a fine-grained PAT with `Contents: read` on the six
  private sibling repos). Without it `docs-check.yml` fails on every scheduled
  run by design rather than reporting SKIP.
- 42 dead Azure/AKS secrets were deleted across all eight repos on 2026-11-07,
  and no workflow referenced any of them.

## Sibling Repos
| Repo | Role | Runtime Target |
|------|------|----------------|
| `BelizeChain/ui` | Maya Wallet + Blue Hole Portal (Next.js) | Ceiba/self-hosted plan |
| `BelizeChain/infra` | Compose + host infrastructure manifests | Ceiba/self-hosted plan |
| `BelizeChain/kinich-quantum` | Hybrid quantum-classical compute | Ceiba/self-hosted plan |
| `BelizeChain/nawal-ai` | Federated learning + privacy ML | Ceiba/self-hosted plan |
| `BelizeChain/gem` | Smart contracts (ink! 5.1.1) | Ceiba/self-hosted plan |
| `BelizeChain/pakit-storage` | DAG-based decentralized storage | Ceiba/self-hosted plan |

## Current Task Context
- Phase 1 COMPLETE: Ceiba host hardening + BelizeChain node running via Tailscale
- Phase 2 COMPLETE (2026-05-02; Maya Wallet added 2026-09-21; hostname routing added 2026-10-07): Pakit, Nawal, Kinich, GEM contracts, Blue Hole Portal UI, Maya Wallet, and the belizechain.org org site deployed and verified on Ceiba. Each public name serves its own frontend — apex/`www` the org site, `testnet.*`/`portal.*` the Portal, `wallet.*` the wallet, `explorer.*` the explorer — via the `$root_backend` map in `infra/nginx/nginx.conf`. The old `/wallet/` path now 301s to `wallet.belizechain.org`. Chain recovered from epoch-rotation stall and progressing
- **2026-09-29: chain re-genesised** after a 6-day stall caused by a zero-authority BABE epoch. See `docs/operations/EMPTY_EPOCH_STALL_AND_REGENESIS_2026-09-29.md` — it is the authoritative record for the current chain, and it supersedes the 2026-09-21 reset in part.
- Phase 3 IN PROGRESS: alerting live (Alertmanager → Telegram armed 2026-10-02); nightly postgres/chain/pakit backups live; backup/restore drill complete 2026-09-17 (non-destructive — live-restore drill awaits a maintenance window); Dependabot backlog cleared except flwr-blocked nawal `cryptography` ×2. Remaining: live-restore drill, host-console stability items (memtest/BIOS/kernel), multi-node testnet expansion
- Authoritative live ops docs: `docs/operations/EMPTY_EPOCH_STALL_AND_REGENESIS_2026-09-29.md` (current chain), `CEIBA_OPERATIONS_RUNBOOK.md` (node ops), `CEIBA_BASELINE_2026-05-02.md` (superseded snapshot), and `docs/deployment/PHASE2_CEIBA_SERVICES_PLAN.md`

## Dev Commands
```bash
cargo build --release                    # Build node
cargo test                               # Run all tests
docker build -t belizechain-node .       # Build Docker image
ssh wicked@ceiba                         # Access Ceiba node host (Tailscale)
docker -H ssh://wicked@ceiba ps          # Inspect live containers
docker -H ssh://wicked@ceiba logs ceiba-node --tail 200
curl -H "Content-Type: application/json" -d '{"id":1,"jsonrpc":"2.0","method":"system_health","params":[]}' http://100.119.97.38:9944
```

## Rules
- Follow `.github/instructions/belizechain_instructions.instructions.md` for Rust/runtime/review work
- Use the `BelizeChain` custom agent for multi-repo, review, or ops-heavy tasks
- Use the `BelizeChain Review` prompt for findings-first PR or audit review workflows
- No floating-point in consensus logic
- All state transitions must be deterministic
- Use `Result<T, Error>` — no `unwrap()` in production
- Treat `Cargo.toml`, `runtime/src/lib.rs`, `../docs/ECOSYSTEM_STATE.md`, and active operations docs as authoritative when prose docs disagree — in that order (code > state doc > narrative)
- For docs and sibling rollout state, prefer `docs/operations/CEIBA_OPERATIONS_RUNBOOK.md`, `docs/deployment/PHASE2_CEIBA_SERVICES_PLAN.md`, and `gh` repo metadata over older summaries
- Mark historical or generated architecture reports as snapshots when they no longer match the live branch
- High-impact ops commands should include preflight checks, blast radius, and rollback context before execution
- Keep deployment guidance aligned with current Ceiba self-hosted architecture
