# Spec 131 — governance `set_proposal_action`: upgrade runbook

> **STATUS: ✅ DEPLOYED 2027-01-01 18:56:48 UTC (block 1,247,508) — spec 131 / tx 7 live and verified.**
> The chain reports 131, blocks advance across the upgrade, `:code` matches the
> submitted blob, the epoch duration is unchanged at 300 slots, and `Governance`
> metadata now carries 50 calls ending in `set_proposal_action` (index 49).
>
> Keep this header accurate. A runbook that reads as "done" while the chain is
> one version behind is the exact drift `ECOSYSTEM_STATE.md` exists to catch.

## Why 131 exists

`Governance::submit_proposal` stores `action: None` and **no extrinsic wrote that
field**. Every approved proposal therefore failed `execute_proposal` with
`NoActionDefined`, and the runtime-upgrade chain written around it —
`execute_runtime_upgrade` (only writer of `PendingRuntimeUpgrade`) →
`ratify_runtime_upgrade` → `apply_pending_runtime_upgrade` — was unreachable from
any extrinsic. The non-Root `apply_pending_runtime_upgrade` path was proven only by
a unit test that wrote `PendingRuntimeUpgrade` directly.

Spec 131 adds the missing write: `Governance::set_proposal_action`.

## Build artefact (2027-01-01, built on Ceiba)

| | |
|---|---|
| Blob | `target/release/wbuild/belizechain-runtime/belizechain_runtime.compact.compressed.wasm` |
| Size | **1,623,252 bytes** (previous live blob, spec 130, was 1,625,636) |
| blake2b-256 | `6cc6e8873f45171e55690717097738bd669dd7892868cb90c6461364fd778827` |
| Copy | `artifacts/runtime-spec131.wasm` (workstation, gitignored) and `/data/runtime-spec131.wasm` (Ceiba) |
| Built by | `./scripts/build-runtime-blob.sh testnet` on Ceiba (`~/bc-bench`, branch `spec131` at `af7eebf`, warm `target/`) |
| Epoch proof | throwaway chain reported **duration 300 slots**, 1 authority, `PASS` |
| Build time | 1m 24s (warm cache) |

## Rollback artefact

| | |
|---|---|
| Blob | live spec 130 `:code` (still in `artifacts/runtime-spec130.wasm`, `/data/runtime-spec130.wasm`) |
| Size | 1,625,636 bytes |
| blake2b-256 | `94098bfdc191c80fadf0d481f72827196838e21b2945c0c8088f2dba057758c0` |

Rollback is `scripts/upgrade-runtime.py artifacts/runtime-spec130.wasm --rpc <url>
--without-checks --execute` (version goes down, so the check must be waived; root
only). Safe because 131 has **no storage-layout change** — the spec 130 runtime
simply ignores the new call index. Rollback also moves `transaction_version` back
7 → 6; clients re-read metadata either way.

## What 131 changes

| Area | Change |
|---|---|
| Calls | **NEW** `Governance::set_proposal_action(proposal_id: u32, action: ProposalAction<AccountId, Balance>)` at call index **49**, appended after `approve_monetary_authority` (48). Governance call count 49 → **50** |
| Behaviour | Same gate as `amend_proposal`: signed original proposer only (`NotProposalAuthor`), `block < voting_start` (`CannotAmendAfterVoting`), and the action is **write-once** — a second call fails with the new `ProposalActionAlreadySet` error. Sets `Proposal.action = Some(action)` and emits `ProposalActionSet { proposal_id, proposer }` |
| Types | `ProposalAction`, `Department`, `GovernanceParameter`, `EmergencyActionType` now derive `DecodeWithMemTracking` (required for every `Call` argument type under the current SDK) |
| Weights | Regenerated on Ceiba 2027-01-01 (`BENCH_MUL=1.25`, steps 50, repeat 20, performance governor + EPP). `set_proposal_action`: **22_817_500 ps, r1 w1**, proof 5899 B. The `emergency_override_proposal` hand-written AMENDMENT was dropped after its benchmark was switched to the `TreasurySpend` worst case (measured **r6 w5**; the amendment had derived r7 w5 from `execute_proposal`). Fresh measurement also corrected stale read counts (`finalize_proposal` now charges `VoteCommitments` + `ComplianceStats` → r3; `claim_participation_reward` r55 → r62; several others) |
| Storage | **none** — no storage layout change, no migration |
| Versions | `spec_version` 130 → **131**; `transaction_version` 6 → **7** (the extrinsic set grew, per the convention on `VERSION`) |
| Docs | `docs/developer-guides/pallet-apis-core.md` governance call list corrected to 50 (adds 46–49 and the missing conviction / monetary-authority / `ProposalActionSet` events) |

## Rehearsal (2027-01-01, throwaway chain on Ceiba)

The rehearsal chain embedded the **live spec 130** blob into `testnet-spec.json`
so the test started at the same state the live chain was in:

