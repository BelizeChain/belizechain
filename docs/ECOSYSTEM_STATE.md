# ECOSYSTEM_STATE — BelizeChain live state and open workstreams

**This file is the single source of truth for VOLATILE facts about the BelizeChain
ecosystem: what is live right now, and what work is in flight.**

Read it before making any claim about live state, before starting any workstream, and
before writing a status report. If a fact here contradicts another document, this file
wins for *state* — for *conventions*, the repo's
`.github/instructions/belizechain_instructions.instructions.md` wins.

> **Why this file exists.** The per-repo `.github/copilot-instructions.md` files used to
> restate live values (spec versions, host IPs). Those restatements rotted: on
> 2026-10-14 six of eight repos still told agents to use host `100.81.45.25`, retired on
> 2026-10-07, and two named runtime spec 110 when the chain was on 116. A file that
> restates a value is a second copy that drifts. Conventions live in the instruction
> files; volatile state lives **here, once**.

---

## 1. How to use this file

**Rule: volatile facts must not be copied into other documents.** Link to this file
instead. If you find a live value (spec version, container count, host address, epoch
length) written into a doc outside this file, that is drift — fix the doc to point here.

**Every block below carries the date it was verified.** A value without a date is a bug.
When you re-verify, update the date. When you cannot verify, say so — do not restate an
old value as current.

**Updating.** Append to §4 and update the dated blocks in §2. Keep entries newest-first.
Do not rewrite history in this file — if a value changes, change it and note the previous
value inline, so the next agent can see what moved.

---

## 2. Live state

### 2.1 Chain — verified 2027-01-01 20:33 UTC

| | |
|---|---|
| Chain name | **Jade** (Chain D) |
| Genesis | `0xb2664568b41503c0661d576c08198ef3152b04ea76fee2c8a59216e88830b5ef` |
| Runtime | **spec_version 131 live** · transaction 7. Deployed 2027-01-01; repo and chain agree |
| Repo vs chain | ✅ repo 131 = chain 131 (2027-01-01). `transaction_version` moved 6 → 7 with 131 (new `Governance::set_proposal_action` at call index 49). Blob `6cc6e887…7827`, 1,623,252 bytes. Record: [`SPEC131_GOVERNANCE_SET_PROPOSAL_ACTION.md`](operations/SPEC131_GOVERNANCE_SET_PROPOSAL_ACTION.md) |
| Head (2027-01-02 03:16 UTC) | **#1,252,503**, advancing — 4,995 blocks since the 131 deploy (1,247,508), i.e. >16 full 300-slot epochs with no stall |
| Epoch | **duration 300 slots** — unchanged across the 117 → 121 → 122 → 123 → 124 → 126 → 127 → 128 → 129 → 130 → 131 upgrades |
| Peers | 0 (`shouldHavePeers: false` — single node, expected) |
| Repo agreement | repo 131 = chain 131 since 2027-01-01. Spec 131 moved `transaction_version` 6 → 7, so clients must re-read metadata after that upgrade |

**✅ RESOLVED 2026-12-31 — the re-measured weights are live as spec 130.** Six pallets
carried re-measured weights committed in `96365c2` (economy, governance, identity,
landledger, mesh, oracle) that were **not on chain** under spec 129: the live spec 129 blob
enforced the 2026-11-07 numbers, which under-charged the presence and residency gates by up
to +55%. Spec 130 (deployed 2026-12-31, `94098bfd…58c0`) carries them, plus the
consensus/staking read-count corrections (`af02cd4`) and the 2026-12-27
governance/consensus/staking audit hardening. Do not cite the `DATE: 2026-12-05` numbers
as charged before 2026-12-31.

**LandLedger + Proximity first live use — 2027-01-01.** Both pallets — plus the mesh node
that Proximity's mesh-witness gate needs — executed for the first time on the live chain:
`mesh.registerNode` (block 1,248,399, oracle-1 → node `0xba110001`),
`proximity.attestPresence` (block 1,248,400, oracle-1 witnesses oracle-2 as `MeshNode`, nonce
0, expires block 1,248,500) and `landLedger.registerProperty` (block 1,248,456, `r1T7BYVAQ…`
→ property 0 with a `LandTitle` anchor). Consumption/revocation and the land transfer path
are still untested live. Record:
[`FIRST_USE_LANDLEDGER_PROXIMITY_2027-01-01.md`](operations/FIRST_USE_LANDLEDGER_PROXIMITY_2027-01-01.md)

**BelizeX limit orders + WUSDC first live use — 2027-01-01.** `BelizeX.NextOrderId` moved
0 → 2 and `OrderBook` / `WusdcBalances` went from empty to live: two `issue_wusdc` motions
through the real `PairListingOrigin` gate (TechnicalCouncil 4/7 ayes — 100 WUSDC to oracle-1
at blocks 1,248,542 / 1,248,549; 10,000 WUSDC to the market maker at 1,252,487 / 1,252,492),
the first two limit orders (`placeLimitOrder`, blocks 1,252,462 and 1,252,463: sell 100 WUSDC @
2.0 bBZD, buy 20 @ 2.1 → filled at the maker price 2.0 for 20 WUSDC / 40 bBZD, ask 0 resting
with 80 escrowed), and `addLiquidity(3, 1, 10_000e12, 20_000e12)` at block 1,252,500 which
took the `WUSDC/bBZD` pair `(3,1)` to reserves 10,010 WUSDC / 20,020 bBZD, total LP
5,482,702,225. The pre-existing `10 / 20` base reserve was never backed by a WUSDC balance
(none existed) — a 10 WUSDC reserve/balance gap remains in the pool. `burn_wusdc`,
`cancel_order`, expiry purge, the guarded AMM `execute_trade`/multihop on `(3,1)` and
`remove_liquidity` are still untested live. Record:
[`FIRST_USE_BELIZEX_LIMIT_ORDER_WUSDC_2027-01-01.md`](operations/FIRST_USE_BELIZEX_LIMIT_ORDER_WUSDC_2027-01-01.md)

**Host outage 2026-11-09 18:06 → 20:47 UTC — the chain was never down.** The Intel
I226-V NIC fell off the PCIe bus, isolating the host from the network for 2h 41m.
Block production continued throughout on the isolated host (#487,353 at 18:11 →
#488,895 at 20:46, 6.04 s/block, no gap); only *external reachability* was lost.
Recovery required a manual reboot. Full record:
[`operations/CEIBA_NIC_PCIE_DETACH_2026-11-09.md`](operations/CEIBA_NIC_PCIE_DETACH_2026-11-09.md).
This is why the figures above could not be read between those times — not because
the chain had stopped.

**A second, planned reboot at 21:26 UTC applied `pcie_aspm=off` and cost 51 s**
(4 blocks, `#489283` → `#489287`). All 21 containers and both host mitigations came
back unattended. The host now exposes `node-exporter` metrics to Prometheus, which it
did not before — see the incident record for why that mattered.

**124 is live (2026-10-27).** Applied hot from 123 via `sudo.sudo(System::set_code)`;
no node restart. Blob 1,609,157 bytes, blake2b-256
`7b263ea00a5f681f92e32f606289e9a1e85dc54f376820049cbefc523816855a`, built with
`--features testnet-fast-epoch`. Pre-upgrade `:code` (1,603,358 bytes, blake2b
`9a5cce64…`) is retained as `artifacts/runtime-spec123-live.wasm`.

Rehearsed first: spec 122 → 124, epoch 14400 → **300**, tx version → 3, and +4
blocks in 24 s with zero error lines. Then verified live by reading the chain:
`specVersion 124`, `implVersion 1`, `transactionVersion 3`, `epoch_length 300`
(unchanged), `:code` blake2b matching the submitted blob, and 10 blocks in 60 s
with `isSyncing: false`.

**`transaction_version` moved 2 → 3, and 124 is not the reason.** 123 appended
`BelizeX::issue_wusdc` (call index 11) and `BelizeX::burn_wusdc` (12) but shipped
with `transaction_version` still at 2, contrary to the convention documented on that
field. Verified against the live chain rather than assumed: at spec 123 the runtime
metadata listed 13 BelizeX calls including both, while `state_getRuntimeVersion`
reported 2. 124 adds no extrinsic of its own; the bump covers 123's omission. The
indices were appended, never reordered, so no existing call encoding changed.

No storage migration: `CURRENT_RUNTIME_VERSION` stays u3 and every change is
additive (no layout change, no new pallet, no reordered call index).

**123 was live (2026-10-25 → 2026-10-27).** Applied hot from 122 via `sudo.sudo(System::set_code)`;
no node restart. Blob 1,603,358 bytes, blake2b-256
`9a5cce640841f47585cb5df991b25338cc1b8091003c58824fcad3677138eb58`, built with
`--features testnet-fast-epoch`. Pre-upgrade `:code` was
`fc42727e2bbe280d5a2b4bbbd818d1cd3d9f1a08afcc0e4cac46c2fe59ab60c4` and is
retained as `artifacts/runtime-spec122-live.wasm` for rollback.

No storage migration and no coordinator entry: 123 changes no storage layout,
adds no pallet, and adds/reorders no extrinsic. `CURRENT_RUNTIME_VERSION` stays at
u3.

Rehearsed before submission with `scripts/rehearse-runtime-upgrade.py` against a
throwaway `--dev` chain: spec 122 → 123, epoch 14400 → **300**, blocks still
imported at 6 s afterwards. That rehearsal is what catches the failure mode that
killed Chain C; the target chain is never the first place a blob runs.

Verified live afterwards, reading the chain rather than the script's own report:
`specVersion 123`, `implVersion 1`, `transactionVersion 2`, `slot_duration 6000 ms`,
`epoch_length 300`, `:code` blake2b matches the submitted blob byte-for-byte, and
10 blocks landed in 60 s with `isSyncing: false`.

**The four JSON-RPC APIs are now served (2026-10-27).** The runtime APIs went live
with 123; the RPC *servers* live in the node binary, so exposing them needed a
separate image rebuild. `belizechain/ceiba-node:01d51bb-spec124-20261027` was
built on Ceiba with `--build-arg CARGO_FEATURES=testnet-fast-epoch` (verified in
the image: `specVersion 124`, `slot_duration 6000`, **`epoch_length 300`**),
pinned in `/opt/belizechain/.env`, and rolled out at 18:03Z. All twelve methods
return `result`, not `-32601`:

| Group | Methods |
|---|---|
| Governance | `belizechain_governanceCouncil`, `…CouncilTerm`, `…Elections`, `…NextProposalId` |
| Staking | `belizechain_stakingValidators`, `…ValidatorCount`, `…CurrentEpoch`, `…LastRewardDistribution` |
| Bridge | `belizechain_bridgeChains`, `…bridgeTransactions` |
| Oracle | `belizechain_oracleFeeds`, `…oracleManualRates` |

Values read back after the rollout: `bridgeChains` → **13** chains, all
`enabled: true` (the §4 Gap 7 genesis seeding, confirmed through the API rather
than through `state_call`); `governanceCouncil` → 3 members; `stakingValidatorCount`
→ 1. Chain continued across the restart (300,072 → 300,101) at 5 blocks / 30 s.
Rollback: `.env.bak-pre-node-20261027` + `76dea3f-stable2609-20261019`.

**122 was live (2026-10-25).** Applied hot from 121 via `sudo.sudo(System::set_code)`; no node
restart. Blob 1,592,424 bytes, blake2b-256
`fc42727e2bbe280d5a2b4bbbd818d1cd3d9f1a08afcc0e4cac46c2fe59ab60c4`, built with
`--features testnet-fast-epoch`. No storage migration: both changes are additive (a new pallet
at index 39, a new map in an existing pallet), so `CURRENT_RUNTIME_VERSION` is unchanged.
Verified live afterwards: `ZkAttestation` is in the pallet set, and
`submit_incoming_unlock`, `DuplicateSourceTransaction` and `SourceTxHashUsed` are all in
metadata. `EpochDuration` was 300 slots before **and** after — the check that matters, since a
blob built without the feature has stalled this chain before.

What 122 ships: `pallet-zk-attestation` at index 39 (Groth16 verification is **not** usable
until a trusted setup exists — verify-only, see `ZK_ATTESTATION_CEREMONY_PLAN.md`), and the
`SourceTxHashUsed` replay guard in `pallet-belize-interoperability`.

Rollback blob for 121 → 122: `artifacts/runtime-spec121-live.wasm` (1,509,932 B, blake2b-256
`1c458e7953063258fb165529c871c8a191c9cd4fb630e0c18e772e644a73efd5`) — extracted byte-exact
from `:code` **before** the upgrade. Restore with
`upgrade-runtime.py <blob> --rpc … --without-checks --execute`.

**Capture the rollback blob at upgrade time, not from whatever is already in `artifacts/`.**
The file present before this upgrade was `runtime-spec117-live.wasm`, which is the rollback for
117 → 121 — correct for that upgrade, and two versions behind for this one. Rolling back with
it would have skipped 118–121 entirely.

⚠️ **`state_getStorage` keys must use little-endian twox128.**
`xxhash.xxh64(data, seed).digest()` returns **big-endian** bytes; Substrate uses
`.intdigest().to_bytes(8, 'little')` for seeds 0 and 1. A big-endian key silently returns
`None` for every read, which reads exactly like “the map is empty”. Always verify the helper
against `System.Number` (it must equal the chain head) before trusting any storage survey.

**117 → 121 shipped four changes at once**, because 118–120 were committed but never
deployed: `unlock_conviction` (governance call 46) plus conviction-bond enforcement, a
corrected `transfer_bbzd` self-transfer error, the P1-08 BelizeX matching engine, and the
bridge consolidation.

**119 was the first of these that needed a storage migration.** `OrderEntry` gained an
`escrow` field, so `pallet-belize-belizex`'s `STORAGE_VERSION` went 0 → 1 and
`runtime/src/migrations.rs` `CURRENT_RUNTIME_VERSION` went 2 → 3. The migration **purges**
`OrderBook` / `PairOrders` / `AccountOrderCount` rather than reinterpreting old bytes —
any limit orders resting on the live chain are dropped, which is correct because none can
ever have filled. 118's changes did not require a migration (`ConvictionLocks` is a new map
that starts empty) but the conviction change is behavioural: a vote at level > 0 now needs
the bond free (2,000 DALLA at level 3). Any upgrade bringing either forward must be built
with `--features testnet-fast-epoch`.

**117** was applied hot (`sudo.sudo(System::set_code)`, 2026-10-22) from 116, with no
node restart. Blob 1,492,283 bytes, blake2b-256
`e4f072179dc326b5063df2c4bebcccd00c57d93b50574812206f22bc29811ca0`, built with
`--features testnet-fast-epoch` and boot-verified at **duration 300, 1 authority** before
submission. Content = removal of `pallet-belize-community`'s `FeeCalculator` trait and the
whole SRS fee-exemption path (see §4.6). Verified live afterwards: `Community` metadata
has **no** `FeeExemptionUsage` storage, no `FeeExemption*` event, error or constant, and
still 15 calls / 24 events / 39 errors / 24 storage items. Rollback blob
`/data/upgrade-117/onchain-code-116-rollback.wasm` (1,489,640 B, blake2b
`5ec421fab9fbf6733a43779484fd46b7aebff33a00e0355d8a12ed30e69b3afe`).

⚠️ **`BabeApi_current_epoch` field [8:16] is the epoch's START slot, not the
current slot** — it is constant for the whole epoch. Read the slot from the
block's BABE `PreRuntime` digest instead (the live head advances ~1 slot/block).
Arithmetic that treats it as the current slot reports the wrong time to the next
boundary.

⚠️ **The genesis hash does NOT identify the chain.** Chain D re-genesised from Chain C's
spec, so it shares C's hash exactly. Disambiguate by **name (Jade) + head height + date**,
never by hash alone. Full lineage: `docs/operations/CHAIN_LINEAGE.md`.

Re-verify:
```bash
R=https://belizechain.org/rpc
curl -s -H 'Content-Type: application/json' -d '{"id":1,"jsonrpc":"2.0","method":"state_getRuntimeVersion","params":[]}' $R
curl -s -H 'Content-Type: application/json' -d '{"id":1,"jsonrpc":"2.0","method":"system_chain","params":[]}' $R
```
⚠️ The runtime-version method is **`state_getRuntimeVersion`** (integer result). There is
no `runtime_version` method — using it returns nothing and looks like a dead node.

### 2.2 Host — re-verified 2026-11-11

| | |
|---|---|
| Host | **`ceiba`** — Tailscale `100.119.97.38`, LAN `10.0.0.19` |
| Access | `ssh wicked@ceiba` (Tailscale). LAN fallback `10.0.0.19` |
| Containers | **21 running** · 0 exited · 0 failed units |
| Node image | `belizechain/ceiba-node:c8afe2d-spec129-20261205` (rollout 2026-12-05; previous `ac61adc-spec126-20261111`) |
| Public ingress | **Oracle edge proxy** `129.213.95.153` → ceiba over the tailnet |

**Image pins on the host** (`/opt/belizechain/.env`, read from the host 2026-12-05):

| Service | Pinned image | Rollback tag |
|---|---|---|
| `ceiba-node` | `belizechain/ceiba-node:c8afe2d-spec129-20261205` | `ac61adc-spec126-20261111` (`.env.bak-pre-node-c8afe2d-20261205`) |
| `api-gateway` | `belizechain/api-gateway:f150ac4-20261111` | `70327ddb-20261021` (`.env.bak-pre-services-20261111`) |
| `indexer` | `belizechain/indexer:f150ac4-20261111` | `c2b70fc-metrics-20261021` (`.env.bak-pre-indexer-20261111`) |
| `pakit` | `belizechain/pakit-storage:c492acb-expiry-20261117` | `a06f3be-sites-20261117` (previous pin; no dedicated `.env` backup) |
| `kinich` | `belizechain/kinich-quantum:e60ae87-20261111` | `b1a048f-clean-20261022` (`.env.bak-pre-services-20261111`) |
| `ui` | `belizechain/blue-hole-portal:b504258-ceiba-20261109` | previous pin, see `.env` backups |
| `maya` | `belizechain/maya-wallet:b504258-ceiba-20261109` | previous pin, see `.env` backups |
| `nawal` | `belizechain/nawal:31015f3` | `belizechain/nawal:39c4076-auth-20261020` |
| `nawal-mesh` | *(shares `NAWAL_IMAGE`)* | same |
| `org` | `belizechain/org-site:8c4de7e-org-20261109` | — |
| `explorer` | `jacogr/polkadot-js-apps@sha256:c0cc223b…` | — |

