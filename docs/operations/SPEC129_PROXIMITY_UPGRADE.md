# Spec 129 — Proximity + Residency: upgrade runbook

> **STATUS: PLAN — NOT DEPLOYED.**
> Written 2026-12-03. The code is committed and pushed; the live chain still
> reports **spec 128 / tx 5**. Do not describe 129 as live until
> `state_getRuntimeVersion` returns it.
>
> Keep this header accurate. A runbook that reads as "done" while the chain is
> one version behind is the exact drift `ECOSYSTEM_STATE.md` exists to catch.

## What 129 changes

| Area | Change |
|---|---|
| New pallet | `pallet_belize_proximity` at **index 40** — short-lived, single-use proof-of-presence |
| New storage | `identity::ResidencyOf` (starts **empty**), `proximity::*` (starts empty) |
| New calls | `identity::set_residency` (20), `proximity::attest_presence` (0), `proximity::revoke_presence` (1) |
| New gates | `landledger::{register_property, transfer_property, approve_transfer}` require Citizen/Resident; transfers also consume `InPersonTap` |
| New gates | `economy::process_tourism_payment` consumes presence of either method |
| Fixed | `mesh::register_node` had **no** coordinate check; `update_node_location` accepted the whole planet |
| Versions | `spec_version` 128 → **129**, `transaction_version` 5 → **6** |

`transaction_version` moves because the extrinsic set grew. Every new call index
was appended after the previous maximum, so no existing index changes meaning —
which is what keeps an in-flight transaction from being reinterpreted.

---

## ⚠️ Prerequisite: the residency backfill is a decision, not a script

`ResidencyOf` starts **empty**, and `Unknown` **denies** — deliberately, because
an unrecorded residency is an absence, not a permission. The consequence is
concrete:

**After this upgrade, land registration and land transfers fail for every
account until `set_residency` is called for it.** Error: `OwnerNotBelizean` /
`BuyerNotBelizean`. Tourism payments fail too, with `TourismPresenceRequired`,
until a witness attests presence.

This is correct fail-closed behaviour, but it changes what a live testnet can
do. **Determine residency before deploying, not after.** Two acceptable orders:

1. **Deploy, then immediately backfill** the accounts that need it. Land is
   unusable for the window in between. Acceptable only if nobody depends on
   land today.
2. **Backfill in the same block range as the upgrade**, via a batched
   `utility.batch` of `set_residency` calls submitted with the sudo key
   straight after `set_code`. Land is never usable-by-nobody, but a batch that
   is malformed mid-flight leaves part of the set recorded.

Who is a Citizen or permanent resident is a **legal determination**. Do not
infer it from KYC level, from land ownership, or from anything on chain — a
fully-verified account is exactly the case the gate exists to refuse. If a list
does not exist, the answer is "get the list", not "guess".

### Backfill shape

`ResidencyOrigin` is `TechnicalCouncilSuperMajority` on Ceiba, i.e. a council
motion. On testnet the `//Alice` sudo key can dispatch the same call directly:

```python
# One account per call; batch with utility.batch_all if doing many.
call = api.compose_call(
    call_module="Identity",
    call_function="set_residency",
    call_params={"account": "<SS58>", "residency": "Citizen"},  # or "Resident"
)
```

`set_residency` **rejects `Unknown`** — absence already means it, so writing it
could only serve to erase an audit trail.

**Verification after backfill:**

```bash
# Read back the recorded value; absence reads as Unknown, which denies.
python3 - <<'PY'
# identity::ResidencyOf is a plain StorageMap keyed by AccountId
PY
```

---

## Deploy procedure

```bash
cd /home/wicked/Projects/Belizechain/belizechain

# 1. Build a deployable blob. NEVER hand-type the cargo line:
#    BabeEpochDuration is compile-time (300 with testnet-fast-epoch, 14_400
#    without). A blob built without the feature permanently halts block import
#    at the next epoch boundary — that is how a previous chain died.
./scripts/build-runtime-blob.sh testnet

# 2. Dry run. Prints on-chain spec, blob spec, and the pre/post epoch duration.
#    It aborts if the epoch length would change.
python3 scripts/upgrade-runtime.py \
    target/release/wbuild/belizechain-runtime/belizechain_runtime.compact.compressed.wasm \
    --rpc ws://100.119.97.38:9944

# 3. Apply, only after the dry run is clean.
python3 scripts/upgrade-runtime.py <same blob> \
    --rpc ws://100.119.97.38:9944 --execute

# 4. Backfill residency (see above), then verify land end-to-end.
```

## Rollback

`set_code` refuses a **stale** blob but happily accepts one with the **wrong
features**, so a rollback is a forward-only operation in practice:

- Keep the spec **128** blob on the host before upgrading. Rollback uses
  `--without-checks` (root only), because the version is going *down*.
- Rolling back after residency data exists **loses that data** if the old
  runtime does not know `ResidencyOf`... it does not, which is fine — the map
  is inert, not corrupt, and a re-upgrade to 129 reads it again. Rolling back
  does **not** delete it.
- Rolling back after presence attestations exist leaves the same situation:
  inert storage, no corruption.

So 129 is safe to roll back to 128 and re-apply, provided the epoch feature set
is correct in both blobs.

## Post-upgrade checklist

- [ ] `state_getRuntimeVersion` reports spec 129, tx 6
- [ ] blocks still being authored across **two** epoch boundaries (300 slots
      each ≈ 30 min) — an epoch misconfiguration only shows up at a boundary
- [ ] `ResidencyOf` reads back for every backfilled account
- [ ] one land transfer end-to-end: attest tap → set residency on buyer →
      `transfer_property` → `approve_transfer`
- [ ] one tourism payment end-to-end: attest presence → `process_tourism_payment`
- [ ] `ECOSYSTEM_STATE.md` updated from "repo 129 ≠ chain 128" to agreement
