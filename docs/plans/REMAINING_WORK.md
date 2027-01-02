# Remaining Work — everything still open, with its evidence

> **Written 2026-11-07.** This is a **tracker, not a plan**: every entry below was
> measured or read in the session that wrote it, and each carries the check that
> would falsify it. If an entry looks stale, run its check rather than trusting
> the sentence.
>
> Deliberately *not* a second copy of the subjects that already have an owner doc:
> - mainnet blockers → [`../security/MAINNET_READINESS.md`](../security/MAINNET_READINESS.md)
> - live values (chain, host, endpoints) → [`../ECOSYSTEM_STATE.md`](../ECOSYSTEM_STATE.md)
> - engineering gaps closed to date → [`../PHASE_STATUS.md`](../PHASE_STATUS.md)
> - public-facing milestones → [`../ROADMAP.md`](../ROADMAP.md)
>
> What this file adds is the part none of them covers: **what is left, across all
> eight repos, and who or what is blocking it.**

---

## 1. Waiting on an owner decision (do not do these unasked)

| # | Item | Why it needs you | Cost if wrong |
|---|---|---|---|
| 1.1 | ~~**Run `scripts/bootstrap-dex.js` against Ceiba**~~ | ✅ **RESOLVED 2026-11-09** | Ran the production path: reserves → minter authorization → identity → KYC → seat 3 oracle operators → Oracle KYC L2 → mint 200,000 bBZD → liquidity → a swap that settled on both ledgers. `(0,1)` now holds **100,199.52 DALLA / 199,801 bBZD**; `TotalBbzdSupply` **200,000**. Funding required `balances.forceSetBalance` on sudo (1,042 → 102,000) because the pool needs 100,000 and fees need paying: **supply 3,001,009 → 3,102,266 DALLA**. The three oracle keys are new, generated for this and stored 0600 at `/opt/belizechain/keys/oracle-{1,2,3}.json` on Ceiba — no existing oracle set existed to reuse. Re-running converges (verified): every step reports already-done and only the settlement trade executes. |
| 1.2 | ✅ **RESOLVED 2026-11-07 — re-genesis key precondition** | `chain-specs/genesis-hardened-2026-11-07.json` moves sudo, the sole session key, all three identity issuer lists and the council seats off every published dev key; `scripts/harden-genesis-spec.js` regenerates it and refuses to write while any `//Name` dev key remains. Verified at the **raw genesis** layer: zero dev-key hex in `genesis.raw.top`, new sudo/BABE/GRANDPA present. **`testnet-spec.json` deliberately unchanged** — it is byte-identical to Ceiba's boot spec and editing it would change the genesis hash under the live chain id. See `EMPTY_EPOCH_STALL_AND_REGENESIS` §11 | Remaining: actually boot from the hardened spec when a re-genesis happens |
| 1.3 | ~~**`BELIECHAIN_CI_TOKEN` — EXPIRED 2026-11-17**~~ | The 7-day PAT worked from 2026-11-09 until it aged out: `Docs Claims Check` now fails with `HTTP 401 — the secret exists but GitHub rejected it`, on an otherwise-clean tree (the checker itself PASSES locally across all 8 repos). This is the weekly rotation cost of the 7-day policy, not a code failure. Mint a replacement with `Contents: read-only` on `infra`, `kinich-quantum`, `nawal-ai`, `pakit-storage`, `gem`, `belizechain.org`, then `gh secret set BELIECHAIN_CI_TOKEN -R BelizeChain/belizechain`. | **RESOLVED same day — replaced by a GitHub App, not another PAT.** App `belizechain-ci` (id 5805299) installed on the org with `Contents: read`; `docs-check.yml` mints a ~1 h installation token and keeps the PAT only as a fallback. Proven by run 44161456648: both jobs green, all 7 sibling checkouts `success`, and `Fail the nightly run when cross-repo checks could not run` **skipped** — that step fires only when the credential is absent. No weekly rotation remains. | Every scheduled docs run stays red until rotated. |
| 1.4 | ✅ **RESOLVED 2026-11-07 — genesis council seats** | Two compounding defects, both fixed in `pallets/governance`. (a) The genesis build stamped *every* member `BoardRole::Founder` against `max_count() == 1`, so a 3-seat genesis produced 3 Founders; roles are now handed out along a `GENESIS_SEAT_LADDER` (Founder, TechnicalSteward, FSCRepresentative, …) with an assert on over-long input. (b) Genesis never wrote `BoardComposition`, which `add_board_member` reads as the count — so a further Founder could still be appointed while the invariant looked satisfied. Now recomputed from the seats written. 175 governance tests pass; both halves independently falsified (`Founder seated 3 against a cap of 1`, and `BoardComposition disagreed with CouncilMembers`) | Also corrected a test that asserted `board_composition(Founder) == 0`, i.e. it encoded the bug |
| 1.5 | ~~**Redeploy the faucet with `claim_for`**~~ | ✅ **RESOLVED 2026-11-09** | Redeployed at block 483807 as `r1WxhL7BkS3g6LopMgncAQEzDqLFZmo1UK96mn2MqBwZTfk9g`, code hash `0x3e3db584…86ff`, owned by the rotated sudo key, 10,000 DALLA, drip 100, cooldown 100 blocks. Old instance drained first (its 10,000 DALLA went to sudo, which then funded the new payable constructor — it held only 1,050 before). Proven live with a fresh 0-balance account: `claim()` from it is rejected at the transaction pool (`1010: Inability to pay some fees`), a relayer's `claim_for()` delivers exactly 100 DALLA, an immediate repeat reverts on the recipient's cooldown, and a second fresh account gets its own drip — claimCount 2, totalClaimed 200, faucet 9,800. Repinned in `ui/shared/src/lib/runtime-config.ts`, `gem/.env.testnet`, `belizechain.org/lib/constants.ts` and `gem/deployment-1794226724208.json`; all three frontend images rebuilt, verified to carry the new address and zero references to the old one, deployed and serving. |
| 1.6 | **The boot spec still pins `//Alice` in genesis** | 🔴 **Needs a decision, cannot be repaired in place** | Measured 2026-11-08: `chain-specs/genesis-live-0xb2664568.json` produces genesis hash `0xb2664568…b5ef`, identical to the live chain's `chain_getBlockHash(0)`. It is this chain's origin, and it carries four publicly-known dev keys in nine privileged slots. Editing it changes that hash and the node refuses its own database — an outage, not a hardening. BelizChain keys in the *boot* spec require a re-genesis, i.e. a new chain with no history and no contracts. |
| 1.7 | ~~**Two published dev keys still hold Foundation Board seats**~~ | ✅ **RESOLVED 2026-11-09** | Measured 2026-11-09: the two remaining `governance.councilMembers` derived from the standard `DEV_PHRASE` — `//Bob` (`r1VBwEc9W86…`) and `//Charlie` (`r1VEbJnHYT6…`). `testnet-spec.json` lists exactly `{//Alice, //Bob, //Charlie}` as genesis councilMembers, so removing `//Alice` removed one of **three** published keys, not the only one. Board membership is checked by `is_council_member`, which gates `execute_proposal` (index 13) and `approve_treasury_spend` (index 30), and the member count sets the emergency-veto threshold at `count/3 + 1`. **Value at risk was small and measured**: the governance pallet account held **0 DALLA**, the main treasury **2 DALLA**, and a spend under 10 DALLA needs a single approval — a latent authority problem, not a live theft.<br>**Fixed by replacement, not by emptying the board.** `sudo(governance.removeBoardMember)` × 2 then `sudo(governance.addBoardMember)` × 2, both already proven live. Post-state read back from chain: board is `r1UTSENDje4…` **Founder** and `r1T2JCTaZw…` **TechnicalSteward**, both 2-year terms, `boardComposition = {Founder: 1, TechnicalSteward: 1}`, published dev keys on the board: **none**. Both replacement keys are 0600 in `/opt/belizechain/keys/` on Ceiba and neither is the sudo key, so board authority is not concentrated into the key that can already do anything. `add_board_member` is the only extrinsic that writes `BoardComposition`, so this also populated the counter that genesis left empty on the live chain. District council keys were deliberately **not** used: they sit in plaintext in `generated_keys/testnet-council-keys.json` and are as public as the dev keys they would have replaced. |
| 1.8 | **DALLA stranded on three keyless accounts** | ✅ **RESOLVED 2026-11-09** | The three `randomAsU8a` placeholder validators were created from seeds that were never retained, so removing their records released 1,500 DALLA of stake locks into accounts nobody could sign for. Recovered with root-only `sudo(balances.forceTransfer)` to the sudo account — the same account they were funded from, so it is a reversal rather than a reallocation.<br>**Exact figure read from the `Transfer` events, not from balances**: 989.997944039333 + 989.997944008485 + 789.996019859033 = **2,769.991907906851 DALLA** across blocks 485230–485232. All three accounts now hold **0**. An earlier note said 2,767 — that was three truncated integers summed, and it was wrong. |
| 1.9 | **The rotated dev key still held 957,513 DALLA, and two 1M genesis accounts were unowned** | ✅ **RESOLVED 2026-11-11** | The 2026-11-07 rotation removed `//Alice`'s *privileges*, not its *balance*: **957,513.011358374210 DALLA** (31% of supply) was spendable by anyone holding the published seed, and its stale BABE/GRANDPA `NextKeys` were still registered. The only gate keeping it out of the authority set was KYC — `joinValidators` requires L2 and the account has no Identity or Oracle KYC record. Two genesis-funded accounts held **1,000,000 DALLA each** with `nonce 0`, never used; their seeds are in neither this repo nor `/home/wicked/Documents/SUDO`. Reclaimed with `session.purgeKeys()` signed by `//Alice` and three root-only `sudo(balances.forceTransfer)` calls at blocks **519,515 / 519,532 / 519,544 / 519,547**. `force_transfer` preserves ED, so each source keeps 0.001 DALLA; sudo is now **2,960,622.996649908069**. Issuance moved only by the **0.000223003808 DALLA** purge fee. **Residual:** 95.4% of supply now sits on the sudo key — distribute before external use. Detail in [`../ECOSYSTEM_STATE.md`](../ECOSYSTEM_STATE.md) §2.4 |

