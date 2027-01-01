# Bridge Relayer — Scope

**Status: BUILT, RUNNING IN `observe` MODE.** The relayer lives in `infra/relayer/` and is
defined (commented out) in `infra/docker-compose.ceiba.yml`. It polls
`Interoperability.bridgeTransactions`, asks a foreign-chain adapter whether each deliverable
transaction has landed, and — in `confirm` mode — submits
`interoperability.confirmExternalDelivery`.

**Verified 2026-10-25** against `pallets/interoperability/src/lib.rs`,
`infra/relayer/`, `infra/relayer/contracts/`, and `infra/docker-compose.ceiba.yml`.
**Re-verified 2027-01-01** against the live chain (spec 131) and a local Hardhat EVM
receiver — one finalized value transfer was delivered and confirmed end to end; see
“First end-to-end delivery” below.

> This file previously said "NOT BUILT. No relayer exists in any repository" and described
> `CrossChainMessage` / `CrossChainMessages` / `acknowledge_message`. All three were removed
> in runtime spec 121 when the pallet's duplicate message path was collapsed into the
> `BridgeTransaction` path it should have used from the start. A scope document that
> describes a service as absent while it runs in the same repository is worse than no
> document, so the obsolete text is gone rather than annotated.

---

## The two gaps, and where they stand

### Gap 1 — outbound delivery: closed on chain, open off chain

`send_cross_chain_message` (call index 4) queues a `BridgeTransaction` with
`BridgeOperation::MessagePassing`, sharing `NextTxId`, `BridgeStatus` and `BridgeValidators`
with value transfers. `confirm_external_delivery` (call index 12) is the **only** writer of
`BridgeTransaction.external_confirmation`, and it requires the status to already be
`ReadyForExecution` or `Finalized` — that is, the threshold of ML-DSA-87 signatures must have
been met first.

What remains is a counterparty on a real foreign network: `BelizeBridgeReceiver.sol` was
deployed to a local Hardhat EVM on 2027-01-01 and delivered one live finalized value
transfer end to end (below), but it is not deployed on any public foreign chain. Until it
is, `observe` mode is the only honest configuration for `docker-compose.ceiba.yml` and the
pending backlog grows by design.

### Gap 2 — the trust model is a permissioned set, not a light client

`BridgeValidators` is an allowlist of ML-DSA-87 keys. The EVM receiver is an allowlist of
`secp256k1` addresses. **Neither chain can read the other's set**, so the two are independent
registries that can drift. `infra/relayer/scripts/check-validator-sets.mjs` compares them and
exits non-zero on drift; nothing enforces agreement.

Closing this properly needs `pallet_beefy` + `pallet_beefy_mmr` in the runtime, which is how
Polkadot proves finality to a foreign chain. Neither pallet is present in `construct_runtime!`.
That is the hard blocker, and it is a runtime change, not a relayer change.

---

## Prerequisites before the relayer may leave `observe`

| # | Item | Where | State |
|---|---|---|---|
| 1 | `confirmExternalDelivery` on the live chain | runtime upgrade to spec 121 | **Done** — live since spec 121; used on live tx 1 on 2027-01-01 (block 1,247,945) |
| 2 | `BelizeBridgeReceiver` deployed on the target chain | external | **Local Hardhat EVM only** (2027-01-01, chain 31337, `0x5fbdb231…0aa3`) — no public foreign chain |
| 3 | Validators registered with both a PQ key and an EVM address | `register_bridge_validator` + `set_evm_address` | **Done 2027-01-01** for the three bridge validators (oracle-1/2/3, KYC L3) |
| 4 | Validator sets reconciled | `scripts/check-validator-sets.mjs` → `ALIGNED` | **PASSED 2027-01-01** — live chain vs the Hardhat receiver (3 validators, threshold 3) |
| 5 | Trust model documented as-is, not as trustless | this file | Done |

Item 2 is now done only against a local EVM. A relayer configured for `confirm` mode still
has nothing on a public network to confirm, so the remaining blocker is a real foreign-chain
deployment plus funded signer keys.

---

## First end-to-end delivery (2027-01-01)

Live bridge transaction **1** — `LockAndMint` of **99.2 DALLA** (99,200,000,000,000 base
units) to `0x9858effd232b4033e47d90003d41ec34ecaeda94`, already `Finalized` with 3/3 ML-DSA-87
signatures but `external_confirmation: None` — was delivered on a local Hardhat EVM
(chain 31337) and confirmed back on the live chain.

1. **Validators.** All three bridge validators (oracle-1/2/3, KYC L3) called
   `set_evm_address` with fresh secp256k1 addresses; their keys are held on Ceiba at
   `/opt/belizechain/keys/bridge-evm-{1,2,3}.json` (mode 0600).
2. **Receiver.** `BelizeBridgeReceiver` deployed at
   `0x5fbdb2315678afecb367f032d93f642f64180aa3` with those three addresses, threshold 3, and
   `BELIZE_GENESIS` = live genesis `0xb2664568…b5ef`. `check-validator-sets.mjs` returned
   **ALIGNED** against `wss://testnet.belizechain.org/ws`.
3. **Asset.** `BelizeWrappedToken("Wrapped DALLA", "wDALLA", 12, receiver)` at
   `0xe7f1725e7734ce288f8367e1bb143e90bb3f0512`, wired with `setAssetToken(0, token)`.