**The 2026-11-11 rollout brought five images to repo HEAD.** Each was built **on Ceiba**
from an rsynced tree, because the host has no checkout and no CI job builds these images.Verified after each rollout by comparing `sha256sum` of the changed files in the running
container against the repo — `pakit` (`storage_proof_connector.py`, `metadata_store.py`)
and `kinich` (`circuit_validator.py`, `result_retriever.py`, `blockchain/__init__.py`) are
**byte-identical**, and the gateway image resolves `qs 6.17.1` / `body-parser 1.20.9`.

The node image was verified **before** the pin moved: `BabeApi_configuration` decoded from
the running image gives `epoch_length 300` / `slot_duration 6000`, and
`scripts/check-node-image-parity.sh --remote ceiba` reports
`✅ Node image is at parity with the client surface`. That check also **failed** against
the previous pin — the old image predated `node/9baeede`, so the release gate had been red.

**2026-12-05 — rebuilt at repo HEAD to clear the parity gate.** The previous pin
(`ac61adc-spec126-20261111`, built 2026-11-11) predated `node/6c52ac2` (2026-12-03), so
`check-node-image-parity.sh` was red on the client surface. `c8afe2d-spec129-20261205` was
built **on Ceiba** from a `git archive` of HEAD with
`--build-arg CARGO_FEATURES=testnet-fast-epoch`. Before the pin moved, `BabeApi_configuration`
read from the built image in `--dev` reported **slot 6000 ms / epoch 300** and spec **129**.
After the rollout: live epoch **300 PASS**, authoring preflight matched **BABE 1/1 and
GRANDPA 1/1**, no panic/ERROR, and the parity check is green on both the client surface
(`node/6c52ac2`) and the embedded runtime (`runtime/c27f967`, spec 129). Rollback is
`.env.bak-pre-node-c8afe2d-20261205` → `ac61adc-spec126-20261111`.