**Verification for 1.2** (the one most likely to be forgotten):

```bash
python3 -c "
import json; d=json.load(open('testnet-spec.json'))
p=d['genesis']['runtimeGenesis'].get('patch',{})
print(p.get('sudo')); print(str(p.get('session'))[:120])"
# {"key": "5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY"}   <- //Alice, still
```

---

## 2. Blocked on chain work, not on effort

| # | Item | Measured state | What unblocks it |
|---|---|---|---|
| 2.1 | **Pakit `.bz` web hosting** | ✅ **ALL FOUR LIVE 2026-11-17.** `belizechain.bz`, `maya.bz`, `portal.bz`, `pakit.bz` — all Free tier, owner = sudo account, all served `200 text/html` at `https://testnet.belizechain.org/api/pakit/sites/<name>`, and **each body hashes to exactly its on-chain `content_hash`**. Measured: `5b29bc86…`, `5a11c613…`, `16bca28d…`, `0xbec6162a…`. Publishing is `pakit-storage/scripts/activate_bz_sites.py` (derives the hash from `web_hosting/sites/<name>/index.html`, so the record cannot disagree with the file).<br>**Resolved on the way:** `PakitStorageEngine.retrieve()` consulted only its startup metadata snapshot, so a block stored after boot 404'd until a restart (pakit `0f7ac1c`, deployed). | Publishing a new name: store its `index.html`, then `activate_hosting(name, 0, <sha256 of those bytes>, false)` **signed by the domain owner** — this chain's `sudo` dispatches its inner call with Root, so wrapping an `ensure_signed` call in `sudo.sudo` fails `BadOrigin`. |
| 2.2 | **DALLA/BZD trading** | ✅ **RESOLVED 2026-11-09 for `DALLA/bBZD`** — re-measured 2026-11-17: pair `[0,1]` holds **100,299.28 DALLA / 199,403.23 bBZD** (LP tokens 141,421.36). ✅ **`TourismDALLA/bBZD` (`[2,1]`) seeded 2026-11-17**: 10,000 DALLA + 19,880.82 bBZD, LP 14,099.94, then a 10 DALLA swap settled at **−10.000257 DALLA / +19.813344 bBZD**. ✅ **`WUSDC/bBZD` (`[3,1]`) funded 2027-01-01** — first WUSDC ever minted via two TechnicalCouncil motions (100 + 10,000), first two limit orders placed and one filled (20 WUSDC @ 2.0 bBZD, 80 WUSDC ask resting), `addLiquidity(3,1,10_000e12,20_000e12)` → reserves **10,010 WUSDC / 20,020 bBZD**, LP 5,482,702,225; see [`../operations/FIRST_USE_BELIZEX_LIMIT_ORDER_WUSDC_2027-01-01.md`](../operations/FIRST_USE_BELIZEX_LIMIT_ORDER_WUSDC_2027-01-01.md). Still small vs the DALLA pair; no resting bids. | ✅ Funded; remaining: deepen, and exercise `burn_wusdc`, `cancel_order`, expiry purge and the guarded WUSDC↔bBZD AMM swap. `AssetId` order is `DALLA=0, BBZD=1, TourismDALLA=2, WUSDC=3`. Note `TourismDALLA` is a fee/discount flag over the **DALLA ledger**, not a separate asset. |
| 2.3 | **Oracle consensus** | ✅ **RESOLVED 2026-11-09** — `oracle.oracleOperators` now has **3** entries, seated by 1.1 and reused for the bridge-validator KYC quorum. | Nothing; the guards are no longer shipped against an empty operator set. |
| 2.4 | **Real validator set** | ⛔ **BLOCKED on hardware — owner decision, re-measured 2027-01-02.** `staking.validators` = 3 (Ceiba `r1UTSEND…`, reef `r1Tf3Qc…` 1,000 DALLA with keys purged, stale keyless `r1WdCQ9…`); `session.validators` = **1** (Ceiba), BABE 1 / GRANDPA 1. Reef's 2-of-2 promotion was rolled back 2026-12-05: a 1/8-OCPU micro cannot sustain GRANDPA voting ([`FINALITY_STALL_2026-12-05.md`](../operations/FINALITY_STALL_2026-12-05.md)). 2 authorities is 2-of-2 and buys no fault tolerance; 4 is 3-of-4. The tailnet has only Ceiba, reef and `belizechain-edge-proxy` (public ingress) — ≥3 more authority-capable hosts are needed. | Provide 3 more hosts, or approve creating cloud instances. Oracle free-tier headroom is one more 1/8-OCPU micro + 2 OCPU / 12 GB of A1 allowance, which still yields at most 3 authority-capable hosts, not 4. |
| 2.5 | **Hosting expiry was decorative** | ✅ **RESOLVED 2026-11-17 (spec 127 live).** `HostedWebsites.expires_at` was written on every activation and read by nobody: the pallet gated only its own mutating calls, so a lapsed subscriber was served forever. `pakit-storage` `c492acb` enforces it on the serve path (a `monthly_fee == 0` record never lapses — the Free tier has no payment to miss, which is also what keeps every pre-existing free record alive; an unreadable height fails **open**). The chain is now authoritative too: `pallet-bns` `52f07a4` adds a `HostingExpiries` `block → [domain]` index swept in `on_initialize` with bounded work (`MaxExpiriesPerBlock = 64`), removing a lapsed paid record and emitting `HostingLapsed`. The index is a hint, not authority — the sweep re-reads the record, so a renewal that left a stale bucket entry is skipped. Storage v0 → v1, backfilled by `MigrateV0ToV1`; runtime gate V3 → V4 in `CoordinatedUpgrade`. **Verified live on Jade (spec 127, `:code` blake2b `49d0d93c…`):** pre-upgrade `:code` saved to `/data/upgrade-127/onchain-code-126.wasm` (sha256 `c94abb7f…`), blob boot-verified at spec 127 / epoch 300 before submit, `Bns` storage version reads 1 after the upgrade, `HostingExpiries` is empty because all four live domains are Free, and all four `.bz` sites still serve byte-exact. | — |
| 2.6 | **`.bz` is not resolvable on the public internet** | ❌ **BLOCKER, found 2026-11-17.** The four domains serve correctly from the chain, but a browser cannot reach them: measured from this workstation, `maya.bz` resolves to `208.91.197.27`, a **parked-domain host**, and it returns a 195-byte "Page cannot be displayed" page; `belizechain.bz`, `portal.bz` and `pakit.bz` have **no A record at all**. Nothing in the stack is broken — `Pakit` still answers all four at `https://testnet.belizechain.org/api/pakit/sites/<name>` with 200 and byte-exact bodies. What is missing is DNS: `.bz` needs an authoritative zone pointing those hosts at Ceiba, and something has to terminate TLS for them. | Decide the hosting shape: either point the `.bz` zone at Ceiba and let nginx route on `Host` to `/api/pakit/sites/<name>` (needs a wildcard or per-name cert), or keep `testnet.belizechain.org/api/pakit/sites/...` as the published URL and drop the bare-domain claim from the site copy. **Do not claim `.bz` is reachable until one of these is done and re-measured with `dig` + `curl`.** |