4. **Digest parity.** `valueDeliveryDigestFor` in `src/submit/deliver.ts` and the contract's
   `valueDigest(1, 0, 99200000000000, recipient)` view both returned
   `0x253dacb9845b84eff94f461c95287d5d520bc531d4ac4b05515a3afd6b7910a0`.
5. **Delivery.** `deliverValue` with the three sorted validator signatures succeeded in
   `0xee21c8d61076c51587fea463446b1a60a10746d89984056a6576b262b5d4bb36` (gas 152,438),
   minting 99,200,000,000,000 wDALLA to the recipient and setting `delivered[1] = true`.
6. **Confirmation.** `interoperability.confirmExternalDelivery(1, 0xee21…bb36)` signed by
   oracle-1 in live block **1,247,945** (extrinsic `0x72f764ec…9ae2`), event
   `ExternalDeliveryConfirmed`. `BridgeTransactions[1].external_confirmation` now holds that
   hash where it was previously unset.

What this does **not** establish: the “foreign chain” was a local Hardhat node with throwaway
dev accounts and no persistence — not a public network. There is still no inbound (return)
relayer path, and the receiver has never been deployed to a chain anyone else can reach.

---

## The service as built

```
infra/relayer/
  src/main.ts                 ← connect, migrate, poll loop, metrics server
  src/relayer.ts              ← one pass: read → filter → observe → confirm
  src/config.ts               ← fail-closed env parsing
  src/state.ts                ← postgres: processed ids, idempotency
  src/adapters/types.ts       ← ChainAdapter interface
  src/adapters/null.ts        ← observes nothing, authorises nothing
  src/adapters/evm.ts         ← eth_getLogs over the receiver's events
  src/submit/                 ← RLP, ABI, EIP-1559 signing, delivery submission
  contracts/                  ← BelizeBridgeReceiver.sol, BelizeWrappedToken.sol
  scripts/compile-contracts.mjs
  scripts/check-validator-sets.mjs
  scripts/deploy-receiver.mjs ← deploy the receiver (or a second instance)
  scripts/deploy-token.mjs    ← deploy BelizeWrappedToken + setAssetToken
  scripts/deliver-message.mjs ← sign + submit deliverMessage
  scripts/deliver-value.mjs   ← sign + submit deliverValue, then check the mint
  scripts/evm.mjs             ← shared JSON-RPC / EIP-1559 script helpers
```

| Concern | Shape |
|---|---|
| Runtime | Node 24 + TypeScript (ESM, `--experimental-strip-types`), no build step needed to run |
| Compose | `relayer` service in `docker-compose.ceiba.yml`, internal only, no published port |
| Chain access | `ws://ceiba-node:9944` (in-network) |
| Signing | SS58 seed from `/opt/belizechain/.env`, never baked into an image |
| Foreign signing | `secp256k1` via `@noble/curves`; the signed bytes are re-decoded and the signer recovered in tests |
| Idempotency | `relayer.message_acks` in postgres — a restart does not re-submit |
| Failure mode | Refuses to confirm unless the adapter names the exact foreign transaction hash |
| Monitoring | `belizechain_relayer_{pending_messages,confirmed_total,errors_total,...}` |

Non-negotiables, given the pallet's design:

- The relayer is a **permissioned bridge validator**, not an anonymous participant. It must pass
  KYC L3 and be registered before it can submit anything.
- Every bridge transaction carries ML-DSA-87 signatures (`provide_pq_signature`) before it is
  deliverable. Key handling is the whole security model — compromise equals escrow drain.
- `dispute_bridge_transaction` exists, so a wrong submission is contestable, not final. That is
  a safety net, not a licence to be sloppy.

---

## Effort, honestly

| Piece | Size | Risk | State |
|---|---|---|---|
| `confirm_external_delivery` extrinsic + benchmark + weights + tests | Small | Low | **Done** (spec 121) |
| `set_evm_address` registry + reconciliation script | Small | Low | **Done** (spec 121) |
| Relayer service + EVM adapter + contract | Medium–Large | Medium | **Done, undeployed** |
| Deploying the receiver to a foreign testnet | Medium | Medium | **Local Hardhat EVM only** (2027-01-01); no public testnet |
| Key management for ML-DSA-87 signers | Medium | **High** — this is the money | Not started |
| Light-client verification (BEEFY) | Large — runtime feature, not a service | **High** | **Blocked**: neither pallet is in the runtime |

**Do not point `confirm` mode at a public chain until items 1–4 hold there.** They hold
against the local Hardhat EVM only (2027-01-01). Everything except a public foreign
deployment is built; that deployment is the actual project.

---

## Recommendation

1. **Now, cheap:** leave the relayer in `observe` and alert on backlog growth. That is a real
   signal about the bridge's readiness, not noise.
2. **Before any foreign deployment:** decide whether this bridge is permissioned-and-documented
   or trustless-and-BEEFY. Both are legitimate; only the first is reachable today.
3. **When a target chain is chosen:** deploy `BelizeBridgeReceiver` + `BelizeWrappedToken`,
   register the validators on both sides, and require a green
   `check-validator-sets.mjs` before flipping `RELAYER_MODE=confirm`.