**2026-11-17 — `pakit` moved to `a06f3be-sites-20261117` for `.bz` hosting.** It moved again
the same day to **`c492acb-expiry-20261117`** (paid-hosting expiry enforced on the serve path;
§2.5), which is the live pin. Two defects
had to be fixed before a hosted domain could serve anything (both in `pakit@a06f3be`):
`_content_hash()` blake2b'd the *text* of a content id, so the on-chain value was a digest
nothing could resolve, and no route read `Bns.HostedWebsites` at all. The new
`GET|HEAD /sites/{domain}[/{path}]` reads the chain record on every request (bypassing the
connector's domain cache), fetches the blob from the DAG and serves it with a sandboxed CSP
— user-uploaded HTML must not run script on the API origin. The global security middleware
was overwriting CSP *after* the route returned, so the sandbox policy was silently lost; the
default now applies only when a route has not set one.

Verified live: `https://testnet.belizechain.org/api/pakit/sites/pakit.bz` → **200
`text/html`, 3855 B**, and the served bytes' `sha256` equals the content address committed
on chain (`bec6162a…`). `…/index.html` → 200; `…/about` → 404; unhosted `maya.bz` → 404 with
an explicit reason. nginx needed `-s reload` after the recreate (fixed upstream names are
resolved once per worker).

> ⚠️ **That last sentence stopped being true on 2026-11-23.** The seven static `upstream`
> blocks were replaced by per-request `resolver` targets and **deployed**, so a recreated
> backend is now picked up without a reload. Proven rather than claimed: `api-gateway` was
> forced from `172.20.0.14` to `172.20.0.23` and `/api/gateway/health` stayed 200 with no
> nginx action. Before that deploy the same requests returned `502 no resolver defined`.
> See §5 for the bind-mount trap that the deploy itself exposed.

⚠️ **`.env` backups are the rollback mechanism**, not a documented previous-tag list.
Before any pin change the live file is copied to `.env.bak-pre-<change>-<stamp>`; to roll
back, restore that file and `up -d <service>`. Images are never pruned, so the old tag
still exists locally.

⚠️ **`100.81.45.25` / `10.0.0.222` are the RETIRED host.** Decommissioned 2026-10-07 — it
runs no containers. Any instruction naming it is stale. The name `ceiba` was reused for
the new box on 2026-10-07, so **the hostname no longer disambiguates** the two machines —
the IP does.
⚠️ `10.0.0.229` is **stale** (that was WiFi; WiFi was disabled 2026-10-07). LAN is `10.0.0.19`.

Deploy model: `/opt/belizechain` on ceiba is **not a git checkout**. Deploys copy changed
files in; script + doc details in `docs/operations/CEIBA_OPERATIONS_RUNBOOK.md`.

### 2.2a Second node — reef (Oracle Always Free AMD micro) — verified 2026-12-05

| Fact | Value |
|---|---|
| Host | `reef` / container `reef-node`; Oracle `us-ashburn-1`, AD-3; public `157.151.189.49`, tailnet `100.120.89.19` |
| Access | `ssh reef` (user `ubuntu`); RPC bound to `127.0.0.1:9944`, metrics to `100.120.89.19:9615` |
| Image | `belizechain/ceiba-node:c8afe2d-spec129-20261205` |
| Role | **full node, not an authority** — `session.validators` is 1 (Ceiba). A 2-of-2 promotion was attempted and rolled back on 2026-12-05: the 1/8-OCPU micro could not sustain GRANDPA voting and finality froze for 73 min. See [`FINALITY_STALL_2026-12-05.md`](operations/FINALITY_STALL_2026-12-05.md) |
| Promotion history | Validator account `r1Tf3QcNEaWKUCnpXBcVkDJwLJKDgrT1W1ezohNou4wHRPYxc`, funded and KYC L2, **1,000 DALLA staked**, session keys purged. Keeps the stake so a properly-sized host can be promoted without repeating the setup |
| Resources | 1/8 OCPU, 1 GB RAM + 2 GB swap, 45 GB disk (7 GB used), chain DB 1.7 GB |
| Acceptance | genesis `0xb2664568…b5ef`, spec **129**, block **855,237** hash `0x5d5c862d…5588c` **identical** to Ceiba; `Role: FULL`, 1 peer |
| Monitoring | Prometheus `reef-node` target up; 12/12 targets, 0 firing alerts. `ChainFinalityLagging` now covers the gap that made this stall invisible |
| Free tier | 1 of 2 AMD micros; 94/200 GB block; A1 allowance untouched |

### 2.3 Public endpoints — verified 2026-10-22

All five names resolve to `129.213.95.153` (Oracle edge, TLS terminates there):

`belizechain.org` · `www` · `testnet` · `wallet` · `portal` · `explorer`

| Kind | Endpoint |
|---|---|
| HTTP RPC | `https://belizechain.org/rpc` |
| WS RPC | `wss://testnet.belizechain.org/ws` |
| Per-name frontends | apex/`www` = org site · `testnet`/`portal` = Blue Hole Portal · `wallet` = Maya Wallet · `explorer` = explorer |

**Frontend images, 2026-10-22:** both built on ceiba from `ui@b08cd28` and pinned in
`/opt/belizechain/.env` — `UI_IMAGE=belizechain/blue-hole-portal:b08cd28-ceiba-20261022`
(226 MB), `MAYA_IMAGE=belizechain/maya-wallet:b08cd28-ceiba-20261022` (231 MB). Rollback
pin = the prior tags (`blue-hole-portal:3e30ab9-ceiba-20261021`,
`maya-wallet:nawalproxy-20261022`); `.env` backup
`backups/.env.pre-ui-b08cd28-20261022-164522`. Verified after the roll: six names serve the
right app, `/rpc` and `/ws` answer 405 (POST/upgrade only) on every name, `/api/nawal/health`
and `/api/pakit/health` 200, zero absolute `belizechain.org` URLs baked into either bundle,
and the new page strings (`Register Handle`, `Chain of Title`, `Verify Commitment`) are
present in the wallet image — the fabricated `Wicked (Founder Node)` / `Ambergris Caye &
Cayes` strings are gone from both.

**Backend services, 2026-10-22:** `nawal` and `kinich` were rebuilt on ceiba from the
commits above and rolled one at a time, each verified before the next.

- `nawal:b3f1500-mesh-20261022` (from `nawal-ai@b3f1500`) — healthy, logs
  `Connected to BelizeChain: ws://ceiba-node:9944` and
  `Identity verifier initialized (mode=production)`. Rollback `nawal:39c4076-auth-20261020`.
- `kinich-quantum:b1a048f-clean-20261022` (from `kinich-quantum@b1a048f`, 1.71 GB) —
  healthy, `Connected to BelizeChain`, `persisted API job state via PostgreSQL`, local
  simulator enabled, Azure/IBM disabled. `/health` and `/api/v1/status` 200 in-network and
  through the edge. Rollback `kinich-quantum:5220c8a-pgfix1`.
- `ceiba-nawal-mesh` — new, see §4.5. Brought the host to **19 containers**.

⚠️ **`gem` and `belizechain.org` needed no rebuild.** `gem@6ace3ff` changed only
`.gitignore` plus agent files, and `belizechain.org@d76c381` changed only a comment in
`lib/constants.ts` that the bundler strips — so `ORG_IMAGE` still points at
`698b2be-org-20261021` and that is correct, not stale. A pin that lags HEAD is only a
defect when the deployed bytes differ.

⚠️ **`infra`'s `.env.example` and `README.md` are repo-only.** They do not exist in
`/opt/belizechain`, so a "missing on host" report for them is expected — only
`docker-compose.ceiba.yml` is a deployed file.

⚠️ Hostname routing is by `$root_backend` map in the edge nginx. Every name also serves
`/rpc`, `/ws`, `/api/{nawal,kinich,pakit}`, `/ipfs` — the frontends derive those from
`window.location.origin`, so **any name that does not proxy them breaks the UIs**.
⚠️ From the workstation, chain RPC is reachable at `https://belizechain.org/rpc`. The
internal `ws://100.119.97.38:9944` needs tailnet access.

### 2.4 🔴 Live chain authority keys — verified 2026-11-07; partly superseded 2026-11-17

**The live chain used to be writable by anyone on the internet.** Rotated 2026-11-07; the
history matters because it explains what is still untrusted.

> **Re-measured 2026-12-05 — the table below is a 2026-11-07 snapshot and is no longer
> current for `Sudo.Key`.** On 2026-11-17 the sudo key was rotated again, to
> `r1WwqnjLgrD5i55vX1D4U5Q4fSoQBoUDCWampx58b51Pwd9ce`. Its key is off-host at
> `~/.belizechain-keys/sudo-2026-11-17.json` (0600 on the operator workstation; recorded
> in [`SPEC129_PROXIMITY_UPGRADE.md`](operations/SPEC129_PROXIMITY_UPGRADE.md)) and its
> free balance is **199.998 DALLA**. The 2026-11-07 key `r1T7BYVAQ…` is **no longer
> sudo**. It remains the **sole identity issuer** for all three attributes, holds the
> three 1,000-DALLA issuer bonds and **2,950,110.99 DALLA**, and its key is
> `~/.belizechain-keys/sudo-old-2026-11-17.json` (0600, same workstation, verified
> 2026-12-05 to derive to `r1T7BYVAQ…` from both `secretPhrase` and `secretSeed`). The
> issuer row and rotation history below are still accurate; the `Sudo.Key` row is not.

| Fact | Was (until 2026-11-07) | Now |
|---|---|---|
| `Sudo.Key` | `0xd43593c7…da27d` = **`//Alice`**, the public Substrate dev key | `0x32967ce9…3fb017`, SS58 `r1T7BYVAQEF6GVZJFuvCqaHQt7tfdw8zdHyaNwjeHYmbdkYaP`. Secret generated on Ceiba, stored 600 at `/opt/belizechain/keys/sudo-new.json`, never transmitted. **Superseded 2026-11-17 — see note above.** |
| Authority | same `//Alice` key, sole BABE authority at weight 1 | `r1UTSENDje4c5CkcoFaudXWqQu1bCEMBLag4JgvH8ydKSk9vX`, BABE `0x6e451283…cc981e`. Enacted at **block 461281, epoch 1538** — `pallet_session` delays a set change by one session, so the queue was populated a boundary earlier and that is expected, not a failure |
| Identity issuers (all three lists) | same `//Alice` key was the sole entry in `SsnIssuers`, `PassportIssuers` **and** `BiometricIssuers` | `r1T7BYVAQ…`, one bond per attribute (1000 DALLA each). Rotated 2026-11-07 by `scripts/rotate-identity-issuer.js`, which adds the replacement *before* removing the old entry so no list is ever empty |
| RPC authentication | **none** — `system_health` and `state_getStorage` answer unauthenticated over `https://testnet.belizechain.org/rpc` | **unchanged.** Nothing was added in front of the RPC, so a *future* key mistake is still world-readable in one request |

Measured proof that the demotion took effect, taken from the **public** endpoint
(`wss://testnet.belizechain.org/ws`), all six readings at block 461312 / epoch 1538:
`//Alice` calling `sudo.sudo(…)` is rejected `sudo.RequireSudo`
(`{"module":{"index":6,"error":"0x00000000"}}`); the replacement key returns
`ExtrinsicSuccess`; `Session.Validators` is the single new account; `Babe.Authorities`
is `0x6e451283…`; and all three issuer lists name the new account.

A sweep of **every** non-map storage entry whose name suggests held privilege
(`operator|admin|authorit|issuer|committee|member|council|owner|signer|approv|trusted|manager|officer|registrar|moderat|arbiter|witness|relay|provider`)
returns **zero** references to the old account. Maps were skipped because their keys
are unknown — that is a real blind spot, not full coverage, and is stated so nobody
reads "zero hits" as a proof over map-typed storage.

Why this was done rather than left as a note: `pallet_sudo` is only as private as
`Sudo.Key`, so a published dev key meant anyone could call
`sudo.sudo(System::set_code(…))` (replace the runtime),
`sudo.sudo(System::set_storage(…))` (rewrite balances, KYC, land titles) or
`sudo.sudo(System::kill_prefix(…))`. No amount of pallet hardening survives an attacker who
holds Root.

**Therefore, still true:**
- Treat anything written to this chain **before 2026-11-07** as attacker-controlled. In
  particular the `WUSDC/bBZD` reserves were never backed by a minted bBZD, and `//Alice`
  held the mint path.
- `scripts/bootstrap-dex.js` is no longer *blocked* by this: while `//Alice` held `Sudo` it
  could overwrite the minted bBZD and the `CentralBankReserves` figure in one extrinsic, so
  seeding reserves was pointless. **It is still not pre-approved.** Running it mints roughly
  100,000 DALLA of liquidity and ~200,000 bBZD, and the sudo account holds ~1,050 DALLA
  free (the rest of what it was funded with is locked in three 1,000-DALLA issuer bonds),
  so the funding step needs either a large transfer or another `forceSetBalance` — i.e.
  **more minting on a live chain**. That is an owner decision, a different class of action
  from rotating a key.
- The RPC still has no authentication. Exposure of the *key* is fixed; exposure of *reads*
  is not.

Full record, ordered remediation steps, and the five traps hit during execution:
[`docs/security/MAINNET_READINESS.md`](security/MAINNET_READINESS.md) blocker #13. Verify the
current key rather than trusting this table:

```bash
R=https://testnet.belizechain.org/rpc
KEY=0x5c0d1176a568c1f92944340dbfed9e9c530ebca703c85910e7164cb7d1c9e47b
curl -s -H 'Content-Type: application/json' \
  -d "{\"id\":1,\"jsonrpc\":\"2.0\",\"method\":\"state_getStorage\",\"params\":[\"$KEY\"]}" $R
# 0x32967ce9…3fb017  => rotated
# 0xd43593c7…da27d  => STILL //Alice, exposure open
```

**2026-11-11 — the rotation removed `//Alice`'s privileges but not its money. Now reclaimed.**

Measured before the fix: `//Alice` held **957,513.011358374210 DALLA** (31% of supply) on a
seed printed in every Substrate tutorial, and its stale BABE/GRANDPA `NextKeys` were still
registered (it was not in the *authority set* only because the account is not a staking
validator). Two genesis-funded accounts whose seeds are in neither this repo nor the
operator's key folder held **1,000,000 DALLA each**; both had `nonce 0` and had never been
used. The only gate keeping the public key out of consensus was KYC — `joinValidators`
requires `meets_validator_kyc` (L2) and the account has neither an Identity nor an Oracle
KYC record.

Fixed with one `session.purgeKeys()` signed by `//Alice` (removes the latent session keys)
and three root-only `sudo(balances.forceTransfer(…))` calls. `force_transfer` preserves the
existential deposit, so each source keeps 0.001 DALLA rather than reaching 0:

| Account | Before (DALLA) | After (DALLA) |
|---|---:|---:|
| `//Alice` `r1Wm6WgK…` | 957,513.011358374210 | 0.001 |
| genesis `r1Ues1jmC…` | 1,000,000.000000000000 | 0.001 |
| genesis `r1TxVCxAx…` | 1,000,000.000000000000 | 0.001 |
| sudo `r1T7BYVAQ…` | 3,109.988514537667 | 2,960,622.996649908069 |

Blocks: purge **519,515** (`0x71c9c80e…`), `//Alice` sweep **519,532** (`0xeda786fb…`),
genesis sweeps **519,544** (`0x90221f28…`) and **519,547** (`0xea514f94…`). Issuance moved
only by the purge fee that was burned — **0.000223003808 DALLA**, from 3,102,266.899107000700
to **3,102,266.898883996892** — so the sweeps were pure transfers. Post-state at
block 519,559 / finalized 519,557: lag 2; `Sudo.Key`, `session.validators` and the single
BABE/GRANDPA authority unchanged; `session.nextKeys(//Alice)` now `none`.

✅ **Residual, deliberate (re-measured 2026-12-05):** **95.4% of supply sits on
`r1T7BYVAQ…`, the former sudo and current sole issuer** — not on the live sudo key, which
holds only 199.998 DALLA. That separation is better than one key doing both jobs, but the
supply key is a single 0600 JSON file on one workstation. Before any external user depends
on the token, move operating float to the faucet/treasury, hold the rest on a key that
cannot call `set_code`, and move the issuer key to offline custody. Also still open: the
boot spec pins `//Alice` (item 1.6), so a re-genesis resurrects the account.

---

## 3. Authority order — when documents disagree

1. **Live chain / host** (RPC, `docker ps`, storage reads) — ground truth, always.
2. **Source of truth in code** — `Cargo.toml`, `runtime/src/lib.rs` `construct_runtime!`,
   `pallets/*/src/lib.rs`, `api_server.py`.
3. **This file** — for ecosystem state.
4. **Narrative docs** (`README.md`, `docs/*`) — lowest. Treat any live value in them as
   unverified until checked against 1–2.

Rule: **never resolve a disagreement by preference or by what sounds newer — read the
source.** A doc claiming a value that the code contradicts is drift, and the code wins.

---

## 4. Open workstreams

> **Looking for what is still *outstanding*?** This section records workstreams that
> have a narrative and an evidence trail. For a flat list of everything still open
> — including the items that are blocked on an owner decision rather than on code —
> read [`plans/REMAINING_WORK.md`](plans/REMAINING_WORK.md). It is the tracker; this
> section is the detail behind some of its entries.

### 4.0 ✅ Fixed and deployed — the WUSDC/BBZD oracle guard was one-sided, and its rate source was empty

Found 2026-10-27 while verifying the 123 upgrade. **Not a live outage** — see
severity below — but it will be a real one the moment the DEX is populated.

#### It is latent, not live

Verified on Ceiba: **`BelizeX::TradingPairs` has 0 entries and `LiquidityPools`
has 0 entries.** The DEX has no markets at all, so no swap, guarded or otherwise,
can execute today. An earlier version of this note described bBZD trading as
"disabled"; that overstated it. The correct statement is that the guard has never
fired because there is nothing to trade, and the defects below are waiting for the
first pair.

#### Defect 1 — the rate source is empty, and cannot fill itself

`BelizeXOracleProvider::get_crypto_exchange_rate` prices the bBZD leg by asking the
Oracle for `USD/BZD`. `Oracle::get_exchange_rate` prefers `ManualExchangeRates`,
falls back to `PriceFeeds`, and returns `None` if neither is fresh.

| Query (live, 2026-10-27) | Result |
|---|---|
| `OracleApi_price_feeds` | `0x00` — **0** aggregated feeds |
| `OracleApi_manual_exchange_rates` | `0x00` — **0** manual rates |
| `Oracle::OperatorCount` | unset · `OracleOperators` **0** entries |

`MinConsensusOperators = 3`, so the aggregated path cannot produce a rate
*structurally* — not "has not yet". That leaves exactly one live source, the
admin-gated `Oracle::update_exchange_rate`, which writes `ManualExchangeRates` and
expires after `MaxDataStaleness = 100` blocks — **10 minutes** at 6 s blocks. A
one-off call unblocks the pair for ten minutes and re-blocks it.

#### Defect 2 — the guard only checks one direction

| Site | Condition | Effect |
|---|---|---|
| `execute_trade` | `base == WUSDC && quote == BBZD` | guarded |
| `execute_multihop_trade` | hop `WUSDC -> BBZD` | guarded |
| `execute_trade` / multihop | **`BBZD -> WUSDC`** | **not guarded** |
| `execute_trade` / multihop | every other pair (incl. DALLA/BBZD) | not guarded — correct |
| `add_liquidity`, `place_limit_order` | n/a — never consults the oracle | see below |

The *pair* scope is deliberate and documented in `pallets/belizex`: WUSDC is a USD
representation so `USD/BZD` is its correct reference, while DALLA floats and has no
USD rate.

The *direction* scope is not deliberate — it is an artifact of the formula.
`implied_rate = amount_out * 1e6 / amount_in` only equals `USD/BZD` when the trade
is WUSDC in, BBZD out. In the reverse direction the same expression yields
`USD/BZD`'s reciprocal, so the comparison would fail by construction. Guarding only
the orientation the formula happens to fit leaves the mirrored risk — WUSDC, the
USD representation, leaving the pool at an unchecked rate — completely open.

**The trap for whoever fixes this.** Widening the condition alone makes things
*worse*, not better: `get_crypto_exchange_rate` returns `Some` only when
`quote_asset == BBZD` and `None` otherwise. Extend the guard to `BBZD -> WUSDC`
without also fixing the provider and every reverse trade is rejected outright by
the fail-closed branch — an unchecked direction becomes a dead one, and it looks
like the guard working. The provider has to answer in both orientations (invert
when `base` is BBZD) *before* the guard can be widened.

#### The order book is a carve-out, not a bypass

`place_limit_order` → `match_order` settles at the maker's limit price with **zero
oracle consultation**. That is defensible and should stay: the guard exists to stop
the AMM from pricing off a missing or manipulated reference, and an order-book fill
moves already-escrowed funds between two consenting parties without touching a
pool. There is no pool to drain. Do not "fix" this by adding an oracle check —
that would make bilateral trades impossible to price.

#### Fixed in spec 124 — live since 2026-10-27

| # | Change | Where |
|---|---|---|
| 1 | `reference_rate()` returns the orientation-correct rate and substitutes the peg when the oracle has none | `pallets/belizex/src/lib.rs` |
| 2 | `BBZD_USD_PEG = 2_000_000` (BZ$2.00 = US$1.00) as the provider's fallback | `runtime/src/lib.rs` |
| 3 | One `enforce_oracle_deviation()` replaces two duplicated inline blocks, and covers both directions | `pallets/belizex/src/lib.rs` |
| 4 | 11 tests: both directions × {accept, reject, fail-closed}, multihop reverse hop, and the pure orientation/peg cases | `pallets/belizex/src/tests.rs` |

The order in the earlier plan turned out to be load-bearing in a way that only
showed up in testing: widening the guard *before* fixing the provider would have
made the reverse direction permanently untradeable, because the provider answered
`None` whenever bBZD was the base side and the guard fails closed. The provider had
to answer in both orientations first.

**Falsified, not just passing.** Reverting the gate to `(WUSDC, BBZD)` only makes
the three reverse-direction tests fail; removing the reciprocal makes four others
fail, including the one that accepts a correctly-priced reverse trade. Both halves
are load-bearing.

**The reverse pair does not exist in genesis,** which is why this was latent rather
than live: `TradingPairs` is keyed by an ordered tuple and only `(WUSDC, BBZD)` is
listed. `create_trading_pair` is `PairListingOrigin`-gated, so listing
`(BBZD, WUSDC)` is a deliberate governance act — and until 124 that act would have
silently created a second market for the same two assets with no price guard at all.
The tests now list the pair before exercising it, so they model the real trigger
rather than a state that cannot occur.

**What is still required before the DEX is usable:** nothing in 124 creates a
market. `TradingPairs` and `LiquidityPools` are still empty on Ceiba, so trading
remains impossible until governance lists pairs and someone provides liquidity. 124
makes that safe; it does not make it happen.

**Deployment status: live.** Shipped in spec 124 on 2026-10-27 using the same
capture-rollback → rehearse → dry-run → deploy → verify sequence as 123. Verified on
the chain: spec 124, epoch still 300, `:code` hash matching the submitted blob,
blocks still importing at 6 s. Rollback target is
`artifacts/runtime-spec123-live.wasm`.

#### Corrected in spec 126 — **live since 2026-11-10**

124 gave the provider `BBZD_USD_PEG` as a fallback so an empty Oracle could not
dead-end the pair. That fixed the symptom by disabling the guarantee: `execute_trade`
rejects a guarded trade **only** when the provider answers `None`, so a constant on
that path made `enforce_oracle_deviation`'s rejection unreachable on this runtime.
The guard was written to fail closed and, for guarded pairs, could not.

The unit tests did not catch it because `pallets/belizex/src/mock.rs` passes `None`
as the peg — the pallet was tested against the behaviour the runtime did not have.

126 passes `None` on that path. A dark feed now halts `WUSDC ↔ bBZD` instead of
pricing it at the peg.

**Why 124's premise no longer holds.** It assumed no rate could ever exist, because
`OracleOperators` was empty against `MinConsensusOperators = 3`. Three operators are
seated now, so a real observation is obtainable — the fallback is no longer needed to
keep the pair alive.

**Operational consequence, stated plainly.** While no operator publishes `USD/BZD`,
`WUSDC/bBZD` trades are rejected with `OracleRateUnavailable` and deposit that event.
That is the guard working, not a regression — but the pair's liveness now depends on a
live feed. DALLA markets are unaffected: `is_oracle_guarded` covers `WUSDC ↔ bBZD`
only, both orientations.

**Falsified, not just passing.** Restoring `Some(BBZD_USD_PEG)` makes the runtime test
`dex_oracle_provider_reports_a_dark_feed_as_no_rate` fail with
`left: Some(2000000), right: None`; passing `None` makes it pass. Neither is cosmetic.

**Deployed 2026-11-10.** 125 and 126 shipped together in one `sudo.sudo(System::set_code)`
— 125's landledger approval change had never been deployed either, so the chain had been
running without it since it merged. Blob 1,606,598 bytes, blake2b
`83fcd0f41150669f89045d44e27625235f77ba14fcbc89821250e8ac5690e47f`, built with
`--features testnet-fast-epoch`. Read back from the chain afterwards: `specVersion 126`,
`transactionVersion 4`, on-chain `:code` byte-identical to the submitted blob, epoch
duration still **300 slots** before and after, blocks still advancing.

Two things worth carrying forward:

- **`transaction_version` moved 3 → 4**, and that came from 125 (`6af53e3`), not 126. Signed
  extrinsics built against v3 are no longer valid; clients must re-read metadata. Anything
  holding a pre-signed transaction from before 2026-11-10 will be rejected.
- **No migration was required** and none was registered (`type Migrations = ()`): no pallet
  bumped its `storage_version` between 124 and 126, and no pallet index changed. Verified
  by diffing `storage_version` lines across `fc8aae7..HEAD` before submitting.

The blob for the previous version was **not** kept as an artifact before this upgrade —
`artifacts/*.wasm` is gitignored, and only specs 117/121/122/123 were on disk. The live 124
`:code` was extracted from chain state and saved to `artifacts/runtime-spec124-live.wasm`
**before** submitting, which is the rollback path. It exists only on one workstation; no
copy has been placed on Ceiba.

### 4.0a ✅ RESOLVED 2026-11-07 — genesis council roles are assigned from a seat ladder

Found 2026-10-27 while reading the new `belizechain_governanceCouncil` RPC on the live chain:
all 3 seated members report `role: "Founder"`, but `BoardRole::Founder.max_count()`
returns **1** (`pallets/governance/src/lib.rs:714`). The cause is
`BuildGenesisConfig::build`, which hardcodes `role: BoardRole::Founder` for *every*
entry in `council_members` (`pallets/governance/src/lib.rs:2412`). The cap is only
enforced on the runtime appointment path, never at genesis, so a 12-seat council
(as `testnet_genesis` and the mainnet roster both intend) would seat **12 Founders**.

Severity is **low, not an authorization defect**: `BoardRole` is descriptive
metadata — `Founder` is never tested in a signing/privilege path (only `name()`,
`is_rotating()`, `max_count()`, and `board_composition()` read it). The damage is
that `board_composition(Founder)` reports 3 against a cap of 1, so the role table
misrepresents the council's shape.

Two ways to close it, both governance decisions rather than code-only ones:

1. Genesis fix — assign distinct roles per seat (or add an explicit `role` field to
   the `council_members` genesis tuple) so a 12-seat roster reads as the bicameral
   structure it is. Takes effect only on a re-genesis, so it is the right fix for
   mainnet and a no-op for the running testnet.
2. Migration — reassign the live 3 seats and bump `CURRENT_RUNTIME_VERSION`. Only
   worth it if the live roster's shape matters before the next re-genesis.

**Resolved on 2026-11-07** by the genesis route, before the next re-genesis: `GENESIS_SEAT_LADDER`
(`pallets/governance/src/lib.rs:752`) hands out one role per seat (Founder, TechnicalSteward,
FSCRepresentative, …) and asserts when the input exceeds the ladder, so a 12-seat roster reads
as the bicameral structure it is. Genesis now also recomputes `BoardComposition` from the seats
it writes, closing the second half — `add_board_member` reads that counter, so a further Founder
could previously be appointed while the invariant looked satisfied.

**Verified live, 2026-11-17**, rather than taken from the commit: `belizechain_governanceCouncil`
returns **Founder ×1** (`r1UTSEND…`) and **TechnicalSteward ×1** (`r1T2JCTa…`), matching
`boardComposition` exactly. The old observation — three seats all reporting `Founder` — is gone.

### 4.1 Honesty sweep (Tier-2 code audit) — IN PROGRESS

Scope: accidental mocks, incomplete implementations, dead ends, fail-open paths — claims
that succeed without doing the work. **Distinct from** the runtime-upgrade track (§4.3);
they are different workstreams that were previously only tracked in chat, which is why
this file now exists.

| repo | status |
|---|---|
| `belizechain` | **DONE** — `landledger` anchor, `community` deposit, orphan storage (277 items / 0 orphans), doc-API sweep (`e506ef4`) |
| `kinich-quantum` | **DONE** — 5 rounds, `2cce5db`; tracker fabrication, XCM false success, ZNE/readout, CID/proofs |
| `pakit-storage` | **SWEPT 2026-10-14** — 13 commits `3478c91`→`28b6ea7`; declared-but-unbound public API, README documented a facade that never existed, dual module identity, inert ML, fabricated quantum results, ZK proofs never generated, a logging regression introduced *and* reverted here, CI red since 2026-10-03 → green; see below |
| `nawal-ai` | **DONE 2026-10-20** — audit findings **F-01 … F-15 all closed**; 3 extrinsics corrected, 12 impossible storage reads remapped or made honest, mesh comms fixed and a runner added; see below |
| `gem` | **SWEPT 2026-10-22** — SDK stopped reporting failed calls as success (5 findings, `dc8bb38`); `access_control` admin set capped at `MAX_ADMINS` and its storage keys pinned by test (`e14f39f`). **34 proptest harnesses re-run 2026-10-23: 34 passed, 0 failed, 4.65s.** Actions remains dead for this repo (minutes exhausted), so all verification is local. **Not audit-clean beyond AUDIT-GEM-01.** |
| `infra` | **SWEPT 2026-10-14** — `api-gateway` + `indexer` (the only unaudited services) are **clean**. 2026-10-23: `relayer/` added, see below |
| `ui` | partial — fabricated service fallbacks removed 2026-10-07; **page-level seed data remains** |
| `belizechain.org` | **SWEPT 2026-10-22** (`cb10306`) then **again 2026-10-23** (`9529238`) — four fabricated feature pages rewritten (jaguar-mode, zk-proof, bridges, radio); the 93–100% coverage claim replaced with measured figures; 18→12 decimals; consensus pallet index corrected to 30; jaguar-mode's "one enforcement point" corrected to four; treasury corrected to 7-of-12 threshold multi-sig; the burn paths that DO exist documented (`burn_dalla`, `governance_burn`); Next.js upgraded 16.4.0→16.4.3. **COMPLETED 2026-10-23** — every page and every MDX doc read line-by-line. This pass found the **GEM SDK is not on npm** (`npm view @belizechain/gem-sdk` → 404), so all six install snippets were wrong; **Ed25519 does not exist** in any pallet (attestations are `blake2_256` of an off-chain-salted attribute); the **cookies page claimed no browser storage** while the language switcher writes the `belizechain.locale` localStorage key; Kinich QML is **4,314 lines across 22 files**, not "8,245+ / 33"; the faucet drips **100 DALLA**, not 1,000; Tutorial 5's marketplace **contract does not exist**; Nawal's teacher is **`Qwen/Qwen3.8-27B`**, not DeepSeek-Coder-33B, and **Opacus is declared but never imported**; the genome is **~1.3 KB**, not 5 KB; Pakit's ">3x compression" was **withdrawn by its own README**; Kinich's "Falcon" schemes are **ML-DSA aliases**. Gates: tsc 0, eslint 0, build exit 0, doc-claims PASSED. |

**Bridge state (2026-10-23).** The authoritative page is `docs/bridges/README.md`; scope for a
real relayer is `docs/bridges/RELAYER_SCOPE.md`. Summary:

- **XCM does not exist and will not be added.** `pallet_xcm` has zero commits in git history.
  The `staging-xcm`, `xcm-builder`, `xcm-executor`, `polkadot-cli` and `polkadot-primitives`
  workspace dependencies were removed from `Cargo.toml` on 2026-10-23 — all five were
  declared-but-unconsumed. `staging-xcm` remains transitively via `pallet-contracts` and
  `cumulus-primitives-core`; that is an SDK internal, unreachable from any runtime call.
  XCM requires a cumulus collator and a parachain slot, which contradicts the sovereignty model.
- **What exists:** `pallet-belize-interoperability` at runtime index 27 — 51 chain identifiers,
  ML-DSA-87 signatures, `BridgeAsset` limited to DALLA/bBZD, KYC L2 for messaging and L3 for
  operators, escrow, liquidity pools, disputes.
- **Gap 1 closed 2026-10-25:** `confirm_external_delivery` (call_index 12) is the only writer
  of `BridgeTransaction.external_confirmation`, and it refuses to write unless the transaction
  already reached `ReadyForExecution`/`Finalized` — i.e. the ML-DSA-87 threshold was met.
  Before it, that field was declared and never set, so `Finalized` described our own
  bookkeeping and nothing about the far side. **Its weight is now measured** (8 reads,
  2026-10-25) — the derived AMENDMENT block it used to carry is gone.
- **One bridge, not two (spec 121).** `send_cross_chain_message` now queues a
  `BridgeTransaction` with `BridgeOperation::MessagePassing` instead of writing a parallel
  `CrossChainMessages` row. That map, `NextMessageId`, and the redundancy they implied are
  gone. `MessagePassing` had been declared in the operation enum and never constructed — the
  duplicate path was the mistake.
- **The two validator registries are now comparable.** `BridgeValidators` holds ML-DSA-87
  keys; `BelizeBridgeReceiver.sol` holds `secp256k1` addresses. Neither key derives from the
  other and neither chain can read the other's set. `set_evm_address` (call 13, map
  `EvmAddressOf`) records the declaration, and
  `infra/relayer/scripts/check-validator-sets.mjs` compares the two sets and exits non-zero on
  drift. This makes drift **visible**; it does not prevent it. Preventing it needs
  `pallet_beefy` + `pallet_beefy_mmr`, neither of which is in `construct_runtime!`.
- **First end-to-end delivery, 2027-01-01 (local EVM only).** All three bridge validators
  (oracle-1/2/3, KYC L3) recorded `set_evm_address`; `BelizeBridgeReceiver` deployed on a local
  Hardhat EVM (chain 31337, `0x5fbdb231…0aa3`, threshold 3, `BELIZE_GENESIS` = live genesis) with
  `BelizeWrappedToken` wDALLA wired as asset 0 (`0xe7f1725e…0512`). Live `Finalized` bridge tx 1
  (`LockAndMint`, 99.2 DALLA) was delivered with `deliverValue` (`0xee21c8d6…bb36`, minted
  99,200,000,000,000 wDALLA to the target address) and `confirm_external_delivery(1, 0xee21…)` was
  then submitted on the live chain (block 1,247,945), so `external_confirmation` is set where it was
  `None`. `check-validator-sets.mjs` → ALIGNED. The counterparty is a local Hardhat node — not a
  public network, no inbound path. Details: `docs/bridges/RELAYER_SCOPE.md`.