```bash
# Ceiba
python3 scripts/set-spec-code.py testnet-spec.json /data/runtime-spec130.wasm -o /tmp/spec130-rehearse.json
target/release/belizechain-node --chain /tmp/spec130-rehearse.json --tmp --validator \
    --node-key 0000…0001 --rpc-port 19956 --rpc-methods unsafe --no-telemetry --no-prometheus
# Alice BABE/GRANDPA keys inserted via author_insertKey (babe + gran, //Alice,
# pubkey 0xd43593c715fdd31c61141abd04a99fd6822c8558854ccde39a5684e7a56da27d)
# Workstation: ssh -f -N -o ExitOnForwardFailure=yes -L 127.0.0.1:19956:127.0.0.1:19956 wicked@ceiba
python3 scripts/rehearse-runtime-upgrade.py artifacts/runtime-spec131.wasm \
    --rpc ws://127.0.0.1:19956 --expect-spec 131 --expect-epoch 300 \
    --expect-tx-version 7 --key //Alice
```

Result: `spec (pre) 130` → `spec (post) 131`, `epoch (post) 300`, `tx (post) 7`,
**RESULT: PASS**.

Gotchas (same as 130):

- The node's RPC rejects a `Host` header that is not the node's own `127.0.0.1:<port>`
  ("Provided Host header is not whitelisted"). Tunnel on the **same port number**
  (`-L 127.0.0.1:19956:127.0.0.1:19956`), not an arbitrary local port.
- Ceiba's Python has no `substrateinterface`, so the rehearsal script runs from the
  workstation over that tunnel.
- Non-interactive SSH shells do not have cargo on `PATH`: `source ./env.sh` first.
- `scripts/bench_weights.sh` aborts unless the CPU governor is `performance` **and**
  EPP is not `power`/`balance_power`; Ceiba boots with `powersave` +
  `balance_performance`. Set both before the run and restore afterwards.
- `bench_weights.sh` refuses to touch `weights.rs` while it contains an `AMENDMENT`
  block. That is correct: the `emergency_override_proposal` amendment had to be
  replaced by a real benchmark (`TreasurySpend` worst case) before the regeneration
  was run with `ACCEPT_AMENDMENT_LOSS=1`.

## Deploy procedure (as executed, 2027-01-01)

```bash
cd /home/wicked/Projects/Belizechain/belizechain

# 1. Dry run against the live chain (requires --rpc; no default endpoint).
python3 scripts/upgrade-runtime.py artifacts/runtime-spec131.wasm \
    --rpc wss://testnet.belizechain.org/ws --key <sudo key>

# 2. Apply, only after the dry run is clean.
python3 scripts/upgrade-runtime.py artifacts/runtime-spec131.wasm \
    --rpc wss://testnet.belizechain.org/ws --key <sudo key> --execute
```

The sudo key was read from `/home/wicked/.belizechain-keys/sudo-2026-11-17.json`
**in process** (loaded into `sys.argv` in the invoking Python, never written to a
shell command line or printed). Dry run confirmed the derived keypair
`0xdc67b6bf…cab33` equals on-chain `Sudo.Key`; dry-run tx hash
`0x27e8c51e6873f3506ea570d31cc96110d631d2ab7e1f158c15a7331531da6c10`.

## Live verification (measured 2027-01-01, after the upgrade)

| Check | Result |
|---|---|
| Upgrade script | `SUCCESS`, extrinsic `0x9bd797ab97402375d1adcc84bae91c3812ec1eb0abbf671cfcbefb43ea06e846`, included block **1,247,508** (timestamp 18:56:48 UTC) |
| `state_getRuntimeVersion` | **spec 131, tx 7** |
| `:code` matches submitted blob | yes, `6cc6e887…7827`, 1,623,252 bytes |
| Metadata | `Governance` exposes **50** calls; last is `set_proposal_action` (index 49) |
| Block production | 1,247,508 → 1,247,531 within ~4 minutes — advancing |
| Epoch duration after upgrade | **300 slots** — unchanged |

## Post-upgrade checklist

- [x] `state_getRuntimeVersion` reports spec 131, tx 7
- [x] `:code` equals the submitted blob hash
- [x] `Governance` metadata lists `set_proposal_action` at index 49
- [x] `ECOSYSTEM_STATE.md` §2.1 updated to agreement at 131
- [x] blocks still being authored across **two** epoch boundaries (300 slots each ≈ 30 min)
      — an epoch misconfiguration only shows up at a boundary.
      Verified 2027-01-01 20:33 UTC: head **#1,248,479**, 971 blocks after the deploy block
      1,247,508 (>3 full 300-slot epochs), spec 131 / tx 7, still producing at ~6 s/block
- [ ] exercise the governance path end to end for the next upgrade:
      `submit_proposal` → `set_proposal_action(RuntimeUpgrade { code_hash })` →
      `cast_vote` → `finalize_proposal` (enactment delayed by
      `RuntimeUpgradeMinTimelock` = 100,800 blocks ≈ 7 days) → `execute_proposal`
      → `ratify_runtime_upgrade` (≥1 member of each house) → `GovernanceCouncil`
      collective motion (2/3 of 12) dispatching `apply_pending_runtime_upgrade`.
      Launch (14,400 blocks ≈ 24 h) + voting (7,200 ≈ 12 h) come first. Sudo stays
      the fallback until this path has run once end to end.
