# Spec 130 — re-measured weights + pallet hardening: upgrade runbook

> **STATUS: ✅ DEPLOYED 2026-12-31 ≈23:42 UTC (block ≈1,235,962) — spec 130 / tx 6 live and verified.**
> The chain reports 130, blocks advance across the upgrade, `:code` matches the
> submitted blob, and the epoch duration is unchanged at 300 slots.
>
> Keep this header accurate. A runbook that reads as "done" while the chain is
> one version behind is the exact drift `ECOSYSTEM_STATE.md` exists to catch.

## Build artefact (2026-12-31, built on Ceiba)

| | |
|---|---|
| Blob | `target/release/wbuild/belizechain-runtime/belizechain_runtime.compact.compressed.wasm` |
| Size | **1,625,636 bytes** (previous live blob, spec 129, was 1,622,191) |
| blake2b-256 | `94098bfdc191c80fadf0d481f72827196838e21b2945c0c8088f2dba057758c0` |
| Copy | `artifacts/runtime-spec130.wasm` (workstation, gitignored) and `/data/runtime-spec130.wasm` (Ceiba) |
| Built by | `./scripts/build-runtime-blob.sh testnet` on Ceiba (`~/bc-bench`, branch `spec130` at `0918486`, warm `target/`) |
| Epoch proof | throwaway chain reported **duration 300 slots**, 1 authority, `PASS` |
| Build time | 4m 13s (warm cache) |

## Rollback artefact

| | |
|---|---|
| Blob | live spec 129 `:code`, read back from the chain before the upgrade |
| Size | 1,622,191 bytes |
| blake2b-256 | `4e65aa3abd9c54f591dc69107795cd5f6241ab3061bd5b7fbfa7f221258281b5` |
| Copies | `artifacts/runtime-spec129-live.wasm` (workstation), `/data/runtime-spec129-rollback.wasm` (Ceiba) |

Rollback is `scripts/upgrade-runtime.py <spec129 blob> --rpc <url> --without-checks --execute`
(version goes down, so the check must be waived; root only). Safe because 130 has **no
storage-layout change** — the spec 129 runtime simply ignores nothing it needs.

## What 130 changes

| Area | Change |
|---|---|
| Weights | the 2026-12-05 AC-power regeneration for economy, governance, identity, landledger, mesh and oracle (committed `96365c2`) — spec 129 still charged the 2026-11-07 numbers, under-charging the presence and residency gates by up to +55% |
| Weights | consensus and staking read-count corrections (`af02cd4`) |
| Hardening | 2026-12-27 governance / consensus / staking audit fixes with property tests, and a conservative emergency-override weight with fallback (`82553f1`, proptest clippy fix `5cb18e0`) |
| Storage | **none** — no storage layout change, no migration |
| Calls | **none** — no new pallet, no call-index change |
| Versions | `spec_version` 129 → **130**; `transaction_version` stays **6** |

## Rehearsal (2026-12-31, throwaway chain on Ceiba)

The rehearsal chain embedded the **live spec 129** blob into `testnet-spec.json` so the
test started at the same state the live chain is in:

```bash
# Ceiba
python3 scripts/set-spec-code.py testnet-spec.json /data/runtime-spec129-rollback.wasm -o /tmp/spec129-rehearse.json
target/release/belizechain-node --chain /tmp/spec129-rehearse.json --tmp --validator \
    --node-key 0000…0001 --rpc-port 19956 --rpc-methods unsafe --no-telemetry --no-prometheus
# Alice BABE/GRANDPA keys inserted via author_insertKey (session key, //Alice)
# Workstation: ssh -N -L 127.0.0.1:19956:127.0.0.1:19956 wicked@ceiba
python3 scripts/rehearse-runtime-upgrade.py artifacts/runtime-spec130.wasm \
    --rpc ws://127.0.0.1:19956 --expect-spec 130 --expect-epoch 300 \
    --expect-tx-version 6 --key //Alice
```

Result: `spec (pre) 129` → `spec (post) 130`, `epoch (post) 300`, `tx (post) 6`,
**RESULT: PASS**.

Gotchas that cost time:

- The node's RPC rejects a `Host` header that is not the node's own `127.0.0.1:<port>`
  ("Provided Host header is not whitelisted"). Tunnel on the **same port number**
  (`-L 127.0.0.1:19956:127.0.0.1:19956`), not an arbitrary local port.
- Ceiba's Python has no `substrateinterface`, so the rehearsal script runs from the
  workstation over that tunnel.
- Non-interactive SSH shells do not have cargo on `PATH`: `source ./env.sh` first.

## Deploy procedure (as executed, 2026-12-31)

```bash
cd /home/wicked/Projects/Belizechain/belizechain

# 1. Dry run against the live chain (requires --rpc; no default endpoint).
python3 scripts/upgrade-runtime.py artifacts/runtime-spec130.wasm \
    --rpc wss://testnet.belizechain.org/ws --key <sudo key>

# 2. Apply, only after the dry run is clean.
python3 scripts/upgrade-runtime.py artifacts/runtime-spec130.wasm \
    --rpc wss://testnet.belizechain.org/ws --key <sudo key> --execute
```

The sudo key was read from `/home/wicked/.belizechain-keys/sudo-2026-11-17.json` **in
process** (loaded into `sys.argv` in the invoking Python, never written to a shell
command line or printed). Dry run confirmed the derived keypair
`0xdc67b6bf…cab33` equals on-chain `Sudo.Key`.

## Live verification (measured 2026-12-31, after the upgrade)

| Check | Result |
|---|---|
| Upgrade script | `SUCCESS`, extrinsic `0x75c9f0c4dc7d2ef2c1611b052a8fc5e4d2d538d9e07d32e5d0040e4b9ba7b48e` |
| `state_getRuntimeVersion` | **spec 130, tx 6** |
| `:code` matches submitted blob | yes, `94098bfd…58c0`, 1,625,636 bytes |
| Block production | advancing — 1,235,962 → 1,235,974 shortly after the upgrade |
| Epoch duration after upgrade | **300 slots** — unchanged |

## Post-upgrade checklist

- [x] `state_getRuntimeVersion` reports spec 130, tx 6
- [x] `:code` equals the submitted blob hash
- [x] `ECOSYSTEM_STATE.md` §2.1 updated to agreement at 130
- [ ] blocks still being authored across **two** epoch boundaries (300 slots
      each ≈ 30 min) — an epoch misconfiguration only shows up at a boundary
- [ ] confirm the weights now enforced match the committed `DATE: 2026-12-05` values
