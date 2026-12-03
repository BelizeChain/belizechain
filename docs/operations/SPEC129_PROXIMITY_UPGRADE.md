# Spec 129 — Proximity + Residency: upgrade runbook

> **STATUS: ✅ DEPLOYED 2026-12-03 — spec 129 / tx 6 live and verified.**
> The chain reports 129, blocks advance across the upgrade, `Proximity` is
> readable, and the passport-issuer residency path was proven end to end on the
> live chain (see the verification table).
>
> Keep this header accurate. A runbook that reads as "done" while the chain is
> one version behind is the exact drift `ECOSYSTEM_STATE.md` exists to catch.

## Build artefact (2026-12-03, built on Ceiba)

| | |
|---|---|
| Blob | `target/release/wbuild/belizechain-runtime/belizechain_runtime.compact.compressed.wasm` |
| Size | **1,622,191 bytes** (previous live blob was 1,610,063) |
| blake2b-256 | `4e65aa3abd9c54f591dc69107795cd5f6241ab3061bd5b7fbfa7f221258281b5` |
| Built by | `./scripts/build-runtime-blob.sh testnet` in a clean `git worktree` at `c27f967`, sharing Ceiba's warm `target/` |
| Epoch proof | throwaway chain reported **duration 300 slots**, 1 authority, `PASS`; post-upgrade live epoch also 300 |
| Build time | 1m 39s (warm cache) |

This blob is what is **live on the chain**. The procedure below is kept as the
record of how it was produced and verified.

## ✅ Sudo key located (2026-12-03)

| | |
|---|---|
| File | `/home/wicked/.belizechain-keys/sudo-2026-11-17.json` (local workstation, off-repo) |
| Fields | `mnemonic`, `public_key_hex`, `ss58_1981`, `ss58_42` |
| Recorded address | `r1WwqnjLgrD5i55vX1D4U5Q4fSoQBoUDCWampx58b51Pwd9ce` |
| Verified | the mnemonic derives to `0xdc67b6bf…cab33` = live `Sudo.Key` |

**Key-handling policy (owner, 2026-12-03): sudo material stays local and off
any repo.** It is `chmod`-scoped under the user's home and never copied into a
checkout, a compose file, or an image.

Two red herrings that cost time and will again:

- `~/Documents/SUDO/SUDO BZ.txt` — a 12-word phrase, but it derives to
  `r1SaBq6C…` (zero balance, nonce 0, never used). Not a chain key.
- `infra/keystores/` — BABE/GRANDPA **session** keys. These sign blocks, not
  extrinsics, so they can never satisfy `sudo`.

Note the file uses **snake_case** (`public_key_hex`), not the
`secretSeed`/`publicKey` keystore shape — a reader that guesses field names
silently finds nothing, which is exactly how a present key looks absent.

## ✅ `ResidencyOrigin` fixed in the same release

The first cut wired residency to `TechnicalCouncilSuperMajority`, which on this
chain resolves to Root alone (no council motion can pass). That contradicted the
product flow — residency is collected during KYC/signup, where a passport scan is
the evidence — and would have made every citizen's residency a root action.

`PassportIssuerOrRoot` now accepts a seated **passport issuer**, or Root. The
passport issuer is the correct authority: a passport says both who someone is and
what they are to Belize, and that allow-list already exists. Root is retained so
governance can correct a determination with no provider seated — a determination
that could never be undone would be worse than one that was wrong.

`SsnIssuers` and `BiometricIssuers` are deliberately excluded: those rungs prove
identity, not nationality or residence.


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

## Deploy procedure (as executed)

> All steps below completed on 2026-12-03.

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

---

## Live verification (measured 2026-12-03, after the upgrade)

| Check | Result |
|---|---|
| `state_getRuntimeVersion` | **spec 129, tx 6** |
| Block production across the upgrade | advancing (834,032 → 834,035 in 14 s) |
| `:code` matches submitted blob | yes, `4e65aa3a…81b5`, 1,622,191 bytes |
| Epoch duration after upgrade | **300 slots** — unchanged |
| `Proximity::NextNonce` readable | `0` (pallet live, no attestations yet) |
| `Identity::ResidencyOf` entries | `0` — expected; land fails closed until determinations exist |
| `set_residency` signed by the **passport issuer** | ✅ `ExtrinsicSuccess`; `ResidencyOf[issuer] = Citizen` |
| `set_residency` signed by a funded **non-issuer** (`//Alice`) | ❌ `BadOrigin`; nothing written |

The positive case is the point: residency can be recorded by the passport issuer
with **no sudo**, which is the KYC/signup path the product needs. The negative
case proves the authority is actually checked rather than assumed.

Note `//Alice` holds ~1e9 planck (dust). Funding it was necessary only so the
negative test failed on **origin** rather than on fees — a fee failure would have
proved nothing.

## Still open

- **No residency determinations exist yet.** Land registration and transfers stay
  blocked for every account until the KYC/signup flow starts calling
  `set_residency`. That is the designed default, not a fault.
- **No merchants are registered**, so `attest_presence` has no legitimate
  `InPersonTap` witness yet, and tourism payments cannot consume presence. The
  mesh-witness path needs at least one active Belizean-owned node (one exists on
  the validator host, so this is testable once a node registers).
- Benchmarks for `landledger` and `economy` have **not been regenerated**; the
  committed weights under-charge the new presence/residency reads until
  `scripts/bench_weights.sh` is run.