- ⚠️ **A regeneration deletes a hand-written AMENDMENT block.** `scripts/bench_weights.sh`
  writes `--output` **wholesale**, so anything a human added to `weights.rs` is gone with no
  warning. This is the bug already hit on `belizex`, whose block was silently overwritten.
  `bench_weights.sh` now refuses to touch such a file unless `ACCEPT_AMENDMENT_LOSS=1` is set,
  so the loss is a decision rather than a surprise. Before accepting, confirm the pallet source
  still matches what the benchmark measures — regenerating a tree whose extrinsic changed after
  the benchmark was written yields a measured-*looking* number that under-charges.
  **As of 2026-10-25 no `weights.rs` carries an AMENDMENT block** — the six that did
  (`community`, `governance`, `interoperability`, `mesh`, `oracle`, `staking`) were all
  regenerated or re-measured. Verify with `grep -l AMENDMENT pallets/*/src/weights.rs` before
  citing this paragraph.
- ⚠️ **The earlier claim "all six are upward-biased" was wrong** — `unlock_conviction` was
  derived 44 % *under* and `cast_vote` 25 % *under* while their read counts were overstated.
  Bias must be verified per axis (ref_time vs reads/writes), never asserted per entry.
- ⛔ **Do not "fix" an amendment by moving its derived term to the `#[pallet::weight]` call
  site.** The call site already reads `T::WeightInfo::<fn>()`, so an added term would stack on
  top of the post-regeneration measured value and **double-charge**. The call site is for terms
  the generated file cannot express — a loop bound, a variant count — not for values awaiting
  measurement. (`belizex`'s `place_limit_order` is the legitimate case: it adds
  `cancel_order() × MaxOrdersPerPair` for a purge walk, which `match_orders` genuinely cannot
  measure.)

**The six amendments, itemised (read 2026-10-24).** Only three pallets actually carry
hand-edited *numbers*; the rest are rationale. This was the verification list for the
`ACCEPT_AMENDMENT_LOSS=1` regeneration run; **it has since been run — see the results table
below, and note the two rows whose expectation was wrong.**

| Pallet | Entry | Kind | Predicted | Actual |
|---|---|---|---|---|
| `community` | `finalize_community_proposal` | rationale only — storage access went **down** (`repatriate_reserved` → `unreserve`) | lower | ✅ 91.83 ms, down 10 % |
| `governance` | `cast_vote` | derived: **+2 reads, +2 writes** for the conviction bond | authoritative | ⚠️ 82.81 ms, **up 33 %** |
| `governance` | `reveal_vote` | derived, same cause | authoritative | ✅ 58.46 ms, flat |
| `governance` | `unlock_conviction` | **never measured**, hand-derived from scratch | first real measurement | ⚠️ 35.11 ms, **up 77 %** |
| `interoperability` | `acknowledge_message` → `confirm_external_delivery` | derived from `submit_incoming_unlock` | first real measurement | ⛔ reverted — benchmark bypasses identity checks |
| `mesh` | `register_mesh_sender_key` | **hand-estimated**, added after the file was generated | first real measurement | ⚠️ 18.11 ms, **up 21 %** |
| `oracle` | `verify_merchant` | rationale only — one read either way | ~unchanged | ✅ 11.12 ms, **0 reads** — the "one read" was also wrong |
| `staking` | `distribute_rewards` | derived: **+1 read, +1 write** for the epoch gate | authoritative | ✅ 40.23 ms, flat |

**`mesh` was done on 2026-10-24, out of band, and is the one to learn from.** While
investigating this table, two defects surfaced that the smoke test could not see:

- `submit_mesh_transaction` had been charged **+1 read and no time at all** for the
  sr25519 verification P1-07 added. Committed raw 29.08 ms vs measured 68.84 ms, and that
  measurement was on *battery*, so the AC truth is higher still. Fixed to 86.05 ms (battery
  measurement × 1.25) as a deliberate upper bound.
- `register_mesh_sender_key` had **no benchmark**. That put the pallet at 17 `WeightInfo`
  methods against 16 benchmarks, and `bench_weights.sh` requires an exact match — so it
  **skipped mesh entirely**, and the hand-estimated value could not be regenerated at all.
  Benchmark added; coverage is 17/17.

**The general rule: adding a `#[pallet::call]` without adding its benchmark silently locks
that pallet out of weight regeneration.** Nothing surfaces it until the freshness guard
fires.

#### AC regeneration run, 2026-10-24 — five replaced, one deliberately reverted

All six were regenerated on AC power (`ADP1/online = 1`, cores verified at 4.6–4.8 GHz).
**Five replaced; one reverted because the benchmark measures a cheaper path than production
takes.** Measured before → after (committed values, 1.25× applied):

| Pallet | Entry | Before | After | Verdict |
|---|---|---|---|---|
| `community` | `finalize_community_proposal` | 102.60 ms | **91.83 ms** | ✅ replaced — predicted *down*, was down |
| `governance` | `cast_vote` | 62.36 ms | **82.81 ms** | ✅ replaced — up 33 % |
| `governance` | `reveal_vote` | 57.69 ms | **58.46 ms** | ✅ replaced |
| `governance` | `unlock_conviction` | 19.80 ms | **35.11 ms** | ✅ replaced — up 77 % |
| `mesh` | `submit_mesh_transaction` | 86.05 ms | **85.90 ms** | ✅ replaced — battery bound was within 0.2 % |
| `mesh` | `register_mesh_sender_key` | 15.00 ms | **18.11 ms** | ✅ replaced — hand-estimate under by 21 % |
| `staking` | `distribute_rewards` | 39.30 ms | **40.23 ms** | ✅ replaced |
| `oracle` | `verify_merchant` | 19.49 ms / 1 read | **11.12 ms / 0 reads** | ✅ replaced — derived value over-charged |
| `interoperability` | `confirm_external_delivery` | 31.24 ms / 4 reads | **66.58 ms / 8 reads / 155 KB PoV** (2026-10-25) | ✅ resolved — bypasses removed, re-measured |

**The "all six are biased upward" claim in the earlier table was wrong.** `unlock_conviction`
was derived 44 % *below* its real cost and `cast_vote` 25 % below — while their read counts
were overstated. A derived weight can be conservative on one axis and optimistic on the
other; "biased upward" has to be verified per axis, not asserted per entry.

**✅ RESOLVED 2026-10-25 — the bypasses are gone, and `confirm_external_delivery` is measured.**
`interoperability::confirm_external_delivery` (then called `acknowledge_message`) was the one
genuine under-charge in this table: the extrinsic calls `T::Identity::verify_bridge_operator`
and `T::Identity::is_sanctioned`, and both runtime adapters short-circuited under
`runtime-benchmarks` (`return true` / `return false`). The benchmark build did 2 reads fewer
than production, and the derived 4 it carried was itself only a partial count.

All 15 benchmark-mode early returns in `runtime/src/lib.rs`'s `pub mod providers` have been
removed. Benchmarks now write the real state the gate reads, through a defaulted
`Config::seed_bench_kyc` hook implemented in the runtime — the same idiom as the existing
`make_council_member` / `make_mediator` / `make_house_member`. After regeneration,
`confirm_external_delivery` measures **8 reads** (was 4, production-real) and its hand-written
`AMENDMENT` block is gone.

> ⚠️ **That measurement's 155 KB proof estimate is not a typo.** A `BridgeTransactions` row
> contains `pq_signatures: BoundedVec<(AccountId, BoundedVec<u8, 4627>), 32>` — 32 ML-DSA-87
> signatures of up to 4,627 bytes each, so the encoded worst case really is ~149 KB. Reading
> one row can therefore pull 155 KB of PoV, and `confirm_external_delivery` does exactly
> that. Budget it against the 5 MiB block PoV limit before raising the signature bound.

> 🔴 **The seeding rule that is easy to get backwards: seed the *cheapest* level the gate
> accepts, not the maximum.** `Identity::get_verified_kyc_level` probes L3 → L2 → L1 and
> stops at the first match, so an account that only just qualifies fails the higher probes
> and costs **more** reads than a fully-verified one — L1 costs 8 `Identity` reads, L3 only
> 4. Seeding L3 for a `>= 1` gate under-measures by four reads. `meets_kyc_requirement(who,
> N)` is the opposite: it probes only level `N`, so cost is set by the argument.

**Only `interoperability` was under-charged; it no longer is.** All eight affected pallets
were regenerated on AC power and **no read count dropped** — every delta is upward, from
+17 % (`community::endorse_peer`, 8→10 reads) to +292 % (`governance::nominate_for_delegate`,
3→9). Treat any entry that comes out **higher** than the committed value as a signal the
benchmark is measuring a hotter path than the source suggests — not as noise to average
away.

**`oracle::verify_merchant` was reverted in error and then re-measured — the corrected
finding.** An earlier revision of this section claimed the council branch reads
`Members`/`ProposalOf`/`Voting` and that Root short-circuited past them. **That was wrong.**
`EnsureProportionMoreThan` does not read storage at all: it matches the origin payload
(`o.caller().try_into()` against `RawOrigin::Members(n, m)`, then `n * D > N * m`). The
collective's storage is read earlier, by `pallet_collective::close`, which carries its own
weight. Both branches of `EitherOfDiverse<EnsureRoot, EnsureProportionMoreThan<..>>` are
O(1) with **zero DB access**, so a Root-origin benchmark measures the same cost a council
motion pays inside this extrinsic.

The extrinsic's only counted DB access is one `MerchantCategories` write — the generated
file's own annotation reads `Oracle::MerchantCategories (r:0 w:1)`. `block_number()` is
not counted: `add_sanction` calls it too and also reports zero reads. Re-measured twice
independently (10.79 ms, 11.12 ms), and corroborated by `add_sanction`'s identical
`writes(1)`, no-reads shape. The derived 19.49 ms / 1 read was over-charging, and it has
been replaced.

**The trap, stated generally: a benchmark is only as good as the code path it exercises.**
Two ways it silently diverges from production, both seen here:
`#[cfg(feature = "runtime-benchmarks")]` bypasses that remove real storage access, and mock
verifiers that accept anything (`AcceptAllMeshVerifier`). In each case the benchmark
**passes**, the generated number **looks measured**, and it **under-charges** — the unsafe
direction.

> ⚠️ **Origin choice is *not* one of those ways — verify before assuming.** A privileged
> origin that short-circuits an `EitherOfDiverse` looks like an under-charge but usually is
> not: modern FRAME `EnsureProportion*` traits read the counts from the origin payload, not
> from the collective's storage. Check the SDK source before writing either a revert or a
> benchmark helper.

**Nothing in the table is under-charged as of 2026-10-25.** All entries are measured or
bounded upward, and the benchmark-mode KYC bypasses that caused the one real under-charge are
gone. Treat any entry that comes
out **higher** than the committed value as a signal the benchmark is measuring a hotter path
than the source suggests — not as noise to average away.
- **Gap 2 staffed 2026-10-23:** `infra/relayer/` exists and runs, but acknowledges nothing by
  design. The only shipped adapter is `null`; compose defaults to `RELAYER_ADAPTER=null` +
  `RELAYER_MODE=observe`. There is no deployed bridge contract on any foreign chain, so a
  relayer that acknowledged anything would be lying. A growing
  `belizechain_relayer_pending_messages` backlog is the expected signal.
- **Not built:** message delivery to a foreign chain. `send_cross_chain_message` records intent;
  no worker delivers it.

**Governance conviction — unbounded vote weight, found and fixed 2026-10-23.** The most
serious finding of the sweep, and it was live.

`cast_vote` and `reveal_vote` computed `(conviction as u32).max(1)` from a caller-supplied
`u8` with no ceiling, so `cast_vote(id, 0, 255)` bought **255× voting weight** and took no
lock. Nothing constrained it: no `MaxConviction`, no clamp, no balance lock anywhere in the
pallet. The pallet's own doc table described a 1×/2×/3×/6× ladder with 0/7/30/90-day locks
that the code did not implement. Pre-existing since `e8aa532` (2026-03-06).

Fixed by implementing the documented design rather than capping it down to what the code
happened to do:

- `MAX_CONVICTION = 3`, with `CONVICTION_MULTIPLIERS = [1, 2, 3, 6]` and
  `CONVICTION_BOND_MULTIPLIERS = [0, 1, 5, 20]` as named tables, not literals.
- Conviction above 3 returns `InvalidConviction` from both vote paths.
- The bond is reserved **before** weight is computed, so it leaves `free_balance` and
  already discounts the stake component. It is non-additive across proposals, tops up when a
  voter raises their level, and the unlock block only ever moves later.
- `unlock_conviction` (call 46) returns the bond after the lock expires, or fails with
  `ConvictionStillLocked`. At runtime the base is 100 DALLA, so levels cost 100 / 500 /
  2,000 DALLA for 7 / 30 / 90 days.

10 tests pin it: the table, the ceiling from both entry points, the bond amount per level,
non-additivity, top-up, early-reject, release, and no-lock. **The weight is now measured**
(AC regeneration, 2026-10-24): `unlock_conviction` 19.80 ms → **35.11 ms**, and the hand
derivation had been 44 % under — the largest single error the AC run found.

**`infra` sweep detail (2026-10-14).** `api-gateway` and `indexer` are the newest services
(added 2026-10-11) and had never been audited. They came out **clean**, and unusually so —
the docs state what is *not* verified, which is the opposite of the failure mode this sweep
looks for. Verified rather than trusted:

- README endpoint lists match the code exactly: 13 REST routes, 10 GraphQL queries, 9 gateway
  RPC methods. `belizechain_getChainInfo` is genuinely **not** served — it appears only in
  comments explaining the deliberate omission.
- The README's load-bearing claim (state is pruned, so a from-genesis backfill is impossible)
  **reproduces against the live node**: `state_getStorage` fails with `UnknownBlock: State
  already discarded` at blocks 100/1000/50000, and succeeds ~5 blocks back from the head.
  Boundary probe: readable at head−250, discarded at head−255 — consistent with the stated
  256-block window.
- Cross-service contract holds: the gateway queries `indexer.{blocks,transactions,gaps}` — the
  exact tables the indexer creates — behind a `to_regclass` existence guard.
- No committed secrets or build output: only `.env.example` is tracked (`dist/`, `node_modules/`,
  `.env` are ignored), and `keystores/`, `backups/`, `data/` have **0** tracked files.
- The services report absence honestly: misses report the range actually searched and
  distinguish a *confirmed* absence from an *unestablished* one.

One real finding, annotated not rewritten: `infra/docs/NEXT3_ROADMAP_LANDED_2026-09-10.md`
claims "all 4 validators healthy", which describes the local `docker-compose.validators.yml`
swarm rather than Ceiba — the live chain is **single-authority** (verified 2026-10-14 via
`GrandpaApi_grandpa_authorities`: a 41-byte payload = 1 × 32-byte key + 8-byte weight). Its
`ui` claims also conflict with `ui/UI_WIRING_STATUS_CURRENT.md`.

That swarm is not a throwaway harness, though, and "healthy" is only the container health
check. Measured 2026-10-24: all four containers were running against
`generated_specs/chainspec-mainnet-raw.json` (`chainType: "Live"`), genesis
`0x8b66304f…` — **a fifth chain, not Jade** — and it was forked and dead. `#13753` carried
two distinct best hashes across the four nodes (ceiba + cayo on `0x1b98…43e4`, maya + reef
on `0xbbec…488d`), finality stopped at `#13751`, and the last block timestamp is
`2026-09-15T13:34:42Z`, so it had been stalled **38 days**. Logs date from 2026-09-13; the
2026-10-18 restart only reset container uptime. All four published 9944/30333/9615 on
`0.0.0.0`.

**Stopped 2026-10-24.** `docker compose -f docker-compose.validators.yml down`, run
**without `-v`** so the four `infra_val-*-data` volumes would survive for forensics; an
evidence snapshot was taken before stopping, at `/tmp/swarm-evidence-2026-10-24.txt` on
the host. `--force-authoring` is now gated on
`${FORCE_AUTHORING:+--force-authoring}` (0 occurrences by default, 4 with the opt-in
set) — a four-authority swarm does not need it. See the P1-24 section in
`docs/security/security-audit-results.md` for the evidence table.

> ⚠️ **The forensics were never done and can no longer be done — verified 2026-11-22.**
> This paragraph said the volumes "survive" in the present tense. They do not. All four
> `infra_val-*-data` volumes were **wiped 2026-11-07 with owner approval** (recorded in
> `docs/plans/REMAINING_WORK.md` §3.5, which four other documents contradicted), and the
> `/tmp` snapshot was cleared by the host's 2026-11-21 boot — `/tmp` is tmpfs-backed and
> nothing had copied it anywhere durable. `docker volume ls` on Ceiba now returns no
> volume matching `val`, and no container from the swarm remains, so its logs are gone
> too. **What survives is only what was written down on 2026-10-24**: the 2–2 best-hash
> split, the finality stop at `#13751`, the last block timestamp, and the `--force-authoring`
> setting. Any further question about *why* those four diverged has to be answered from a
> fresh reproduction (`scripts/local-swarm.sh` exists for exactly that) rather than from
> this incident.

**`pakit-storage` dependencies (2026-10-23).** Nine open Dependabot alerts, all cleared
on patch-level pins: `aiohttp 3.14.3 -> 3.14.4` (eight alerts: 3 high, 3 medium, 2 low)
and `black 26.3.1 -> 26.10.1` (one high). Verified, not assumed — both install and import
in `.venv`, `pytest` gives **633 passed / 10 skipped**, `ruff` clean.

Two things worth knowing before reading those numbers as "closed":

- **The alerts will lag the fix.** Dependabot tracks `requirements.txt`, whose only
  content is `-r pakit_requirements.txt`, so the pin lives in the included file and the
  alert state only updates after GitHub's "Configured Graph Update: pip" job runs. It was
  still `queued` when this was written. The fix is in the repo; the badge is not yet.
- **`black --check` reports 41 files would be reformatted — on both versions.** The
  identical 41 on the old 26.3.1 pin means this is pre-existing, not caused by the bump.
  Reformatting them is a separate decision and was deliberately not bundled.

**`pakit-storage` sweep detail (2026-10-14).** Security posture came out clean; the
**public API surface and the README** did not. Verified rather than trusted:

- Auth is fail-closed: the dev bypass needs `PAKIT_ENV` in {development,dev,test}, otherwise it
  logs and returns **False**; admin compares with `hmac.compare_digest` (503 unset / 403 mismatch).
  `payment_strict` defaults **True**. All 8 documented `/api/v1/*` routes exist — no fabricated endpoints.