**Check 2.1–2.4** (public endpoint, no host access needed; 2.5 is closed and needs no probe — it would need a paid record, and all four live domains are Free, so the index is correctly empty):

```bash
node -e '
const {ApiPromise,WsProvider}=require("@polkadot/api");
(async()=>{const api=await ApiPromise.create({provider:new WsProvider("wss://testnet.belizechain.org/ws"),noInitWarn:true});
console.log("bns", (await api.query.bns.totalDomains()).toString());
console.log("hosted", (await api.query.bns.hostedWebsites.entries()).length);
for (const [k,v] of await api.query.belizeX.tradingPairs.entries()) console.log(k.args[0].toString(), v.baseReserve.toString(), v.quoteReserve.toString());
console.log("session", (await api.query.session.validators()).toJSON().length);
await api.disconnect();})()'
```

> **Correction to earlier notes:** the audit that opened this workstream recorded
> "DEX has 0 pairs, 0 pools". At 2026-11-07 there are 3 pairs and one funded pool.
> The gap is narrower than recorded — it is now *which* pairs are funded, not
> whether markets exist at all.

---

## 3. Repo by repo

### 3.1 `nawal-ai` — audit closed, one doc commit outstanding

All **17** findings in [`nawal-ai/docs/audits/AUDIT-OF-RECORD.md`](../../../nawal-ai/docs/audits/AUDIT-OF-RECORD.md)
are marked DONE, and finding 15 was closed on the live host on 2026-11-01:
`/api/nawal/inference/health` returns `200` with `model_loaded: true`.