- **Declared-but-unbound exports (real, silent).** `pakit/__init__.py` listed `Pakit`,
  `PakitStorageEngine`, `StorageTier` in `__all__`, but `find_packages()` does not install the
  repo-root `__init__.py`, so `from pakit import Pakit` raised `ImportError`. `backends/__init__.py`
  did the same with `DagBackend`. Both were resolved with lazy `__getattr__` re-exports. The
  regression test fails on pre-fix code (proven via `git worktree` of HEAD).
- **The README documented an API that has never existed.** 22 call sites used a `pakit` facade
  object (`pakit.store`, `pakit.quantum_compress`, `pakit.store_ipfs`, `pakit.pin`,
  `pakit.train_ml_optimizer`, `pakit.enable_ml_optimization`, `pakit.get_metrics`, …) and four
  more used `storage.get_dag_stats`/`get_info`; `DagBlock.create` and `MerkleDAG.add_block` do not
  exist either, and the MerkleDAG proof methods are `@staticmethod` taking *blocks*, not
  `target_hash=`/`root_hash=`. Also: `tier="auto"` could never match (`StorageTier` is a plain
  Enum, so the string passed through and was used as a member), `local_path=` is `storage_dir=`,
  `get_efficiency_report()` returns a **nested** dict, an invented cost/CO₂ metrics payload
  (`data_farm_killer_score: 98.5`) was removed, and one code fence was unbalanced (39 — odd).
  Features with no implementation are now marked **roadmap**, not shown as working code.
- ⚠️ **The logging finding was real but the fix was wrong, and this file recorded the wrong
  conclusion.** `api_server.py` and `blockchain/storage_proof_connector.py` are the only two
  modules using **loguru**, which interpolates **brace-style only**; every other module uses
  stdlib `logging` (percent-style). 49 brace-style calls in those two files were rewritten to
  `%s`, which made loguru print the placeholder literally and **drop the argument** — turning
  49 working calls into 49 silently wrong ones. Reverted from the exact pre-fix lines, plus 4
  further pre-existing percent-style calls in the same files. The guard test asserted `%s`
  **everywhere** and so passed through the regression; it is now style-aware (loguru → braces,
  stdlib → percent) and checks placeholder/argument counts. Verified it flags 52 sites on the
  pre-fix revision and none now. **Lesson: check which logging library a file imports before
  "fixing" a convention.**
- Checked and **correct**: `auth/`, the payment gate, route wiring, the tracked `.env` (no secrets,
  but it *was* tracked while `.gitignore` only covered `env/` — untracked, since secret scanning
  is disabled on that repo). `.env`'s redundancy with `.env.example` was noted.
- **Not fixed, flagged:** `setup.py` installs 23 generic top-level packages via `find_packages()`
  (`core`, `ml`, `p2p`, `auth`, `blockchain`, …), which pollutes the global namespace; because
  `core/__init__.py` imports via `pakit.core.*` while `api_server.py` imports flat `core.*`, the
  same classes can load as two distinct module objects, so `isinstance` across the two can fail.

**`pakit-storage` sweep, second pass (2026-10-14, later the same day).** The first pass found the
doc/API fabrications; this pass found **live bugs**, then built the features the README had been
describing. All verified against source and, where possible, against the live chain.

- **Dual module identity (live bug).** `pakit.core.compression.CompressionAlgorithm is not
  core.compression.CompressionAlgorithm` — two class objects, so `NS.AUTO != FLAT.AUTO` and a
  comparison silently took the wrong branch, raising `ValueError: Algorithm not available`.
  Resolved with an `_AliasLoader`/`_AliasFinder` so both import conventions yield the **same**
  module object (`32232cc`).
- **ML was completely inert.** Nothing ever called `ModelRegistry.register`, so the registry was
  always empty and `MLDAGIntegration` fell back on every call (`fallback_activations: 1`,
  `ml_suggestions_used: 0`). Now wired as **advisory hints only** (`6ff6e80`), behind
  `ENABLE_ML_OPTIMIZATION` (default off), with the hint validated against real
  `CompressionAlgorithm` members so determinism is never traded for a suggestion.
- **Quantum results were fabricated.** `_submit_quantum_job` returned `success=True` with invented
  counts (`{"00":500,"01":300,...}`) and an invented `circuit_depth`, against a backend name
  (`qiskit_simulator`) that is not a Kinich local alias. Rewritten to report failure honestly
  (`86bfd94`), plus a real `KinichClient` (`33da8f3`).
- **ZK storage proofs were never generated.** The call used
  `generate_storage_proof(content_id=, data_size=, storage_location=)` against a real signature of
  `(block_cid, block_data, merkle_proof, replication_peers)`, and read `zk_proof.get('type')` on a
  dataclass. A **test asserted the buggy kwargs**, which is why it went unnoticed (`4bf14bf`).
- **The documented `Pakit` facade now exists** (`core/facade.py`, `aa88f69`) and delegates only —
  so the imports the README always showed finally resolve. Then the features it described were
  actually built: a budgeted `ResearchJobRunner` (`f75d2e5`) that estimates cost via Kinich's
  `/api/v1/jobs/estimate`, **refuses to submit over budget**, and awards an achievement only on a
  genuine success; a `BeliNftConnector` (`fa3bde0`) whose `can_mint()` proves the signer *is* the
  contract owner before submitting; and IPFS `pin`/`unpin`/`is_pinned` (`7bc2dae`).
- **Signer wiring was missing entirely.** `get_storage_proof_connector()` accepted no keypair, so
  the economy/BNS/contracts connectors could never sign and every write returned "No keypair
  configured". Now resolves `PAKIT_SIGNER_URI` via one shared loader (`e59deeb`).
- ⚠️ **The `pakit.api_server` story — my first reading was wrong, and the live check disproved it.**
  `main()` ended in `uvicorn.run("pakit.api_server:app")`, and `pakit/api_server.py` **has never
  existed in git**. But the deployed `pakit/__init__.py` was a 297-byte redirect
  (`__path__ = [dirname(dirname(abspath(__file__)))]`) that made `pakit.api_server` resolve to
  `/app/api_server.py` — so **it worked in production**. Live check: `ceiba-pakit` **Up 20h,
  healthy**, health 200. The `integration` job broke when `32232cc` replaced that redirect with the
  alias finder (whose `_FLAT_PACKAGES` excludes `api_server`); `e59deeb` repointed uvicorn at
  `api_server:app`. **Do not report a passing assertion as a bug without checking the mechanism it
  encodes** — that test was correct at the time.
- **CI was red from 2026-10-03 to 2026-10-14**; last green run `2026-10-03T20:17`. Two causes: a
  pre-existing black failure on `blockchain/bns_integration.py`, and the `integration` break above.
  Both workflows now pass. Note **black runs before ruff, so a black failure hides any ruff
  violation** — check the gates separately.
- `.github-instructions.md` describes a layout that does not exist (everything under a `pakit/`
  package; `pakit/api_server.py` and `pakit/README.md` are neither present). It is not loaded by
  Copilot and nothing references it — marked superseded with the falsehoods named, flagged for
  deletion. Also present in `ui`; **not** an org convention (2 of 8 repos).


**`nawal-ai` sweep, first pass (2026-10-19).** Verified against the live runtime
rather than by reading alone: every `call_module`/`call_function` pair was resolved
against `construct_runtime!`, and every `call_params` payload was composed with
`substrate-interface` against Jade (spec 116) in a throwaway environment that never
submits.

- **Three extrinsics could never succeed** (`4c481d8`). Composing the shipped
  payloads raises `ValueError: Parameter ... not specified`, so none could be included
  in a block:
  - `Oracle.submit_iot_data` — sent `feed_type`/`quality_score`; the pallet takes
    `feed_type_index`, `data_hash` and the five separate quality metrics.
    `prepare_oracle_submission()` **already returned the correct shape**; the submitter
    rebuilt it wrongly and read a non-existent `feed_type` key.
  - `Community.record_participation` — sent a free-text activity name; the pallet takes
    a `u8` `activity_code` and returns `InvalidActivityType` otherwise. Added
    `ACTIVITY_CODES` from `pallets/community/src/types.rs`; unknown names and the two
    attestation-gated codes (2, 3) now fail before submission.
  - `Community` SRS reads — `get_srs_info` read five fields (`participation_count`,
    `volunteer_hours`, `education_modules_completed`, `green_project_contributions`,
    `monthly_fee_exemption`) that **do not exist** on `SRSData`, so every real call
    raised `KeyError` and was swallowed into `None`. Now reads `total_contributions`
    plus the separate `CompletedEducationCount` / `GreenContributionStats` maps.
    Volunteer hours and the fee-exemption **entitlement** have no on-chain source and
    are reported as 0 rather than invented.
  - Education and green contributions now use `complete_education_module` /
    `contribute_to_green_project`: `record_participation` codes 4/5 do **not** feed the
    SRS education/sustainability scores.
  - **The tests had mocked the fabricated shapes**, which is why all three survived.
    Corrected, and proven both ways: the new tests fail on the pre-fix source
    (`git stash`) and pass after.
- **Two latent fabrication paths removed** (`4dae6af`):
  `_qsvm_forward` returned `np.random.rand(...)` (dead code, but exported and
  test-asserted — the exact shape that becomes live); it now delegates to the real
  HTTP path. `nawal/server/__init__.py` set `globals()[name] = None` on any import
  failure; making it raise exposed a genuine circular import with `api_server`, so the
  eager exports now raise with context and `ServerConfig` resolves lazily via PEP 562.
- **Checked and correct:** all 13 extrinsic names exist; `payroll_connector` already
  sent `{}` to `batch_payment(origin)` with a comment explaining that the pallet pays
  registered employees; no `mock_mode=True` default exists anywhere in production code.
- **Flagged, not changed:** `control/executor.py` registers `respond`/`reason`/
  `validate`/`search`/`execute` as stubs returning `{"stub": ...}`, and
  `controller.py` lists them in `_DEFAULT_TOOLS`; `ExecutiveController` has no
  production caller. `_classical_fallback` returns a seeded random-projection matrix
  labelled as a fallback (counted in `stats["fallback_calls"]`, but indistinguishable
  from real output at the call site). Both need an owner decision.
- **Not verified:** the `ss58_format=42` settings. The chain's prefix is 1981, but
  `system_properties` returns `{}` and the value is cosmetic for AccountId encoding —
  left alone rather than churned.

**`nawal-ai` sweep, storage reads (2026-10-19, `4ef7059`).** The same method applied to
reads: every `storage_function` name was checked against **live runtime metadata**
(`substrate-interface` → `get_metadata()`, Jade spec 116) rather than against the source
tree, because a first pass that only scanned `pallets/*/src/lib.rs` reported `System.*` as
missing — a false positive, since `frame_system` is not in this repo. **12 of 26**
`(pallet, storage item)` pairs do not exist. Every one is wrapped in `try/except`, so each
failure was silent: the read returned `0` / `None` / `[]` and looked like empty state.

The pattern behind it: the blockchain layer was written against a Polkadot-shaped chain.
`Ledger`, `Bonded`, `CurrentEra`, `ValidatorPrefs`, `ActiveValidators`,
`ErasValidatorReward` and `ValidatorMetadata` are all Substrate-standard names that
`pallet_belize_staking` does not have.

Corrected where a real equivalent exists:

| read | was | now |
|---|---|---|
| `get_stake_info` | `Staking.Ledger` | `Staking.Validators[addr].stake` (no own/delegated split) |
| `get_current_era` | `Staking.CurrentEra` | `Staking.CurrentEpoch` |
| `get_active_validators` | `Staking.ActiveValidators` | keys of `Staking.Validators` |
| `get_stake` | `Staking.Bonded` | `Staking.Validators[addr].stake` |
| `get_operator_stats` | `Oracle.OperatorStats` | `Oracle.OracleOperatorStatsMap` |
| `get_payroll_stats` | `Payroll.PeriodStats` | `Payroll.GlobalStats` — a single all-time aggregate; no per-period buckets and no government/private split, so the result is marked `scope: "all-time"` |

Made honest where **nothing** exists on chain, rather than substituting a plausible value:
`get_commission` (no `ValidatorPrefs`, no commission field on `ValidatorInfo`),
`get_validator_rewards` (`EpochRewards` is one pool per epoch; there is no per-validator
entry), `get_reputation_score` (no reputation registry in `pallet_belize_identity` —
reputation is a local federated-learning signal), `get_employee_paystub`
(`pallet_belize_payroll` stores a `payment_commitment` hash and keeps the breakdown
off-chain by design), `get_pending_submissions` (`pallet_belize_oracle` has no pending-IoT
queue; `PendingKycSubmissions` is KYC).

Six tests asserted the fabricated shapes and were corrected; they fail on the pre-fix
source and pass after. Full suite: 4031 passed, 1 skipped.

**`nawal-ai` mesh comms layer (2026-10-19, `75a8d71`).** The mesh transport is a
**communication layer**, not the training topology, and it was documented as a delivered
v1.1.0 feature while being unusable three independent ways:

- It bound `127.0.0.1`, so a node that is supposed to accept inbound gossip could not. Bind
  host is now configurable (`NAWAL_MESH_LISTEN_HOST`), loopback default retained.
- `discover_peers` queried `Staking.ValidatorMetadata` for a `network_address` field that does
  not exist. **Neither on-chain source can supply an `ip:port`**: `ValidatorInfo` holds stake,
  scores and a free-text `location` blob, while `pallet_belize_mesh` stores LoRa node IDs and
  GPS coordinates. The query could only ever return zero peers. Replaced with peer exchange
  over `/peers`, seeded by `NAWAL_MESH_BOOTSTRAP`; isolation is now reported as a configuration
  fact instead of a silent empty list.
- `/peers` did not serve `public_key`, so a discovered peer could never have a signature
  verified and **every message from it was dropped**. Served now, and both payload shapes are
  accepted.

8 tests asserted the impossible chain query and were rewritten; all 8 fail on the previous
module and pass on the new one. 4032 passed, 1 skipped.

**Flagged, not changed:** `peer_id` is caller-supplied and not bound to the advertised public
key, so a peer can claim another's `peer_id` and have its own signatures accepted under that
identity. Fixing it changes the identity model.

**Architecture question — DECIDED 2026-10-19.** Nawal's training topology is a **mesh**;
federated learning is the interim implementation, not the destination. The decision, and the
reasoning behind every choice that follows from it, is recorded in
[`nawal-ai/docs/architecture/INTENT.md`](../../nawal-ai/docs/architecture/INTENT.md) — that file is
authoritative for *what Nawal is meant to be*. Do not re-litigate it from chat history.

What changed in code (`46a6a7f`, `622c618`, and the genome/architecture commits of
2026-10-19): `GossipStrategy` implements the existing `AggregationStrategy` protocol, so the
central aggregator is one implementation among several rather than the only path;
`server/adapter_exchange.py` moves LoRA-sized deltas over the mesh; `nawal mesh` is a real
CLI runner; sequence primitives (Mamba SSM, LSTM/GRU, RMSNorm) and a graph MoE expert are
buildable from a genome.

⚠️ **What is still not deployed, and the doc says so:** no compose service starts a mesh node,
`server/adapter_exchange.py` has no serving-path importer, and no code produces a chain graph
for the graph experts. `INTENT.md` §7 carries the "correct but not in the serving path" table;
an entry is deleted the moment the module reaches the serving path.

Method that has worked: verify every finding against source; **prove the new test fails on
the old code** (use a `git worktree` of HEAD) rather than only passing on the new; use
`git stash` to prove a fix changed behaviour.

**`nawal-ai` mesh serving path — 2026-10-22 (uncommitted at the time of writing).** The
2026-10-19 work built the mesh primitives; this pass made them reachable from a deployed
node. All of it is verified by tests locally and **none of it is deployed**.

- **Adapter bytes now move over the mesh.** `blockchain/mesh_network.py` serves
  `GET /adapters` and `GET /adapters/{id}`, and `fetch_adapter()` downloads and verifies a
  payload against the id it was requested under. That is the production importer
  `server/adapter_exchange.py` never had — before this, a peer announced a CID
  (`send_model_delta`) that nothing could resolve.
- **The mesh is a deployment unit.** `infra/docker-compose.ceiba.yml` gains a `nawal-mesh`
  service (`ceiba-nawal-mesh`) running `python -m cli.commands mesh`. It binds `0.0.0.0`
  inside the compose network and publishes no host port.
- **Identity is file-backed.** `--key-file` writes `${DATA_ROOT}/nawal/mesh/ed25519.key` on
  first run. A generated key would rotate per restart, and peers pin an id to the first key
  they see — a rotating identity is refused by every peer that already knew it.
- **Peer keys are pinned (TOFU).** `_remember_peer_key` refuses to rebind a peer id to a
  different public key, and discovery drops peers with a malformed or contradictory key.
  ⚠️ **Residual, not fixed:** first contact is unauthenticated. A peer that wins the race to
  announce an id defines it, because peer exchange carries no proof that the announcer holds
  the key. Closing that needs the peer id to become a fingerprint of the public key — a
  wire-format change.
- **The chain-graph producer exists.** `blockchain/chain_graph_producer.py` reads
  `Balances.Transfer` and `Economy.BbzdTransferred` (both confirmed against
  `pallet-balances` 33.0.0 and `pallets/economy/src/lib.rs:529`, not assumed) and returns
  `ChainTransfer` records; `nawal chain-graph` runs it. Graph experts now have an input feed.
  It does not yet feed training automatically — it produces a snapshot on request.

**🔴 Found during this pass: 22 loguru calls were using `%s`.** Loguru interpolates
**braces only**; `logger.warning("x %s", v)` prints a literal `%s` and **drops `v`**. The
calls came from two different commits — the 2026-10-19 mesh work (9) and the "make failures
honest" pass (5, in `payroll_connector`, `staking_interface`, `substrate_client`,
`validator_manager`, `oracle_pipeline`) — plus 8 in new code. Fixed to `{}`, and
`tests/test_logging_format_style.py` now guards **both directions**: loguru modules must use
braces, stdlib modules must use `%`. The guard is non-vacuous — it reports 10 offenders on
the pre-fix HEAD and none after. This is the same defect that made 49 lines in
`pakit-storage` silently wrong in the opposite direction; the lesson generalises: **check
which logging library a module imports before "fixing" a format convention.**

### 4.2 Code scanning / GHAS alerts — verified 2026-10-14

> **Why nothing was visible before 2026-10-14.** Code Security and Secret Protection are
> GitHub **Advanced Security** features. The org is on **GitHub Team**, where they are
> **paid add-ons for private repos** and free only on public ones — so six of the eight
> repos were structurally blind: `code_security: disabled`, and the alerts API answered
> **403**. CodeQL had been running and uploading successfully the whole time; the findings
> were simply never exposed. Code Security was enabled on all six (≈$30/committer/mo, one
> seat); Secret Protection stays off, as chosen. Enabling it is per-repo:
> `gh api -X PATCH repos/BelizeChain/<repo> -f 'security_and_analysis[code_security][status]=enabled'`.
>
> **Do not read "0 open" as "clean" on a repo whose Code Security is disabled** — that is
> the state that hid 307 open alerts.