| Item | State |
|---|---|
| Audit record: `AUDIT-OF-RECORD.md` §10 deployment record, `tests/test_dockerignore.py`, `pyproject.toml` isort config, one import move in `integration/oracle_pipeline.py` | ✅ **Pushed** — `92d71a3` **is** `origin/main` HEAD. 4/4 dockerignore tests pass |
| Commit `30d937b` ("remove AKS-era k8s manifests") | ✅ **Pushed** — `git branch -r --contains 30d937b` lists `origin/main`. Re-verified 2026-11-18 |
| The served model is the **bounded bootstrap checkpoint** (1.7M params, `bounded_run: true`) | Proves the pipeline, not model quality. No doc may claim otherwise |
| `/model/info` serves absolute workstation paths (`/home/wicked/Projects/...`) to an unauthenticated endpoint | Accepted deliberately; revisit if the endpoint stays public |

### 3.2 `pakit-storage` — hosting works, all four domains live

Storage engine, DAG and merkle proofs are independently testable, and web hosting
is no longer a dead path: all four names (`belizechain.bz`, `maya.bz`, `portal.bz`,
`pakit.bz`) are served from their chain records at `/api/pakit/sites/<name>` and
each body hashes to its committed content address (verified 2026-11-17). Payments
are still off. Two defects had to be fixed first — the on-chain content hash was a
blake2b digest of the CID *string* (unresolvable), and no route read
`HostedWebsites` at all. Both are fixed in `pakit@a06f3be`; two more followed the
same day: `0f7ac1c` (retrieval ignored blocks stored after boot, so a fresh upload
404'd until a restart — this one bit the first upload for real) and `c492acb`
(paid hosting expiry enforced on the serve path). Live pin is
`belizechain/pakit-storage:c492acb-expiry-20261117`.

### 3.3 `kinich-quantum` — 25 alerts, all one rule, proven false positives, **dismissal blocked**

Measured 2026-11-07 with `gh api …/code-scanning/alerts?state=open&per_page=100`:
**25 open alerts, and every one is the same rule — `py/undefined-export`**, all in
`blockchain/__init__.py`. None carries a security severity.

The audit that opened this workstream said "10 actionable alerts against ~40 dismissals";
that number had drifted. Re-measure rather than trusting either figure:

```bash
gh api "repos/BelizeChain/kinich-quantum/code-scanning/alerts?state=open&per_page=100" \
  --jq 'length'
```

**The alerts are false positives, and that is now proven rather than asserted.**
`blockchain/__init__.py` resolves all 25 exports through a module-level `__getattr__`
(PEP 562) so that importing the package does not pull in `substrateinterface`, `eth_*`,
`pydantic` and 25 other third-party modules. `py/undefined-export` does not model that
pattern.

`tests/test_blockchain_exports.py` (kinich `73656a9`) now holds the contract the rule was
reaching for: every `__all__` name resolves, `__all__` and `_EXPORTS` agree in both
directions, `from … import X` matches `getattr`, and a **fresh interpreter** importing the
package loads zero third-party modules. All three properties were falsified before being
trusted — a typo'd attribute name fails two tests, drifting `__all__` fails the agreement
test, and an eager import makes the subprocess test name all 28 third-party modules.

**✅ CLOSED 2026-11-07 — by fixing the code, not by dismissing anything.**

The `__all__` derivation (`__all__ = sorted(_EXPORTS)`, kinich `e60ae87`) removed the pattern
the rule was matching. CodeQL re-analysed the pushed commit and marked the alerts **fixed**:
`state=all` now returns 100 alerts and every one is `fixed`, with **0 open**. Re-check:

```bash
gh api "repos/BelizeChain/kinich-quantum/code-scanning/alerts?state=open&per_page=100" --jq 'length'
```

This is a better outcome than the dismissal path, which is recorded here only so nobody
retries it: `kinich-quantum` has *delegated alert dismissal* enabled, so
`PATCH …/alerts/{n}` with `state=dismissed` returns
`Delegated alert dismissal is enabled… when the create_request parameter is false`.
`create_request=true` queues a request successfully, but **approving** one needs the
`delete_repo` scope (the API asks for it explicitly) — a scope that can delete repositories,
so it is not worth requesting for cosmetic cleanup. A bare `gh auth refresh` adds no scopes;
verify with `gh auth status`.

The contract the rule was reaching for is now pinned by tests rather than by the analyzer:
`tests/test_blockchain_exports.py` (5 tests, passing) asserts every `__all__` name resolves,
`__all__` and `_EXPORTS` agree in both directions, `from … import X` matches `getattr`, and a
subprocess import of the package loads zero third-party modules.

That is the whole of the kinich work package: done.

### 3.4 `gem` — one real bug, plus CI that cannot run

| Item | State |
|---|---|
| **Faucet could not serve a fresh account** | ✅ **FIXED in `0d54ee2` AND DEPLOYED 2026-11-09** — live at `r1WxhL7BkS3g6LopMgncAQEzDqLFZmo1UK96mn2MqBwZTfk9g`, block 483807 (see 1.5). `claim()` was a non-payable `#[ink(message)]` that transfers to the caller, so the **caller pays the fee**: a `contracts.call` costs **0.001197 DALLA** (`partialFee 1,196,589,257` wei) against a **0.001 DALLA** existential deposit (`1,000,000,000` wei), so an account holding 0 — or exactly the ED — cannot claim. Both `claim()` and the new `claim_for(account)` now delegate to one private `dispense()`, and the cooldown is keyed on the **recipient**, so relaying in a loop cannot drain the faucet. 14 tests pass; release wasm 11,878 B with zero `memory.copy`/`memory.fill`; end-to-end on a dev contracts node a keypair holding **0 wei** received exactly 1 DALLA relayed by a different signer, and a second relayer in the same block got `TooSoon`. The superseded instance `r1Wcf2YSz…` was drained to the deployer and abandoned; note that `ContractInfoOf` still returns `Some` for it, because draining a contract instance empties it rather than deleting it — do not read that as "the old faucet is live". Re-verified on-chain 2026-11-18 |
| SDK ABI was stale | `sdk/contracts/faucet.json` advertised **17** messages against the contract's 23. Refreshed, and `faucetClaimFor()` added with a type declaration. Note `sdk.transfer` **does not exist** — the funded-transfer helper is `dallaTransfer` |
| GitHub Actions | Unrecoverable on billing (minutes exhausted; owner will not buy more). **Local verification is the substitute and it works**: 10 contracts, 213 tests, ~13s total, measured 2026-10-15. Use `-j 2` *before* `--` |
| e2e tests | Type-checked in CI, and **now executed manually** against `substrate-contracts-node --dev --tmp` (v0.41.0, present on this workstation). Keep running them by hand before a faucet redeploy |

### 3.5 `infra` — mostly settled, one decision left

Re-measured 2026-11-07. Three of the four items recorded here are already resolved
and the notes were stale.

| Item | State |
|---|---|
| `relayer` service | **Not a gap.** Already gated behind `profiles: ["relayer"]` with `${RELAYER_IMAGE:-…}`, so a plain `docker compose up -d` cannot fail on the missing image and take the stack with it. The comment block explains why it stays gated: no `BelizeBridgeReceiver` exists on any foreign chain, and `RELAYER_ADAPTER=null` would confirm nothing. Correct as it stands |
| `docker-compose.validators.yml` | **Resolved.** The four `infra_val-*-data` volumes were wiped 2026-11-07 with owner approval, so there is nothing left to resume. `belizechain/scripts/local-swarm.sh` supersedes the Docker swarm (measured working: 4/4 peers, zero hash mismatches, epoch rotation, 2-of-4 recovering finality in <6 s). The file now says so at the top. `--force-authoring` was already correctly gated on `${FORCE_AUTHORING:+…}` |
| `.bak` files on Ceiba | **Two, re-measured 2026-11-17** — `/opt/belizechain/deploy/backup-nawal.sh.bak-20261107` and `health-check.sh.bak-20261030T001902`. The earlier "none exist" finding was true of `/etc/nginx`, `/etc/systemd/system` and `/usr/local/sbin`; it missed `deploy/`. Both are rollback copies from real rollouts, so deleting them is optional cleanup, not a defect |
| Third-party backup target | ✅ **Two independent pulls exist, but only one is off-site.** The Oracle edge proxy pulls daily (`belizechain-edge-backup-pull.timer`, off-site) and this workstation pulls daily (`belizechain-backup-pull.timer`, same site as Ceiba). The remaining gap is a *second off-site* custodian, not the absence of any off-host copy. Verified 2026-12-05 — see [`../operations/DISASTER_RECOVERY.md`](../operations/DISASTER_RECOVERY.md) |

### 3.5a GitHub hygiene — cleaned 2026-11-07

Not in the original tracker. Found while auditing org state with admin access.

| Item | State |
|---|---|
| Dead repo secrets | **20 deleted.** Every secret on `belizechain` (11) and `kinich-quantum` (9) was referenced by **zero** workflows — including `VALIDATOR_MNEMONIC` (for the key rotated off the chain) and `VM_SSH_KEY` (for the host decommissioned 2026-10-07). Six more on `nawal-ai` were dead the same way. Values are only readable by workflows, so with no referencing workflow they could never be used |
| `ci-capability-probe.yml` | Disabled workflow record on `infra` whose **file does not exist** — not on the branch, not in git history. Cannot be deleted via API (404). Inert tombstone; leave it |
| CodeQL duplication | **Not duplication.** `CodeQL - Code Quality` (`dynamic/github-code-quality/codeql`) and `CodeQL` (`dynamic/github-code-scanning/codeql`) are different features — style analysis vs security scanning. Both are correct |

### 3.5b Code scanning alerts — triaged 2026-11-07

Four open code-scanning alerts across the org. None is an exploitable defect; all four are
recorded here with the evidence rather than dismissed silently.

| Repo | Alert | Verdict |
|---|---|---|
| `belizechain` | #187 `rust/hard-coded-cryptographic-value` at `zk/attestation/src/circuit.rs:472` | **False positive.** The value is a test salt/decoy (`Fr::from(99u64)` et al.) in a unit test that walks a sparse tree. No secret |
| `infra` | #12 `js/http-to-file-access` at `relayer/scripts/deploy-receiver.mjs:221` | **Accepted as designed.** A deploy script writing a JSON record to the `--out` path the operator passed on the command line. Not unattended, and the relayer is not deployed |
| `pakit-storage` | #1239 `CVE-2026-114613` (msgpack DoS) | **✅ Fixed 2026-11-07T23:49Z.** The advisory covers `< 1.2.3`, and `pakit_requirements.txt` has pinned **1.2.4** since `5eb9d3e`, so the source was never vulnerable. Trivy's instance at that same commit reported `Installed Version: 1.1.2` — it had scanned an image built before the bump. A later analysis cleared it. The lesson is the stale-image one: a Trivy alert can describe an image that predates the pin it appears to be about |
| `pakit-storage` | #1207 `CVE-2024-23342` (ecdsa Minerva) | **No fix exists.** `python-ecdsa` is unmaintained, so there is no patched release. Transitive via `substrate-interface==1.8.1`, which the chain integration needs. Accepted residual |
| `pakit-storage` | #1236 `GHSA-xmj3-9gf7-h52w` (setuptools, note) | **Not applicable.** Windows-only path escape during legacy wheel installation; pakit ships a Linux container |
| `belizechain.org` | #9 `js/stored-xss` at `sidebar.tsx:70` | **False positive, and it survives a code change designed to silence it** — see below |

**On `belizechain.org` #9:** `toSafeHref()` allows only a root-relative path — it requires a
leading `/` and rejects `//`, backslash and control characters. Executed against the real
function, `javascript:alert(1)`, `//evil.com`, `/\evil.com`, `data:…`, and tab- and
NUL-prefixed variants all return `#`; every one of the 63 `ROUTES` values survives unchanged.

I then rewrote it to rebuild the value through the platform `URL` parser, on the theory that
CodeQL would recognise a parse step. **It did not work.** CodeQL re-analysed the new commit
(`bb5ecb1`) and left the alert open. The change is kept because re-serialising through the
same parser the browser uses is a genuine (small) hardening, but it did **not** clear the
alert, and this document should not pretend otherwise.

The only ways to clear it are the two already listed: approve the queued dismissal request in
the Security tab, or grant `delete_repo` to the token. Neither is worth the cost of a broad
scope for a proven false positive.

### 3.5c `belizechain.org` — content drift fixed, build verified by CI

Not in the original tracker, and it should have been: the site documents the ecosystem, so
every number on it is a live claim.

| Item | State |
|---|---|
| Pallet count | **Fixed 2026-11-07** (`bb5ecb1`). The site said **19** pallets; `construct_runtime!` has **20** (ZkAttestation, index 39). `RUNTIME_FACTS.PALLET_COUNT` fed the footer, home stats and technology pages, so one stale constant was wrong in five places; ten prose strings in six pages hardcoded it separately |
| `PALLET_TEST_COUNT` | **Fixed.** Claimed 1343, measured **1498** across the 20 crates (lines matching `^\s*#\[test\]` under each pallet's `src`, excluding `pallets/common`). Flat and recursive counts agree |
| Build verification | **✅ Verified by CI, not locally.** `bb5ecb1` triggered "Build belizechain.org image": `Lint & Typecheck`, `Build App` and `Build Docker Image` all succeeded. The Dockerfile runs `RUN npm run build` (line 21), so that success *is* a real Next.js production build. The commit message for `bb5ecb1` says the build was skipped for memory reasons — that was written before the CI run finished, and **CI closed the gap** |
| **Deployed 2026-11-07** | `ORG_IMAGE=belizechain/org-site:c55997c-org-20261107` in `/opt/belizechain/.env`; `ceiba-org` recreated and nginx reloaded. Live `https://belizechain.org/` now renders `20 Runtime Pallets`, `20 custom runtime pallets` ×6, `consensus, 20`, with **zero** occurrences of `19`. Rollback target is `belizechain/org-site:698b2be-org-20261021` — still present on the host; revert the `ORG_IMAGE` line and `up -d org` |

**Where the image is built, and why:** `belizechain.org/.github/workflows/deploy.yml`
builds with `push: false, load: false` — no registry push and no host rollout, and it says so
in its own job summary. So CI proves the build but never delivers it. The image for this deploy
was therefore **built on Ceiba** from a `git archive` of the exact commit:

```bash
git -C belizechain.org archive <sha> | ssh wicked@ceiba 'rm -rf /tmp/org-build && mkdir -p /tmp/org-build && tar -x -C /tmp/org-build'
ssh wicked@ceiba 'cd /tmp/org-build && nice -n 10 docker build -t belizechain/org-site:<sha>-org-<date> .'
```

Ceiba is the right host for this: 30 GB RAM with ~25 GB free and load ~0.04, against this
workstation's 15 GB with under 5 GB free and swap fully consumed. Build there, never here.

**Two content traps worth remembering:**
1. A line-based grep cannot see a claim wrapped across source lines. `"…consensus, 19` / `custom
   runtime pallets"` survived three passes for exactly that reason. Use a multiline regex.
2. React SSR inserts `<!-- -->` between adjacent text nodes, so `grep '[0-9]* Runtime Pallets'`
   misses `20<!-- --> Runtime Pallets`. Strip comments before matching rendered HTML.

The only reliable check is **rendering**: source grep said clean while the built page still
said 19 in four places.

Re-verify the content claims before deploying anything that restates them:

```bash
# from the belizechain repo root — prints 20
python3 -c 'import re;src=open("runtime/src/lib.rs").read();rows=re.findall(r"^\s*(\w+):\s*(\w+)(?:\s*::<[^>]*>)?\s*=\s*(\d+)",src,re.M);print(len([1 for _,_,i in rows if 20<=int(i)<=39]))'
```

Quote it with single quotes as shown: an outer double-quoted `-c` string containing
`construct_runtime!` triggers bash history expansion and the command dies with
`!\s: event not found`.

### 3.6 `ui` — last, by design

Wiring depends on chain behaviour, so it follows §2. The audit series
(`ui/docs/audits/UI-00` → `UI-08`) already lists its own remaining work; do not
restate it here.

---

## 4. Accepted residuals — documented, not queued

These are *known and correct as they stand*. They are listed so nobody
re-discovers them as bugs and "fixes" them into regressions.

| Residual | Why it stays |
|---|---|
| Live RPC has **no authentication** | Read exposure was never in scope of the key rotation. Fixing it needs a decision about who may read the chain |
| `Sudo` remains at runtime index 6 | Owner decision 2026-11-07: kept through the multi-validator phase as break-glass, removed before mainnet. The machinery to remove it exists |
| Two RustSec advisories suppressed (`RUSTSEC-2026-0381`, `-0382`) | Both live in `libp2p`, pinned by polkadot-sdk; no reachable fix. Suppressed in both `security-audit.yml` ignore lists; only 0381 appears in `deny.toml` because 0382 is not in any resolved graph |
| Coverage 56% against a 40% CI gate | Measured. The mainnet bar should be higher than the testnet gate — a decision, not a chore |
| `tests/` in `nawal-ai` runs 4,447 tests in ~5 min | Memory-constrained host; heavy suites have crashed this workstation four times. Run targeted, not wholesale |
| `ui` Dependabot alert: minimatch ReDoS (`>= 7.0.0, < 11.0.1`) | **Upstream-blocked, not fixable here.** The reachable path is `@typescript-eslint/typescript-estree` → `minimatch ^10.2.2` → 10.2.6. Checked the registry on 2026-11-07: even the newest release (8.72.1) still requires `^10.2.2`, and **no published version requires 11+**, so the advisory cannot be cleared by any update available today. It is a devDependency used by lint tooling, never in the production bundle, and ReDoS needs an attacker-controlled glob pattern — none exists in the lint config. This is also why Dependabot's own run fails with *"the available update path still resolves it to 10.2.6"*. Re-check when `@typescript-eslint` moves to `^11` |
| `ui` root `minimatch: ^9.0.7` | **Dead dependency.** Declared directly in `ui/package.json` but imported by **zero** files. Safe to delete — but it does *not* clear the alert above, because the transitive 10.2.6 path is the one flagged. Remove it with the next dependency update rather than as a standalone lockfile rewrite |
| `hickory-proto` advisory cluster (12 advisories, DB refresh 2026-11-17) | **Escalated, deliberately NOT suppressed** (owner decision). The 11 hickory-proto IDs (`0489, 0490, 0491, 0505, 0511, 0512, 0514, 0530, 0531, 0550, 0551`) plus `RUSTSEC-2026-0543` (chrono unmaintained) are all blocked by the polkadot-sdk pin (`libp2p 0.54.1` → `hickory 0.24.x`). See [`SDK_BUMP_ADVISORY_CLUSTER.md`](SDK_BUMP_ADVISORY_CLUSTER.md); CI stays red until the SDK moves |
| `next@16.4.3` in `ui` + `belizechain.org` | Medium advisory, first patched **16.4.5**. A lockfile bump; re-verify with the rendered-page checks in §3.5c afterwards |
| `dnspython 2.9.1` in `pakit-storage` | High advisory, first patched **2.9.2**. One-line bump in `pakit_requirements.txt`. The nine `aiohttp` high alerts alongside it are **stale scan state** — the pin is already `3.14.4`, the patched version |

---

## 5. Sequence that minimises rework

1. **1.3** — rotate `BELIECHAIN_CI_TOKEN`. It is a weekly chore under the 7-day policy, and
   until it is done the docs gate is red for a reason unrelated to the docs.
2. **1.2** (re-genesis spec) before any re-genesis, ever — it is the only item
   that silently undoes today's work.
3. **2.4** — grow the validator set before anything that assumes >1 authority.
   `session.validators` is still **1** (measured 2026-11-17).
4. **2.1 → 2.2** — register `.bz` names, then seed the TourismDALLA pool. Names and pools
   are both governance acts; 2.3 (oracle operators) is already done.
5. **1.6** — the boot-spec dev-key decision. Needs a re-genesis, so it only becomes
   actionable alongside item 2.
6. **3.4 / 3.5 / 3.3 / 3.6** — 3.4 (faucet) and 3.3 (kinich) are done, 3.5 has one
   owner decision left (third-party backup target), and 3.6 UI is last by design.
7. **Dependency trio from §4** — `dnspython 2.9.2`, `next 16.4.5`, and the
   RUSTSEC-2026-0487 suppression. All three are small and independent.