> 🔴 **REGRESSED — verified 2026-11-22. Code Security is `disabled` again on all six
> private repos.** `gh api repos/BelizeChain/<repo>` reports
> `security_and_analysis.code_security.status = "disabled"` (and `null` on the two public
> ones, where scanning is free) for `infra`, `kinich-quantum`, `nawal-ai`, `pakit-storage`,
> `gem` and `belizechain.org`. The alerts API answers **403** again on all six. Whatever
> enabled it on 2026-10-14 — a trial, a seat that lapsed, a manual revert — is not
> recorded anywhere in the repo, so the cause is **not known**; only the state is.
>
> **The visible symptom was a red check, and it was lying in both directions.** Every
> private repo's security workflow was failing at the SARIF *upload* step with
> `Code Security must be enabled for this repository to use code scanning`, while
> `pakit-storage`'s red `Security` run on 2026-11-22 was **simultaneously** reporting a
> pass-through of two real HIGH CVEs in its own artifact — because the job had no
> findings gate at all, its only failing step was the upload. A red check that never
> depended on findings is worse than no check: it teaches everyone to skip it.
>
> **Fixed 2026-11-22, without a licence:** the three workflows now gate on what Trivy
> finds (`exit-code: '1'`, `severity: CRITICAL,HIGH`, `ignore-unfixed: true`) and treat
> the upload as an optional reporting channel — `continue-on-error` plus a step that
> emits an explicit `::warning::` and, in `pakit-storage`, a run summary. That is not
> masking: the analysis still runs, the finding still fails the build, and the absence of
> a Security-tab entry is stated in the log instead of being inferred from a red X.
> Verified with `rhysd/actionlint` (clean on all three) and by running the exact Trivy
> flags against purpose-built images.
>
> Two follow-ups this created, both recorded rather than assumed:
> - **`nawal-ai`'s Trivy gate had `exit-code: 0`**, so it could never fail on a finding
>   either. Now `'1'`. Its Dockerfile already strips pip, so the four known findings
>   should be gone at the source; that has not been re-measured since.
> - **MEDIUM and LOW are no longer collected** in `pakit-storage`, because the action's
>   `severity` input filters the report as well as the exit code. Accepted only because
>   they previously went into an artifact nobody read, but it is a real reduction.
>
> **The same upload failure was still colouring a fourth workflow — fixed 2026-11-23.**
> `kinich-quantum`'s `Container Image Scan` (`docker.yml`) failed the job at the SARIF
> upload on 2026-11-23 (run 45198342275): the Trivy step had passed and the SARIF was
> attached as an artifact. It now carries the same `continue-on-error` + explicit
> `::warning::` treatment, verified green on `4f433ef`. Its **`exit-code` stays `0`,
> deliberately and for a different reason than `nawal-ai`'s did**: the comment above that
> setting records that the scan reuses stale Docker layers and reports packages the image
> does not contain, so gating on it would make a known-untrustworthy result block the
> build. That nuance is not a licence problem and must be settled before the gate is
> flipped — do not "fix" it by copying `exit-code: 1` here.

Counts verified 2026-10-22 (⚠️ all six private-repo figures below are **stale** — read
them as "last known", not "current", while Code Security is disabled):

> ⚠️ **13 actionable alerts were fixed in the working trees on 2026-10-22 and are
> uncommitted/unpushed**, so the counts below will not move until those commits land and
> CodeQL re-scans. Two of the ten kinich alerts are **not** code defects: `py/ineffectual-
> statement` on `await ticker_task` / `await task` flags an `await` whose value is discarded,
> which has effects. Dismiss those with justification rather than restructuring a test to
> satisfy the analyzer.

| repo | open (CS) | open (Dependabot) | note |
|---|---|---|---|
| `belizechain` | **29** | 1 | all 29 are `rust/hard-coded-cryptographic-value` in tests/fixtures/curves: 25 in `tests.rs`, 3 in `zk/attestation/src/circuit.rs` (real curve constants), 1 in `mesh/src/benchmarking.rs`. **No production code.** Dismiss with justification. The 1 Dependabot high is `hickory-resolver`, blocked on `libp2p-dns 0.45` |
| `infra` | **0** | 2 | 11 total code-scanning, all fixed |
| `gem` | **0** | 0 | 17 total, all fixed |
| `nawal-ai` | **29** | 4 | was 256; the Trivy base-image noise was resolved |
| `ui` | **0** | 6 | 2 `high` + 4 `medium`, all `vite` |
| `pakit-storage` | **3** | 8 | 3 `high` + 1 `low` + 4 `medium`, all `aiohttp` |
| `belizechain.org` | **1** | 0 | `js/stored-xss` — see below |
| `kinich-quantum` | **25** | 0 | 25 `py/undefined-export` (known FP) + 10 actionable: 3 `unused-global-variable`, 3 `empty-except`, 2 `multiple-definition`, 2 `ineffectual-statement` |

Counts above re-measured **2026-10-27** from the GitHub API (`state=open`), not carried
forward from 2026-10-22. The `belizechain` row moved 0 → 29 because that day's commits
triggered a re-scan; the alerts had been latent in test and fixture code. A count
without a date is a bug.

- **`infra` 11 → 0** and **`belizechain.org` 8 → 1**, fixed 2026-10-13/14 by the same two
  moves: workflow-level `permissions: contents: read`, and SHA-pinned third-party actions
  (CodeQL exempts the `actions/*` and `github/*` orgs, which is why `actions/checkout@v7`
  never fires while `tailscale/github-action@v4` does). Dependabot entries keep the pins
  fresh.
- **`belizechain.org`'s remaining `js/stored-xss` is a CodeQL modelling gap, not a live
  hole.** `sidebar.tsx` passes `href` from nav data to `next/link`; a `toSafeHref()` guard
  (root-relative only) was added and the *old* alert closed, but CodeQL re-raised it at the
  new line because **it does not model a custom JS function as a sanitizer**. Do **not**
  contort the code to satisfy the analyzer. Needs a dismissal with justification, or an
  untested inline-guard experiment.
- **Pending user action:** kinich's 40 dismissal requests have **not** landed
  (`state=dismissed` is empty). Approve in **Security → Code scanning → Dismissal
  requests**. pakit's 6 did land.
- ⚠️ org is near its **2,000 monthly Actions minutes**; private-repo CI is billed. Don't
  push speculatively.

**Re-measured 2026-11-11 — the backlog is now 5 code-scanning and 2 Dependabot, all triaged.**

| repo | open CS | open Dependabot |
|---|---|---|
| `belizechain` | 1 | 1 |
| `infra` | 1 | 1 |
| `pakit-storage` | 2 | 0 |
| `belizechain.org` | 1 | 0 |
| all others | 0 | 0 |

Two dependency alerts remain open, and **neither can be closed from this workstation**: the
`gh` token carries `repo`/`workflow`/`gist`/`admin:repo_hook`/`read:org` but **not
`security_events`**, so `PATCH …/dependabot/alerts/{n}` is unavailable. Dismiss both in the
Security tab, or `gh auth refresh -s security_events`.

- **`belizechain` GHSA-5j98-2g5x-46v6 — `hickory-resolver 0.24.4`, high.** Reached only by
  `libp2p-dns 0.42.0 ← libp2p 0.54.1 ← sc-network`; `litep2p`'s copy is already 0.26.3, past
  the fix. Fixing the libp2p copy needs `libp2p-dns ≥ 0.45`, and polkadot-sdk pins libp2p
  0.54.1 in stable2606, stable2609 **and** master, so no rev clears it. The advisory —
  *`Resolver::lookup()`/`lookup_ip()` obscure DNSSEC validation failures* — is unreachable
  here: the resolver is engaged only for `/dns/` multiaddrs and `testnet-spec.json` sets
  `bootNodes: []` with one node and `shouldHavePeers: false`. **Do not add it to
  `deny.toml`'s `ignore`:** cargo-deny does not report it (it is GHSA-only, absent from
  RustSec), so the entry would fail as `advisory-not-detected` and mask a future real one.
  Same rule the file already documents at length.
- **`infra` GHSA-mrhx-c7xc-m3w5 — `zod 3.25.76`, high.** Transitive through **`hardhat`**,
  a devDependency: `hardhat → @nomicfoundation/hardhat-zod-utils → zod`. The relayer image
  runs `npm ci --omit=dev`, so neither hardhat nor zod is in the production image, and no
  source file imports zod. The relayer is also not deployed — it sits behind the
  `profiles: ["relayer"]` gate and no container exists. Clearing it needs `hardhat` to move
  to zod 4 upstream; an `overrides` pin would break the dev toolchain for no runtime gain.

**Re-measured 2026-11-17 — two regressions and three fixes landed since the table above.**

- 🔴 **Code Security is disabled again on all six private repos.** `GET /code-scanning/alerts`
  returns `403 Code Security must be enabled for this repository`, so `infra`,
  `kinich-quantum`, `nawal-ai`, `pakit-storage`, `gem` and `belizechain.org` are **blind a
  second time**. This is the exact state §5 warns about: their "0 open" is an absence of
  data, not absence of findings. It also explains the **CodeQL `configuration error`** in
  `kinich-quantum` and `nawal-ai` Security Audit runs on 2026-11-16 — the upload is rejected.
  Re-enabling is a billing/add-on decision, not a code fix. **2026-12-05 — re-verified still
  disabled on all six.** GitHub Team prices Code Security as a GHAS add-on (~$30/committer/mo);
  under the project's free-tier policy it stays off. The Trivy finding gates added 2026-11-22
  remain the effective control, so a red Security check now reflects findings rather than a
  missing licence.
- **`belizechain` Security Audit is red for a new advisory, RUSTSEC-2026-0487**
  (`hickory-proto`, panic on malformed `alpn` while parsing SVCB/HTTPS **text/zone-file**
  records). Issued 2026-11-11, patched `>=0.26.2`, unaffected `<0.20.1`. The node resolves
  the 0.24.x line via `hickory-resolver 0.24.4 ← libp2p-dns 0.42.0 ← libp2p 0.54.1`, so it
  needs the same libp2p-dns ≥0.45 bump that blocks RUSTSEC-2026-0381 — upstream-blocked.
  Wire-format decoding is **not** affected, and the node's `bootNodes` is empty, so it is
  not reachable here. **Owner decision 2026-11-17: escalate, do not suppress** — the
  advisory and the ten siblings found in the same DB refresh stay visible in CI, and a
  scoped SDK-bump task tracks the only real fix. See
  [`plans/SDK_BUMP_ADVISORY_CLUSTER.md`](plans/SDK_BUMP_ADVISORY_CLUSTER.md).
- **`pakit-storage` pins `dnspython 2.9.1`; the fix is `2.9.2`** — a one-line bump.
  Its nine `aiohttp` high alerts are **stale scan state**: the pin is already `3.14.4`, which
  is the first patched version. The pending Dependabot re-scan should clear them.
- **`ui` and `belizechain.org` both resolve `next@16.4.3`; the advisory fixes at `16.4.5`.**
  A lockfile bump, not a source change.

**Updated 2026-12-28 — 2026-12-27 system security audit remediated and pushed.**

- Full report: `infra/docs/SYSTEM_SECURITY_AUDIT_2026-12-27.md` (remediation table and
  "Final state" section).
- Rust: `fips204` 0.5.2, `wasmtime` 36.0.25, `serde_json`/`url`/`snow`/`quinn-*`/
  `libz-sys` bumped; the remaining SDK-pinned advisories are triaged in `deny.toml`
  and `security-audit.yml` with a tripwire step (`cargo audit` + `cargo deny` green).
  Governance weight amendment plus the governance-proptest clippy fix are in
  `belizechain` `5cb18e0`.
- npm: 0 vulnerabilities in all six JS projects (`ws`, `vite`, `minimatch`,
  `cross-spawn`, `semver`, `postcss-selector-parser` updated).
- Workflows: least-privilege `permissions:` and full-SHA action pins across all 8
  repos; default SECURITY.md templates replaced.
- Dockerfiles: non-root `USER`, `HEALTHCHECK`, and hadolint-clean across all 15
  tracked Dockerfiles. `ceiba-kinich` was rebuilt on the non-root image and redeployed
  2026-12-31 (`belizechain/kinich-quantum:8150d1c-20261231`, uid 999:999; `/health` 200
  internally and through nginx) — the earlier image predated the `USER kinich` change.
- Dependabot: 12 open alerts remain — `belizechain` 1 (hickory-resolver, SDK-pinned),
  `nawal-ai` 1 and `pakit-storage` 10 (stale; manifests already pin the fixed
  versions).
- **Cleared 2026-12-31:** `gem` workflows re-enabled (5 workflows); Ceiba
  `/data/nawal/{models,checkpoints,data}` + `/data/logs/nawal` chown'd to uid 999
  (container write test passes; the host resolves 999 to `dnsmasq` — same numeric id);
  spec 130 live (§4.3).
- Still open: the `_dmarc.belizechain.org` TXT record does not exist yet; private-repo
  Code Security/PVR is a GHAS decision; HF `revision=` pinning needs verified SHAs.

### 4.3 Runtime upgrade track

- **Rule that must not be broken:** every runtime build passes
  `--features testnet-fast-epoch`. `BabeEpochDuration` is compile-time (300 with / 14 400
  without); a blob built without it silently changes epoch length and permanently halts
  block import. That is how Chain C died 2026-10-04.
- **Weights:** benchmark on **AC power only** (~1.6 GHz on battery vs 4.0–4.5 GHz on AC
  inflates weights 1.4–1.8×). `scripts/bench_weights.sh` refuses to run off AC and applies
  `BENCH_MUL=1.25`. `scripts/check_weights_freshness.sh` fails when a pallet's `weights.rs`
  predates its `lib.rs`; it needs `fetch-depth: 0` or it never fires.
- Upgrades are applied as a hot `sudo.sudo(System::set_code)` — **never** a regenerated
  spec (`testnet-spec.json` is gitignored and pins genesis). Rollback blob hashes live in
  `docs/operations/CEIBA_OPERATIONS_RUNBOOK.md`.
- **Spec 131 deployed 2027-01-01 18:56:48 UTC (block 1,247,508)** — new
  `Governance::set_proposal_action` (call index 49) so an approved proposal can be
  given an action and executed at all (`execute_proposal` always failed
  `NoActionDefined`, and the runtime-upgrade chain behind it was unreachable from
  extrinsics). `spec_version` 130 → 131, `transaction_version` 6 → 7; no storage
  change. Governance weights re-measured on Ceiba 2027-01-01 (adds
  `set_proposal_action`, drops the `emergency_override_proposal` AMENDMENT after
  its benchmark moved to the `TreasurySpend` worst case). Rollback blob = spec 130
  `94098bfd…58c0`. Record:
  [`SPEC131_GOVERNANCE_SET_PROPOSAL_ACTION.md`](operations/SPEC131_GOVERNANCE_SET_PROPOSAL_ACTION.md).
- **Spec 130 deployed 2026-12-31** (weights + hardening, tx stays 6; rollback blob = spec 129
  `4e65aa3a…81b5`). Record: [`SPEC130_WEIGHTS_HARDENING_UPGRADE.md`](operations/SPEC130_WEIGHTS_HARDENING_UPGRADE.md).
- **Current node image: `belizechain/ceiba-node:ac61adc-spec126-20261111`** — verified at
  parity with the client surface on 2026-11-17 (`check-node-image-parity.sh --remote
  ceiba`: contains `node/9baeede`, embedded `runtime/7bf4a70` @ spec 126). The host pin and
  `scripts/check-node-image-parity.sh` agree, so the spec-124 image below is superseded.
- **Node image rebuilt 2026-10-27** (`01d51bb-spec124-20261027`) to ship the four
  RPC servers (governance/staking/bridge/oracle) that 123's runtime APIs did not
  expose on their own. Built **on Ceiba** from an rsynced source tree, because the
  host has no checkout and no CI job builds this image; the build arg
  `CARGO_FEATURES=testnet-fast-epoch` was passed explicitly and verified in the
  resulting image (`epoch_length 300`) before the pin was changed. Rollback:
  `.env.bak-pre-node-20261027` + `76dea3f-stable2609-20261019`.

  🚨 **A node rollout is not finished at `up -d` — nginx must be reloaded, and the
  runbook already says so.** `nginx/nginx.conf` declares fixed backends as `upstream
  rpc_backend { server ceiba-node:9944; }`, which Docker's embedded DNS resolves **once,
  at worker start**. Recreating `ceiba-node` gives it a new IP (172.20.0.19 this time) and
  nginx keeps proxying to the old one, so `/rpc` and `/ws` return **502 through the edge
  while every container reports healthy** — and `curl` from *inside* nginx still succeeds,
  because the broken resolution is nginx's own cache, not the network. Found 2026-10-27
  about 45 minutes after this rollout, by chance; fixed with
  `docker exec ceiba-nginx nginx -s reload`, then verified spec 124 and 13 bridge chains
  through the public endpoint.

  ⚠️ **This was a procedure failure, not a documentation gap.** `CEIBA_OPERATIONS_RUNBOOK.md`
  line 75 states the rule and lines 231/301/328 include `restart nginx` after every
  `up -d ceiba-node`. The step was skipped. Read the runbook's *Restart And Validate*
  block before any container recreate — including for `kinich`, `pakit`, `nawal`,
  `api-gateway` and `ipfs`, which use the same static-upstream pattern.

  **Durable fix — DONE 2026-11-22 (`infra`).** All seven static upstreams (`rpc`, `ws`,
  `kinich`, `pakit`, `nawal`, `api_gateway`, `ipfs`) are gone. Each backend is now a
  literal `http://host:port` in a variable with `resolver 127.0.0.11 valid=30s ipv6=off`
  declared in both server blocks, which is the treatment `$root_backend` already had.

  Verified with the real `nginx:1.27-alpine` image against fake backends: every route
  still reaches the right port and still strips its prefix (`/api/pakit/health` →
  `pakit:8001` `/health`), and after moving a backend from `172.22.0.2` to `172.22.0.5`
  **with a decoy container holding the old address**, the old config returned 502
  indefinitely while the new one recovered on its own within the 30 s cache window —
  no reload.

  Consequences to know:
  - A recreate now costs at most ~30 s of 502 on that upstream, not "until someone
    reloads". A 502 that persists longer is a real backend failure.
  - nginx no longer needs any backend present at startup, so it boots and serves
    `/health` and the frontends even when a backend is down.
  - A variable `proxy_pass` does not strip the location prefix, so each API location
    removes it with an explicit `rewrite ^/api/<svc>/(.*) /$1 break;`.
  - `infra/deploy/check-nginx-upstreams.sh` fails the build if a named `upstream` or a
    literal-hostname `proxy_pass` returns to the Ceiba config. It is wired into
    `deploy/ci-local.sh` and needs no live stack.
  - The **Oracle edge** (`nginx/oracle-edge.conf`) deliberately keeps its upstream: it
    points at a fixed tailnet address (`100.119.97.38`), not a container name, so a
    recreate cannot invalidate it, and it uses `keepalive 32`, which a variable target
    cannot express.

  **Why the stale image went unnoticed for two days (root-caused 2026-10-27).**
  Three things combined, and only the third is a defect:

  1. A runtime upgrade correctly does *not* need a node image - `set_code` is
     the whole mechanism - so "spec bumped, image unchanged" is legitimate.
  2. Since polkadot-sdk stable2609 the executor is **WASM-only**: `sc-executor`
     exports no `NativeExecutor`, and `--execution` prints *"has no effect
     anymore"*. The binary's embedded runtime (spec 116 at `76dea3f`) is never
     executed on a live chain, so there was no consensus risk and nothing
     logged a warning. The 105→107 note in
     `docs/operations/RUNTIME_UPGRADE_105_TO_107_2026-09-20.md` still justifies
     itself as "native and WASM are out of sync" - that framing is obsolete.
  3. **Nothing linked a runtime bump to a client rebuild.** No CI job builds
     this image (`.github/workflows/deploy.yml` is lint/test/smoke; no
     `docker build`, no registry push), and no script compared the two.

  The trap is that `state_getRuntimeVersion` reports the *chain's* WASM blob,
  not the binary's, so before this rollout it returned `124` on a spec-116
  image. Every ordinary health check passed while all twelve `belizechain_*`
  RPCs returned `-32601`.

  Guarded now by **`scripts/check-node-image-parity.sh`**, which fails when the
  image does not descend from the newest commit touching `node/` (the client
  surface: RPC servers, host functions, service wiring) and warns when it
  predates the newest `runtime/src/lib.rs` spec bump. It fails closed on an
  unknown sha rather than passing, and also gates rollouts through
  `infra/deploy/ceiba-release-readiness.sh` (`run_node_image_parity`). Verified
  both ways: `76dea3f` is rejected, `01d51bb` passes.

  ⚠️ Ancestry alone does **not** prove the image can *run* a given blob: a
  runtime that imports a host function the client never registers does not fail
  with a tidy `-32601` - it fails at WASM instantiation and stops producing
  blocks. `121`→`124` happened to need no client support; that was luck, not
  design. Closed by **`scripts/check-runtime-host-functions.py`**, which parses
  the blob's WASM import section for `env` `ext_*` names and proves each one is
  a literal string in the client binary (`strip` removes symbols, not `.rodata`
  literals). Reach it through
  `check-node-image-parity.sh --tag <tag> --wasm <blob.wasm>`, which extracts
  the binary from the image with `docker create` + `docker cp` and leaves no
  container behind; `--remote ceiba` ships the blob to the host instead. The
  current pairing proves clean: 39 imported host functions, all registered, in
  both the local release binary and the deployed image.

  Two practical notes. Pass the **uncompressed** module
  (`target/release/wbuild/belizechain-runtime/belizechain_runtime.wasm`); the
  `.compact.compressed.wasm` is the zstd-wrapped envelope that actually goes on
  chain (byte-identical to Ceiba's 1,609,157-byte `:code`), so it is the file
  most likely to be reached for and the one the parser must refuse. And set
  `RUNTIME_WASM` when running `ceiba-release-readiness.sh`; without it the gate
  reports the pairing as unproven rather than silently passing.

  What this still does not cover: an inherent or digest the *node* must supply
  fails during block building, not instantiation, so it is only caught by the
  end-to-end rehearsal (`scripts/rehearse-runtime-upgrade.py`, which accepts
  `--rpc` and can therefore be pointed at a throwaway container from the image).
- **Node image rebuilt 2026-10-19** (`76dea3f-stable2609-20261019`) for five new RustSec
  advisories that appeared 2026-10-14: RUSTSEC-2026-0346/-0347/-0348/-0349 (`rustls`
  ≤0.23.45 → **0.23.46**) and RUSTSEC-2026-0363 (`wasmtime` 36.0.16 → **36.0.18**).
  Both are node-level crates, so this needed a node image, **not** a runtime upgrade.
  Verified by booting before deploy: spec 116, `BabeApi_current_epoch` duration **300**,
  `belizechain_getChainInfo` live-state shape; then deployed and observed the live
  **epoch 612 → 613** boundary with duration held at 300 and continuous authoring.
  Rollback: `.env.bak-pre-node-76dea3f-20261019` + the `ff74ee9-stable2609-20261012` image.
  ⚠️ Still open and **not** fixed by this: `hickory-resolver 0.24.4` (GHSA-5j98-2g5x-46v6)
  needs `libp2p-dns 0.45` upstream.

#### P1-08 matching engine — built 2026-10-24, LIVE since spec 119

`pallet-belize-belizex` limit orders went from "written but never matched" to a real
escrowed price-time book. The commit (`78a661c`) is an ancestor of the live spec 124
runtime, so the engine is deployed. Both migration records agree, read 2026-10-27:

| key | live value |
|---|---|
| `BelizeX:__STORAGE_VERSION__:` | **1** (`pallet::storage_version` is `new(1)` in this tree) |
| `twox128(b"belizechain::migration_version")` | **3** (`CURRENT_RUNTIME_VERSION` is `3`) |

So the V2 → V3 belizex book purge is recorded as applied, and the counter that gates
it advances. Checked further, 2026-10-27: **all 18 pallets that declare a storage
version match their code** (`BelizeX` 1/1, `Mesh` 1/1, the other 16 at 0/0), and none
is unwritten. The migration framework is in sync with the live runtime.

⚠️ **A note on how that was almost mis-reported.** The first read of the migration key
returned *absent*, which would have meant `CoordinatedUpgrade` re-runs every pending
step on each upgrade — including a book purge. That was a **bug in the probe**: `twox128`
is *two* `xxhash64` chunks (seeds 0 and 1, 16 bytes), and the script built *four*
(seeds 0–3, 32 bytes), so it queried a 64-byte key that could not exist. The reason it
slipped through a "sanity check" is that the 32-byte `System` blob *begins* with the
correct 16 bytes, so the prefix comparison passed while the concatenated key was wrong.
The lesson is the general one: **a negative storage read proves nothing without a
positive control** — `System.Number` under the same code path is what exposed it.

The catch is **state, not code**: `TradingPairs` and `LiquidityPools` are both empty, so no
limit order can be placed. The read/write paths below have never executed
against live state — they are unit- and benchmark-tested only. Listing one pair and
placing one order is the cheapest way to convert that assumption into evidence.

- Escrow at placement into `OrderEscrowPalletId` (`py/bzord`): bid → quote
  `ceil(amount * price / PRICE_SCALE)`, ask → base `amount`. Refunded on cancel,
  including the partial-fill remainder.
- Matching runs inside `place_limit_order` against the opposite side of `PairOrders`,
  bounded by `T::MaxOrdersPerPair`; fills settle both legs through `AssetLedger`.
  Fill price is the **maker's**, so the taker keeps the improvement.
- Self-trade is skipped, not rejected. `SelfTradeNotAllowed` remains unraised by design.
- Expired makers are purged and refunded lazily during matching.
- Settlement is ordered **plan → settle → apply**, so a rejected ledger leg leaves both
  orders resting with their escrow intact instead of recording a fill that never moved
  funds. The first leg is reversed if the second is rejected.
- Fills round their quote **down**, placement rounds the escrow **up**. Per-slice ceilings
  summed over a whole order can exceed the single ceiling taken at placement, which
  stranded a fractional-price bid permanently after a few fills.
- `STORAGE_VERSION` 0 → 1 with `pallets/belizex/src/migrations.rs` **purging** the book
  (the `OrderEntry` encoding changed, so old bytes cannot be reinterpreted);
  `runtime/src/migrations.rs` `CURRENT_RUNTIME_VERSION` 2 → 3 runs it.
- ✅ `WeightInfo::match_orders` is **measured** (`scripts/bench_weights.sh`, 2026-10-24):
  116.4 µs base + 57.7 µs per order, reads `8 + n`, writes `8 + n`. It measures the
  **fill** shape only, and a walk can consist entirely of expired-order purges, so
  `place_limit_order` charges `match_orders(MaxOrdersPerPair) + cancel_order() ×
  MaxOrdersPerPair` at the **call site** — not inside `weights.rs`, which
  `bench_weights.sh` regenerates wholesale. At `MaxOrdersPerPair = 256` that composes to
  ~25.9 ms, 1.3 % of a 2 s block.
- ⚠️ Time priority is order-id ascending, not a stored timestamp.

#### Benchmark smoke test — 5 failures fixed 2026-10-24

`scripts/bench_smoke.sh` runs the **real release node** (`benchmark pallet --chain dev`),
not the pallet mocks. Five benchmarks were red at `770b2a6` and none was caused by P1-08:
`governance::cast_vote` (conviction bond underfunded — the mock's `ConvictionBondBase` is
`MinimumDeposit`, the runtime's is 10× that), `oracle::verify_merchant` (P1-06 moved the
gate to `TechnicalCouncilMajority`; the benchmark still used `Signed`),
`mesh::submit_mesh_transaction` (P1-07 added sr25519 verification; it sent a dummy
signature), and `belizex::{add_liquidity, execute_trade, remove_liquidity}` (pair `(0,1)` is
DALLA/bBZD — different ledgers, only DALLA was funded; `MockAssetLedger` maps every asset
to `Balances`, which is why the mock never saw it).

**Four were fixed on the first pass and the fifth took a second round**, which is the
useful part of the story. `mesh::submit_mesh_transaction` was changed to sign at benchmark
time with `sp_io::crypto::sr25519_sign`, passed every mock test, and still panicked in the
CLI with `unwrap_failed` inside `sr25519_generate_version_1`. The mock's verifier is
`AcceptAllMeshVerifier`, so nothing in the test suite could observe the failure.

**The `benchmark pallet` CLI has no keystore either.** An earlier revision of this section
said only the mock lacked one. That was written from assumption, not measurement, and it
cost the second round. The fix is to sign once, offline, over the benchmark's exact digest
and **pin the public key and signature as literals**, plus assert the digest so changed
inputs fail loudly. `sp_io::crypto::sr25519_verify` needs no keystore, so
`the_pinned_benchmark_signature_is_valid` can prove the pinned pair against the production
`Sr25519MeshVerifier`.

The belizex fix added `AssetLedger::set_balance`, gated on
`#[cfg(feature = "runtime-benchmarks")]`, implemented in the runtime adapter. Traps:
`sp-core/full_crypto` **cannot** be enabled from a pallet's `runtime-benchmarks` feature
(it propagates into the runtime WASM build and breaks `app_crypto`); `sp_io::crypto::*`
needs a keystore, which neither the mock nor the CLI has; `KeyTypeId` is `[u8; 4]`.
A benchmark with no `where` clause declares zero components, so the CLI legitimately
prints `Lowest values: [], Highest values: []` — that is not a failure. `(overtime)` in
the progress line is only the 5-second progress-timer label, also not a failure.

**Outcome, measured 2026-10-24: `RESULTS: 19 passed, 0 failed`** — the full sweep against
the real release node, after the mesh signature was pinned. Getting there took three
measurements (18/19 → single-benchmark pass → 19/19); the middle failure is the reason the
mock-only version was never enough.

#### A green smoke test does not mean the weights are right

The smoke test proves each benchmark *executes*. It says nothing about whether the recorded
weight still matches what the code does — and on 2026-10-24 `check_weights_freshness.sh`
caught exactly that gap in `mesh`:

- P1-07 added sr25519 verification to `submit_mesh_transaction` and charged **+1 storage
  read** for the sender-key lookup, but **nothing for the signature check** — the most
  expensive operation the extrinsic performs. Committed raw ref_time was 29.08 ms against a
  measured 68.84 ms, and that measurement was taken on a *battery-powered* host, so the true
  AC figure is still well above the committed one. Over-charging wastes block space;
  under-charging is exploitable, so this was the unsafe direction.
- `register_mesh_sender_key` had **no benchmark at all**. That put the pallet at 17
  `WeightInfo` methods against 16 benchmarks, and `bench_weights.sh` requires an exact match
  before it regenerates — so it **skipped mesh entirely**, and the hand-estimated value was
  unrepairable by any number of script runs.

Both are fixed; coverage is now 17/17. **The general rule: adding a `#[pallet::call]`
without adding its benchmark silently locks that pallet out of weight regeneration**, and
nothing surfaces it until the freshness guard fires.

### 4.4 Documentation continuity — IN PROGRESS (opened 2026-10-14)

- ✅ This file created as the single state/doc anchor.
- ✅ Compose-vs-CI guard added to `infra/deploy/check-doc-claims.sh` (**CHECK 6**) — fails
  when a `${VAR:?}` in a compose file is missing from the `env:` block of the CI job that
  runs `docker compose config`. That trap broke `infra` CI on 2026-10-12 and had already
  fired twice before.
- ✅ `belizechain.org` had no `agents/`/`instructions/`/`prompts/` surface; now byte-identical
  to `ui`'s (closest sibling — also Next.js), so the profile is one profile, not eight
  drifting copies.
- ✅ All 8 `copilot-instructions.md` rewritten: volatile values removed, replaced with an
  imperative pointer here. Before this, **6 of 8 repos still named the host retired
  2026-10-07** and two named spec 110 while the chain ran 116.
- ✅ Retired host swept out of current-state docs and code across 7 repos — see §4.4.1.

#### 4.4.1 Host sweep — DONE 2026-10-14 (8 commits, all pushed)

`100.81.45.25` (retired 2026-10-07) removed from live code and current-state docs:

| Repo | Commit | What |
|---|---|---|
| `belizechain` | `b8e2e87` | this file; instructions pointer; `PHASE_STATUS.md` annotated |
| `ui` | `fde1579` | 2 probe routes, 2 pages, e2e + indexer test |
| `infra` | `c16c207` | README, shared/README, `benchmark_tps.ts` |
| `gem` | `7aba977` | 8 sdk examples + 3 scripts + 8 docs + 1 doc comment |
| `kinich-quantum` | `4c503a0` | instructions, readiness doc |
| `nawal-ai` | `281af73` | `run_fl_round.py`, 2 guides |
| `pakit-storage` | `e53f2e5` | instructions, `test_live_chain.py` |
| `belizechain.org` | `fa39728` | instructions pointer; agent surface added |

**Left deliberately** — each is a rationale, not a stale value; rewriting it deletes the
reason: `infra/docker-compose.ceiba.yml:539`, `infra/deploy/lib/host-env.sh:6`, and dated
records (`CHANGELOG.md`, `*_2026-*.md` baselines/drills, frozen `docs/audits/`,
`gem/deployment-*.json`) which were **annotated, not rewritten** — rewriting a dated record
falsifies it. In-repo scripts that run inside the container default to `ws://ceiba-node:9944`
(the in-network name), not the public endpoint.

**Still open:**
- ❗ **`belizechain.org` prints live values on public pages**, so it is the most exposed
  surface for this class of drift — see §4.1.

#### 4.4.2 Agent-surface hardening — DONE 2026-10-14

- ✅ All 8 `instructions/*.instructions.md` now lead with this document in *Sources Of Truth*
  and carry a **Verify Before Asserting** section. `applyTo` attaches these files to every
  code file, so they are the one place an agent is guaranteed to see the pointer — the
  highest-leverage spot, and until now it was empty.
- ✅ All 8 `agents/belizechain.agent.md` state that live state is not memory, and list this
  document first in the Working Method.
- ✅ `belizechain.org` gained the `.github/hooks/` it was missing. All 8 repos now carry the
  same surface: 3 agents, 1 instructions file, 1 prompt, 2 hook files.
- ✅ **The ops guard was broken.** `.github/hooks/belizechain-ops-guard.py` matched `ssh`
  against `100.81.45.25 | 10.0.0.222 | ceiba`. Both IPs have been dead since 2026-10-07, so
  the guard only ever fired on the hostname form. **Proven, not inferred:** piping
  `{"command":"ssh wicked@100.119.97.38"}` returned `permissionDecision: "allow"` before the
  fix and `"ask"` after; a benign `ls` returned `allow` both times. All 7 repos repaired.
  This is drift hiding in the one file nobody re-reads — a safety guard is not re-opened on
  a host migration.
- ❗ **The 2026-10-14 repair above was verified against a payload that never occurs, so the
  guard stayed dead for a second reason until 2026-12-12.** `_extract_command` read
  `toolInput` / `toolArguments` / `parameters`; the real field is **`tool_input`**. The
  repair test piped a top-level `command`, which the old extractor *did* read — so the test
  passed while production always produced `""`, `_is_high_impact` never ran, and **every**
  command returned `allow`, including `sudo docker compose down`. Fixed in all 8 repos;
  tested 8/8 against the captured payload shape (4 high-impact → `ask`, 2 benign → `allow`,
  plus string-form and camelCase shapes). Full detail: `.github/hooks/README.md`.

#### 4.4.2b Conduct enforcement — 2026-12-12

Three hooks now exist in `belizechain/.github/hooks/`, documented in that directory's
`README.md`. They are not belt-and-braces: on 2026-12-12 one defect — a message promising
work with no tool call — recurred three times in an hour **after** the rule had been
written into 18 instruction files. Guidance failed measurably, so enforcement is code.

| Hook | Event | Effect |
|---|---|---|
| `conduct-guard.py` | `Stop` | Blocks the end of a turn when the last `assistant.message` has no `toolRequests` and its prose only announces action. Forces a real tool call. |
| `conduct-rules.py` | `SessionStart` | Injects the six conduct rules into every new conversation. |

Contract facts, read out of the installed extension and **not** from the published docs:
output must be `hookSpecificOutput.decision` for `Stop` and
`hookSpecificOutput.additionalContext` for `SessionStart`; a top-level `decision` is
silently ignored. Config is read at request start. Negative-tested 2026-12-12: 8 real
violation phrasings blocked, 10 legitimate answers allowed.

A machine-wide copy lives at `~/.copilot/hooks/agent-conduct.json` so a repo opened
alone is still covered. Deliberately **not** duplicated into the other 7 repos: one hook
file is expanded once per workspace folder, so 8 copies would mean 8 processes per event.
Its loading is not yet observed in the log — treat "machine-wide copy is live" as
**unverified** until `/tmp/conduct-guard.log` shows a `"cwd": "<user-level>"` line.

**Blocked — needs a decision:**
- ✅ **`ui` and `gem` DO track the agent surface — verified 2026-11-17.** Both report all
  seven files under `git ls-files .github/{agents,hooks,instructions,prompts}`. The only
  entry left in `ui`'s `.git/info/exclude` is `blue-hole-portal/test-results/`, which is
  legitimate; `gem`'s carries no exclusions at all. This entry said the surface existed
  only on one machine until 2026-11-17; that had already been fixed.
- ✅ **`ui/blue-hole-portal/src/app/page.tsx` — the fabricated validator panel is GONE**
  (verified 2026-10-21). It was removed in `ba29bba` ("stop the portal fabricating its
  validator fleet"). The panel now maps over `useStaking()` — i.e. `staking.validators` —
  and every field it cannot read says so: `Not published` for PoUW quality, `Not tracked
  by pallet` for slashes, plus an explicit "No validators registered" empty state. Repo-wide
  grep for `Edge-Validator`, `Zero Drift` and `30334` returns nothing.
  This entry said the panel was still fabricated until 2026-10-21; it had already been fixed.
- ⚠️ `belizechain/scripts/live-pallet-integration-test.js` defaults its treasury key to a
  **committed-looking BIP39 mnemonic** in source (`TREASURY_URI || 'coil apart warrior…'`).
  The stale workspace-root duplicate used the safer `//treasury` dev URI and has been
  deleted. Worth a look even though it is testnet.

---

#### 4.4.3 Docs checker now runs in all 8 repos — DONE 2026-10-14

Only `infra` ran `check-doc-claims.sh`; the other seven had **0** callers, which is how a
host retired on 2026-10-07 survived in six of them unnoticed. It now lives once, at
`belizechain/scripts/doc-claims/` — public, so a sibling can fetch it with no token and
no cross-repo credentials — and all 8 repos run it in CI. `infra`'s copy is now a shim;
its `deploy/lib/host-env.sh` stays, because eight other infra scripts source it.

**The first run failed in all seven fetching repos, and that was a defect in this change.**
The workflow checks the script out at `.doc-claims-src`, a full clone of `belizechain`, and
`md_files()` walked it — reporting belizechain's own workspace-relative links
(`../../../ui/…`, `../../../gem/…`) as dead in whichever repo was calling. Fixed by
excluding `.doc-claims-src` from the walks; proven both ways against a real single-repo
checkout (with the exclusion → PASSED; reverted → the four failures reproduce verbatim).

**Cross-repo links now SKIP rather than FAIL.** `check_dead_links` reports a target that
resolves outside the repo root as `⏭️ SKIP … escapes this checkout`. Before that change any
correct `../../belizechain/…` link failed single-repo CI — which is what allows the
live-state pointer to sit in all 8 instruction files without turning CI red.

### 4.5 Mesh as the training topology — DEPLOYED 2026-10-22

The mesh stopped being a library and became a deployment unit. `ceiba-nawal-mesh` is now
running on the host (container 19 of 19).

| What | State |
|---|---|
| `nawal-mesh` compose service | **running** — `ceiba-nawal-mesh`, healthy, image `nawal:b3f1500-mesh-20261022` |
| `python -m cli mesh` entrypoint | **works** — `cli/__main__.py` added so the container command has no `RuntimeWarning` |
| File-backed signing key | **proven** — `/data/nawal/mesh/ed25519.key`, mode 0600, pubkey identical across a real restart |
| Adapter exchange over HTTP | **works** — `GET /adapters`, `GET /adapters/{id}`, verified on arrival by `fetch_adapter` |
| Peer identity pinning | **works** — `_remember_peer_key` refuses a rebind of an id to a new key |
| Chain-graph producer | **works** — `nawal chain-graph`, reads the two real transfer events |

**Verified against the live chain, not the source tree:** `Balances.Transfer { from, to,
amount }` (`pallet_balances` 33.0.0, runtime index 4) and `Economy.BbzdTransferred { from,
to, amount }` (`pallets/economy/src/lib.rs:529`). `Economy` has **no** `Transfer` event.

**Tests:** 95 pass across the mesh suite; 11 are new adapter tests using real sockets, 10
are new producer tests.

⚠️ **Deployed, and idle by construction.** `NAWAL_MESH_BOOTSTRAP` is empty, so the node has
`peers_count: 0` and serves nobody — a second peer must exist before this does any work.
It is a running endpoint waiting for a peer, not a working mesh. Off-switch:
`docker compose stop nawal-mesh`.

⚠️ **The node does not announce its own isolation at boot.** `discover_peers()` — which is
where the "mesh node {} is isolated" warning lives — is only reached when discovery is
invoked, so a freshly started node logs `Mesh network started` and nothing about being
alone. `GET /health` is the honest signal (`peers_count: 0`, `adapters: true`). Do not read
a quiet log as a connected node.

⚠️ **`/data/nawal/mesh` and `/data/nawal/adapters` must be owned by uid 999** (`nawal` in
the image) — `/data/nawal` itself is `root:root`, so the container cannot create these
subdirectories. Same trap as the other `/data/*` mounts. And because there is no passwd
entry for 999 on the host, `ls -l` shows them as `dnsmasq`; the numeric uid is what counts.

⚠️ **Still true, unchanged:** the chain-graph producer is a CLI snapshot rather than a feed
the training loop pulls, and first contact with a peer is unauthenticated — pinning
protects a known peer id, not the first claim of one.

### 4.6 UI-08 exports — VERIFIED against live metadata 2026-10-22

All **28** chain calls behind the 25 "REAL" dead exports resolve against live runtime
metadata. **None is fabricated, so none should be removed for that reason.** The
wire-vs-build split is a product question, not a correctness one.

Two corrections to `ui/docs/audits/AUDIT-UI-08-WIRING-PLAN.md`, both found by asking the
chain:

- **`registerBelizeID` is not a blocked product decision.** `Identity.register_identity(name)`
  is documented "Register a new identity **for the caller**" — self-service, one parameter.
  The plan called it "build — self-registration is a product decision". It is wireable; the
  service's `(address, data)` signature is what does not match, not the pallet.
- **`unstakeDalla` cannot be an amount-based unstake.** `Staking` has no partial unbond:
  `leave_validators()` takes no amount, is validator-only, and is followed by
  `withdraw_unbonded()`. The service already documents this and ignores its `amount`
  argument — so the `/staking` page's 24-hour unbonding notice describes a chain capability
  that does not exist for delegators.

`reportTrainingContribution` **fails closed** and cannot pollute state: `submit_model_delta`
requires an `ActiveFLTask` whose `task_id` matches and an `encrypted_delta` of ≥16 bytes, so
the shipped placeholder (`taskId=0`, `'0x'`) always errors. It belongs to the Nawal client,
as `nawal-ai/docs/architecture/INTENT.md` already states.

⚠️ **Verifying this needed three corrections to the checker before it was trustworthy** —
`storage` is `{prefix, entries: [...]}`, `calls` is `{ty}` resolving to `def.variant.variants`,
and metadata names are **snake_case** while the polkadot-js surface is camelCase. The first
two runs reported **0/28** and **8 missing**, both entirely false. A scan that reports
"everything is missing" is a broken scan, not a broken system.

**Wiring outcome 2026-10-22:** all 25 dead exports are resolved — **18 wired, 2 deleted, 5
deferred**; see `ui/docs/audits/AUDIT-UI-08-WIRING-PLAN.md` §0.2–§0.6. Findings that belong
here:

- **Two surfaces were reporting actions that never happened.** `/governance`'s create tab
  called `preventDefault()` and then reported *"Proposal submitted! Bonded 100 Ɗ"* — no
  transaction, and `proposeTreasurySpend` charges **no deposit** at all. `/staking` explained
  the unbonding rules but offered no button. Both now call the real extrinsics.
- **`proposeTreasurySpend` emits `TreasurySpendProposed`, not `Proposed`.** The service read
  the wrong event, so the returned proposal id was always `-1`.
- **The SRS fee discount never existed on chain, and is now removed.** `FeeCalculator` was
  implemented and `CommunityFeeCalculatorProvider` was defined, but **nothing consumed the
  trait**, so `calculate_effective_fee` never affected a transfer. Two further breakages
  confirmed it was never live: `FeeExemptionMonthlyLimit = ConstU32<100>` landed as **100
  planck** (not the "100 dBZD" its comment claimed), and the `FeeExemptionApplied` /
  `FeeExemptionLimitReached` events had already been deleted as never emitted, leaving
  `FeeExemptionUsage` provably empty. Deleted from pallet + runtime + UI, with 13 tests
  (the pallet suite went 97 → 84). Verified: `cargo test -p pallet-belize-community` 86 passed, runtime `cargo check` clean.
  **Needs a runtime upgrade + `spec_version` bump to take effect; no storage migration is
  required** (the only removed storage item was empty, and storage keys are per item name).
- **Two `/governance` and `/bns` surfaces were rendering data that could never be true.**
  The council tab hardcoded invented districts and councilors; the primary-handle card could
  never leave `None` because `isPrimary` was hardcoded `false`. Both now read the chain.
- **`/send` now accepts a BNS name.** Resolution happens once at review, the confirm modal
  states the resolved SS58, and the send uses that captured address; an unresolved name is a
  hard error and a recipient edited after review is rejected.
- **`registerBelizeID` was publishing PII to a public map, and the KYC plan never needed it.**
  The service joined 7 fields (name, DOB, nationality, address, district) into
  `Identity.register_identity(name)` — a field the pallet documents as *"Display name (not
  PII-critical but bounded)"*, stored plaintext in the public `Identities` map, and capped at
  `MaxNameLen = ConstU32<64>` so most real Belizean names (measured 78–99 bytes) were rejected
  outright. **The tiered KYC plan is real but unrelated**: `KycLevel` derives purely from
  attestations (L1 = SSN, L2 = + Passport, L3 = + Biometrics), and an `Attestation` stores only
  `blake2_256(salt ++ plaintext)` with the salt deliberately kept off chain. A grep for
  `date_of_birth|nationality|residence|age_verify` across `pallets/` + `runtime/` returns zero
  non-test hits. **The design was always: issuer holds the PII, chain holds a hash.** Fixed to
  send a single display handle; `getDisplayName` returns only the first line so a legacy or
  third-party record cannot surface extra fields. No cleanup needed — the 4 on-chain identities
  at head 226,827 are validator names with no PII, so the bad path never carried citizen data.
- **The live chain is nearly empty of the data several UIs read.** Measured at head 226,827:
  `Oracle.MerchantCategories` 0, `Bns.DomainRegistry` 0, `Bns.PrimaryDomain` 0,
  `Bns.HostedWebsites` 0, `Governance.DistrictRepresentation` 0, `Community.GreenProjects` 5.
  The newly-wired council tab correctly renders six "Vacant" seats.

**Deployed 2026-10-22.** `ui@b08cd28` is live on Ceiba (both images rebuilt there, pins and
verification in §2.3) and the fee-path removal is live as **spec 117** (§2.1). The removal
was confirmed in live metadata after the upgrade, not inferred from the source tree:
`Community` exposes 24 storage items with no `FeeExemptionUsage`, and no `FeeExemption*`
event, error or constant.

⚠️ **`reportTrainingContribution` was deleted, not wired.** Its only real extrinsic
(`staking.submit_model_delta`) requires an active FL task and a ≥16-byte delta, so the
shipped placeholder always failed. It belongs to the Nawal client, which should call
`submitModelDelta` with the full payload — see `nawal-ai/docs/architecture/INTENT.md`.

## 5. Standing traps (durable — these do not go stale)

- **A checker that walks its own checkout reports its own repo's links against the caller.**
  The shared doc-claims workflow checks the script out *inside* the repo it is checking, so
  the checker must exclude that path (`*/.doc-claims-src/*`) from every file walk. Watch for
  this shape whenever a tool is vendored into the tree it inspects.
- **"0 open" is not "clean" unless the scanner is enabled.** Six repos reported zero
  findings for months purely because `code_security` was disabled and the API returned 403.
  Enabling it revealed **307 open alerts**. Check the scanner is on before trusting the
  absence of findings.
- **Never restate a volatile value in a second document.** It will drift. Link here.
- **Verify before asserting.** Unsourced live claims are how two workstreams ended up
  tracked only in chat.
- **A doc that merely mentions a dead host is invisible to `check-doc-claims.sh`** — it
  checks links, compose/env coverage, Node alignment and image pins, not prose IPs. Grep
  for dead hosts by hand after any host retirement.
- **A safety guard is the file nobody re-reads.** `.github/hooks/belizechain-ops-guard.py`
  matched `ssh` against a host retired weeks earlier and so passed the live host straight
  through — a guard that silently stopped guarding. Any host/volatile sweep must include
  `.github/hooks/`, `.git/info/exclude` and `.github/workflows/`, not just prose docs.
- **A guard tested against an invented payload was never tested.** The same ops guard was
  dead a second time because its verification piped a top-level `command` that the real
  payload does not contain — the real key is `tool_input`. Test hooks only with payloads
  captured from `GitHub Copilot Chat Hooks.log`, and re-read the guard whenever the payload
  format is touched.
- **"Enforced" beats "instructed", measurably.** The 2026-12-12 conduct failure recurred
  three times in one hour after 18 instruction files were updated. Rules that must hold are
  implemented as `Stop` / `SessionStart` hooks, not as more prose.
- **An agent surface excluded from version control is not a surface.** `ui` and `gem` hide
  `.github/{agents,instructions,prompts,hooks}` in `.git/info/exclude`, so those files exist
  only on one machine and edits to them never appear in `git status`. Verify a
  customization file is *tracked* before relying on it.
- **A checker that a document can trip is a checker with a false-positive class.**
  `check_dead_links` extracted link targets with a regex that ignored inline code spans, so a
  doc *explaining* link syntax — including this file, describing that very check — was read as
  a dead link to the literal word `path`. Fixed by stripping code spans first. Rule: when a
  doc that documents a tool breaks that tool, fix the tool, not the wording.
- **`shellcheck deploy/*.sh` in CI passes no `--severity`, so an `info`-level finding fails the
  build.** A bare `sed 's/`…`//g'` trips SC2016 (backticks look like command substitution).
  The literal backticks are the point, so the fix is a scoped `# shellcheck disable=SC2016`
  with the reason, not quoting changes.
- **`docker compose config` aborts on the FIRST missing required var**, so one new
  `${VAR:?}` turns a whole CI job red while validating nothing. Now guarded by CHECK 6.
- **A `permissions:` block REPLACES the token defaults** rather than adding to them — list
  every scope a job uses, including `actions: read` if it uploads SARIF.
- **The 46-odd dismissed code-scanning alerts are verified false positives**, not deferred
  work: a PEP 562 lazy module CodeQL cannot follow (27×), pip's **vendored** copies that
  Trivy mis-attributes to the installed package, and test constructs that *are* the
  assertion. Do not "fix" them by contorting the code.
- **A `../` path in `.github/` is one level short.** `copilot-instructions.md` sits in
  `.github/`, so reaching this repo's own `docs/` needs `../docs/` — and reaching a sibling
  needs `../../belizechain/docs/`. Every one of the 8 files got this wrong on 2026-10-14
  because the path was copied from a repo-root README, where `../belizechain/` *is* correct.
  Agents and instructions files sit one level deeper still (`../../../`).
- **A backtick path is not a checked path.** `check-doc-claims.sh` validates markdown-link
  syntax `[x](path)` only, so the 35 inert `` `../../docs/…` `` spans were never verified —
  and were all wrong. They resolve now (checked by hand), but nothing enforces it, so they
  can rot silently. Prefer a real link where a link is what you mean.
- **Cross-repo links cannot be validated in single-repo CI**, and only `infra` runs the
  checker at all (1 workflow of 8 repos). `check_dead_links` now reports a link that
  resolves outside the repo root as `⏭️ SKIP … escapes this checkout` rather than dead —
  a skip, never a pass, so it stays visible. Do not read that skip as "verified".
- **A green check that reads the repo is not a check on the host.** On 2026-11-23 the
  `resolver` fix for the nginx 502s had been committed for weeks, `ci-local.sh`'s upstream
  guard passed, and the host still ran the seven static `upstream` blocks. The guard
  greps `nginx/nginx.conf` in the checkout, so it could only ever confirm the repo agreed
  with itself. Same shape as the doc-claims trap above: *which copy does this tool read?*
  Every check added to this stack must name the copy it inspects.
- **`install`, `mv` and `sed -i` silently no-op on a single-file Docker bind mount.**
  `nginx.conf` is mounted `…/nginx.conf:/etc/nginx/nginx.conf:ro`, which is pinned to the
  inode present at container start; replacing the file creates a new inode and the
  container keeps the old bytes. Measured: host hash `f5b42ff8…`, container hash
  `fc764df5…`, inode unchanged on disk. **Both available checks were blind** — the disk
  hash was correct because the disk *was* correct, and `nginx -t` inside the container
  passed because it validated the stale file. A *directory* mount (`nginx/snippets/`) does
  not have this problem, so a deploy can be half-applied: new snippet, old main config.
  Deploy with `sudo sh -c "cat /tmp/x > /path/x"` then `docker restart`, and compare
  `docker exec <c> sha256sum <path>` against the host. `check-host-drift.sh` now has a
  `BIND-MOUNT COHERENCE` section for exactly this; it previously compared repo-vs-disk
  only. **"The file on disk is correct" is not deployment — what the process reads is.**
- **A trap documented under the wrong heading is not documented.** The bind-mount trap
  above was already written up in `infra/deploy/ORACLE_EDGE_PROXY.md` — correct symptom,
  correct fix, correct `stat -c %i` diagnostic — and it still cost a four-minute API
  outage on 2026-11-23, because the person deploying was working on `resolver` and had no
  reason to open a file about the edge proxy. Placement is part of the fix: the durable
  home is the file an agent always loads (`.github/copilot-instructions.md`), and the
  durable enforcement is a machine check (`check-host-drift.sh`), not prose. When the same
  mistake survives being written down, the answer is relocation plus automation, not more
  emphasis.
- **A config that must be regenerated exists in two files, and the one you edited is not
  the one that runs.** `/etc/default/grub` declares intent; `/boot/grub/grub.cfg` is what
  GRUB executes, and only `update-grub` connects them. Editing the first and stopping
  leaves the next boot identical — a change that looks applied everywhere a human checks.
  Same shape as the two traps above: *which copy does the process read?* A check must
  assert the generated artifact, not just the source. `check-host-drift.sh`'s `BOOT
  CONFIG` section does, and was proven both ways: a host value differing from
  `infra/deploy/host-grub.conf` fails, **and** so does a host that matches the
  declaration while `grub.cfg` is stale.
