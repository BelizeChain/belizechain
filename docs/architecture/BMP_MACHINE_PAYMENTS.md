# BMP — BelizeChain Machine Payments

Status: **BUILT, NOT DEPLOYED** (verified 2026-12-03). The gateway, schema, proof
verifier, dispute triage and the runtime change it needed all exist and pass 131
gateway tests plus 185 governance and 57 economy pallet tests. What is **not** done:
no Ceiba compose service, no operator runbook, and no invoice has ever been paid on
the live chain. Do not describe this as a working payment system until that last one
has happened.

Implementation: `infra/bmp-gateway/` + `infra/sql/bmp.sql`. Runtime change: the
two-seat monetary authority in §13.9 (`pallets/governance`, calls 47/48) and
`MonetaryOrigin` on `pallets/economy`. §14 records what shipped against what this
document specified.

Scope: a machine-to-machine payment protocol that lets AI agents, services, and other
chains pay BelizeChain services in **bBZD** for metered work, with on-chain settlement
and off-chain enforcement.

---

## 1. Why this document exists

Measured 2026-12-02:

```
last 20 blocks: 20 extrinsics, 0 signed
```

The chain produces blocks and carries **no user transactions**. Twenty pallets are
built and economically idle. The services produce value (inference, quantum jobs,
storage) and have **no way to charge for it**.

A grep for `Machine Payments Protocol`, `MPP`, `x402`, `micropayment`, `nanopayment`,
`payment channel`, `streaming payment` across all eight repos returns **zero real
matches**. `nawal-ai` contains no billing, metering, invoicing, escrow, or prepaid
concept — its 11 HTTP routes are health, status, and FL-round reads, gated by an API
key that grants access but charges nothing.

BMP closes that gap **using only what the runtime already has**.

---

## 2. Verified foundation

Everything in this table was read from source on 2026-12-02, not assumed.

| Fact | Evidence |
|---|---|
| bBZD has its own ledger, **not** `pallet_balances` | `pallets/economy/src/lib.rs:325` — `BBZDBalances: StorageMap<AccountId, u128>` |
| Transfer extrinsic | `pallets/economy/src/lib.rs:1006` — `transfer_bbzd(origin, to, amount)`, call_index 8 |
| **No memo / invoice field on the transfer** | signature above takes only `to` + `amount` |
| Transfer event carries no correlation id | `economy/src/lib.rs:542` — `BbzdTransferred { from, to, amount }` |
| **KYC level 1 required on BOTH parties** | `economy/src/lib.rs:1022` (from), `:1026` (to) |
| Travel rule: KYC level 2 on sender above threshold | `economy/src/lib.rs:1031-1034` |
| Sanctions check on both parties | `economy/src/lib.rs:1016-1020` |
| Compliance hook fires on every transfer | `economy/src/lib.rs:1054` — `report_transaction` |
| `Utility` pallet present and configured | `runtime/src/lib.rs:1496` (config), index **14** at `:2511` |
| `Multisig` / `Proxy` present | `runtime/src/lib.rs:2512-2513`, indices **15** / **16** |
| `Economy` pallet index | `runtime/src/lib.rs:2516` — **20** |
| Call filter is **contracts-only**, not a base filter | `runtime/src/lib.rs:1382` — `type CallFilter = ContractCallFilter`, used by `pallet_contracts` |
| Second bBZD movement path exists (DEX) | `runtime/src/lib.rs:3078` — `BelizeXAssetLedger` mutates `BBZDBalances` directly, sanctions-checked, **bypasses `transfer_bbzd`** |

Two of these are load-bearing:

1. **There is no memo field**, so a payment cannot be tied to an invoice on-chain today.
2. **The receiver must be KYC level 1**, which constrains who can be paid (see §10).

---

## 3. The design: settle by batch, correlate by remark

The naive approach — add `memo: [u8;32]` to `transfer_bbzd` — needs a runtime upgrade and
a spec bump for a field the chain does not need to interpret. Avoid it.

Instead, the payer submits **one atomic extrinsic containing two calls**:

```
Utility.batch([
    Economy.transfer_bbzd { to: <treasury>, amount: <invoice.amount> },
    System.remark { remark: <invoice.id, 32 bytes> },
])
```

Why this is correct:

- **Atomic.** `Utility.batch` dispatches all-or-nothing. You cannot get a payment with
  no remark, or a remark with no payment.
- **Zero runtime change.** `Utility` (14), `System` (0) and `Economy` (20) are all
  already wired. No pallet, no migration, no spec bump, no storage layout change.
- **Unambiguous.** The remark binds the payment to exactly one invoice, so two clients
  paying the same amount in the same block cannot be confused.
- **Auditable.** The invoice id is in the block's extrinsics forever. Anyone can
  reconstruct the payment history from chain data alone.

The payer pays DALLA for the transaction fee and bBZD for the invoice. That is intended:
fees are the chain's revenue, and bBZD is the service's.

> **Build-time check.** Recent Polkadot SDK versions deprecate `System.remark` in favour
> of `System.remark_with_event`. Both satisfy this design — the verifier only needs the
> payload bytes — but the call *name* must match whichever variant the pinned SDK exposes.
> Resolve it from metadata (§3.1) rather than assuming, and accept either name.

### 3.1 Resolve calls from metadata, never hardcode indices

Pallet and call indices change between runtime upgrades. The verifier must resolve
`("Economy", "transfer_bbzd")` and `("System", "remark")` from chain metadata at
startup, assert they exist, and **fail closed** if either is missing.

The indices above (`20`, `8`, `14`, `0`) are reference only, valid at spec 128. Do not
ship code that depends on them.

### 3.2 Alternative rejected: one fresh deposit address per invoice

Deriving a new account per invoice would remove the need for a remark entirely. It is
rejected because **`transfer_bbzd` requires the receiver to be KYC level 1**
(`economy/src/lib.rs:1026`), and a freshly derived account has no KYC. It would need a
pre-registered pool of indefinite size. The remark approach has no such problem.

---

## 4. Wire protocol

Versioned, self-describing, and transport-agnostic. `402` is HTTP's existing,
underused "Payment Required" — no new status code, no new header namespace collision.

### 4.1 Unpaid request → invoice

```
GET /api/v1/inference HTTP/1.1

HTTP/1.1 402 Payment Required
X-BMP-Version: 1
X-BMP-Invoice: <base64url(invoice JSON)>
```

```json
{
  "v": 1,
  "id": "9f2c...e1",                 // 32 bytes hex, single-use
  "asset": "bBZD",
  "amount": "2500000000000",         // base units
  "payee": "r1...",                  // treasury SS58
  "expires_at": 1764892800,          // unix seconds
  "resource": "nawal.inference:1k_out_tokens",
  "settle": { "method": "batch", "pallet": "Economy", "call": "transfer_bbzd" }
}
```

`settle` tells the client *how* to pay. A client that cannot build a batch cannot pay,
and says so up front instead of failing at verification.

### 4.2 Paid request → proof

```
POST /api/v1/inference HTTP/1.1
X-BMP-Proof: <base64url(proof JSON)>
```

```json
{ "v": 1, "block": 820412, "extrinsic": 3, "from": "r1..." }
```

The client does **not** send the amount or the invoice id — the server already knows
them, and trusting client-supplied amounts is how payment bugs happen.

### 4.3 Verification algorithm

In order. Any failure → `402` with a new invoice and a machine-readable reason.

1. Decode `proof`. Reject unknown `v`.
2. Fetch block `proof.block`. **Require it to be finalized** (`chain_getFinalizedHead`
   is at or past it) — an unfinalized block can be reorged out.
3. Decode extrinsic `proof.extrinsic` using metadata. Require it to be
   `Utility.batch` with exactly **two** inner calls in this order:
   - `Economy.transfer_bbzd { to, amount }`
   - `System.remark { remark }`
4. Require `remark == invoice.id` (exactly 32 bytes).
5. Require `to == treasury` and `amount == invoice.amount`.
6. Require the extrinsic signer `== proof.from`.
7. Require block timestamp `<= invoice.expires_at`.
8. Require `invoice.id` not already consumed (see §6).
9. Mark consumed, then serve.

Steps 3–7 are pure functions of (block, invoice). They are deterministic and
replayable, which is what makes the failure modes in §6 bounded.

---

## 5. Pricing

**All figures below are PLACEHOLDERS.** The owner must set real numbers; nothing here
should be quoted as a decision.

bBZD is pegged 1:1 to the Belize Dollar, so **prices are denominated directly in the
unit of account — no oracle is required**. A chain pricing services in a volatile token
must hedge; BelizeChain does not. That is a structural advantage worth stating in
marketing, and it is free.

**Decided 2026-12-02: the reference price is bBZD**, because it is stable and needs no
oracle. That is not the whole story — pricing only in bBZD means BMP creates almost no
demand for DALLA. See §13.2 for the DALLA-side mechanisms that fix this without giving up
stable pricing.

| Service | Unit | Placeholder | Notes |
|---|---|---|---|
| Nawal inference | 1k output tokens | BZD 0.01 | tier by model size |
| Nawal FL round participation | per round | BZD 0.00 | free — it earns PoUW instead |
| Kinich (simulator) | per job | BZD 0.02 | CPU cost is near zero |
| Kinich (cloud backend) | per job | cost + margin | pass-through, must not lose money |
| Pakit storage | GB-month | BZD 0.05 | |
| Pakit egress | GB | BZD 0.02 | |
| StorageProof anchor | per proof | BZD 0.01 | |

Two rules:

- **Never price below marginal cost on a pass-through.** Kinich cloud jobs must be
  `upstream_cost + margin`, read at request time, not a stale constant.
- **Publish prices in the service manifest** (§9), not only in code.

Confirm the bBZD decimal count from chain metadata before computing any of these; the
runtime exposes it, and a wrong exponent is a 10^12 pricing error.

---

## 6. Replay protection and failure modes

### 6.1 On-chain

- The extrinsic carries the account nonce, so the *transaction* cannot be replayed.
- `Utility.batch` is atomic, so a proof either fully validates or does not exist.

### 6.2 Off-chain

Invoice ids are single-use. The verifier keeps a consumed set keyed
`bmp:consumed:<invoice.id>` with a TTL past `expires_at`, in the Redis instance already
running on Ceiba.

### 6.3 The property that matters

**A payer cannot be charged twice. A payer can only be served twice.**

This asymmetry is deliberate and it is what makes the design safe under failure:

- Verification is deterministic from chain data. If the verifier loses its consumed
  set entirely, the worst outcome is that one invoice is honoured a second time.
- The charge already happened on-chain exactly once. Losing state cannot create a
  second charge.
- So the failure mode is **revenue leakage on restart**, not customer harm.

That is the right direction to fail. State it in the code so nobody "fixes" it by
making verification non-deterministic.

### 6.4 Rejected invoice is not a free invoice

If a client pays against an invoice and verification fails for a reason outside the
client's control (e.g. the service is down), the payment is still on-chain. The client
must be able to present the same proof later within `expires_at`, and the operator must
have a refund path. **Refunds are manual in v1** and must be documented as such — there
is no on-chain refund extrinsic for bBZD. Do not ship a paid service without a written
refund procedure.
### 6.5 Refund and dispute — decided design

Approved 2026-12-02. Refunds are manual at the money layer (no on-chain bBZD refund
extrinsic exists), but the **decision** is automated with Nawal as first-line adjudicator.

```
dispute filed
  → Nawal classifies: not-delivered | quality | duplicate | timeout
  → confidence >= threshold AND amount <= AUTO_CAP  → auto-refund
  → otherwise → human queue, with Nawal's recommendation attached
  → ruling adjusts the losing party's SRS honesty score
```

Guardrails, all mandatory:

1. **AI never dispenses money unreviewed above a small cap.** Suggested `AUTO_CAP` is
   BZD 25 per dispute with a hard daily ceiling across all disputes. An adjudicator that
   can drain a treasury is a liability, not a feature.
2. **Every ruling is recorded** — outcome, model version, confidence, whether a human
   overrode it. Without this you cannot audit your own adjudicator, and you cannot show
   an external regulator how decisions were made.
3. **Escalation is the default.** Auto-refund only fires on high confidence *and* low
   value. Everything else waits for a human, which means the queue must be staffed.

The ruling must feed `pallet_community`'s honesty score
(`community/src/lib.rs:2000` — `calculate_honesty_score`). That is what turns SRS from a
badge into a consequence, and it is why the dispute path and the reputation system should
land together rather than separately.

**Not yet possible:** there is no `Dispute` storage item anywhere. `pallet_justice`
exposes only `add_mediator` / `remove_mediator` (`justice/src/lib.rs:661`, `:676`). So the
dispute *object* — states, evidence, ruling, remedy — has to be built. Until it is, v1
triage runs against a support queue, not a chain object.
---

## 7. Rollout order

Ordered by (live today) × (countable unit) × (flagship value).

| Phase | Service | Why here |
|---|---|---|
| 1 | **Nawal inference** | flagship; the 3090 makes it real; clean unit (tokens) |
| 2 | **Pakit storage** | already live; storage proofs already anchor; clean unit (GB-month) |
| 3 | **Kinich jobs** | lifecycle already on-chain via `Quantum.submit_quantum_job`; volume is low today |
| 4 | Government APIs | needs legal sign-off; do last |

### 7.1 Implementation shape

A **sidecar** `bmp-gateway` on the Ceiba network, exposing `POST /verify`:

- one implementation, not three
- one price table — changing a price is one deploy, not three
- one consumed-invoice ledger
- services stay ignorant of Substrate details

Trade-off, stated honestly: +1 container, +1 network hop per paid request (~1 ms,
irrelevant next to multi-second inference), and a new single point of failure.

Mitigation: services cache verified invoice ids locally for 60 s, and **fail closed only
on paid routes**. Free routes (`/health`, `/metrics`) never touch the gateway, so a
gateway outage cannot take a service fully down.

The lighter alternative — a ~250-line module vendored into each of `nawal-ai`,
`pakit-storage`, `kinich-quantum` — avoids the container but triples the price table and
lets the implementations drift.

**Decided 2026-12-02: sidecar.** The deciding reason is not code volume, it is
correctness: payment verification must have **exactly one implementation**. Three
vendored copies are three chances that one accepts a forged proof, and drift between them
is silent — whereas a container that is down returns `402` loudly on the routes that
matter. Because the gateway is stateless apart from the Redis consumed-ledger, it can run
as two replicas behind nginx later without redesign.

---

## 8. What we deliberately do NOT do

- **No new pallet.** Twenty is already more audit surface than one maintainer can carry.
- **No runtime upgrade.** The design needs none. Any proposal that needs one must
  justify why batch+remark is insufficient.
- **No streaming or escrow in v1.** Per-invoice batch settlement is correct for
  request/response work. Sustained compute (a 30-minute training run) is the one case
  that genuinely needs a channel — see §11, and only after volume proves it.
- **No token.** bBZD is the unit of account. A payment token would add a second asset
  and a second set of compliance obligations for no benefit.

---

## 9. Service discovery via BNS

`pallet_bns` already resolves `.bz` names. Each service publishes:

```
https://nawal.bz/.well-known/bmp
```

```json
{
  "v": 1,
  "service": "nawal",
  "resources": [
    { "id": "inference", "unit": "1k_out_tokens", "price": "10000000000", "asset": "bBZD" }
  ],
  "payee": "r1...",
  "endpoints": { "infer": "/api/v1/inference" }
}
```

This is what makes the ecosystem **machine-discoverable**: an agent resolves a name,
reads a price, and pays — with no human in the loop and no API key negotiation. It uses
BNS and HTTP, both of which already exist.

It is also a differentiator that is hard to copy, because it is only coherent if the
chain behind it has a native fiat-pegged stablecoin. A chain pricing in a volatile token
cannot publish a stable manifest.

---

## 10. Hard constraints — read before promising revenue

### 10.1 KYC is required on both sides of every bBZD transfer

`economy/src/lib.rs:1022` and `:1026` require **KYC level 1 on sender and receiver**, and
`:1031` requires level 2 on the sender above the travel-rule threshold.

Consequences:

- Every service treasury account must be KYC-approved before it can be paid. One-time
  ops step, not code.
- **A foreign customer cannot buy inference without BelizeID KYC.** This is correct for
  a sovereign financial system and fatal for selling compute internationally.

There is no technical fix that preserves the compliance guarantee. **Decided 2026-12-02:**
external access goes through a KYC'd reseller issuing non-transferable service credits, so
foreign money never enters the bBZD float. Full design in §13.3. The constraint stands
regardless — it is a commercial choice, not something code can remove.

### 10.2 Autonomous agents need an identity, and the chain already provides one

An agent must act as a KYC'd account. `pallet_proxy` (index 16) solves this without new
code: a KYC'd user grants an agent account proxy rights scoped to the `Economy` pallet,
optionally with a delay. The agent then spends the user's bBZD within that scope, and the
KYC check evaluates the *real* account — which is the user.

`pallet_multisig` (index 15) covers the organisational case (treasury requiring 2-of-3).

So machine identity is a **policy and tooling gap, not a pallet gap**.

### 10.3 The DEX can move bBZD without `transfer_bbzd`

`runtime/src/lib.rs:3078` — `BelizeXAssetLedger` mutates `BBZDBalances` directly. It
re-checks sanctions but relies on the DEX having checked KYC on entry. If bBZD ever
becomes payable through a DEX path without KYC, the compliance model in §10.1 is
bypassed. **Any future bBZD settlement path must be audited against this.**

---

## 11. Innovation backlog

Ranked by how much it strengthens the "AI blockchain" claim. None are v1.

1. **Proof-of-Inference.** Today Nawal cannot prove it ran the model it claims. Bind
   (model hash, input hash, output hash, sampler seed) into a signed receipt and anchor
   periodic Merkle roots — `pallet_storage_proof` already does exactly this shape for
   storage. Without this, "verifiable AI on chain" is marketing. **Highest value item on
   this list.**
2. **Service reputation.** `pallet_oracle` already verifies merchants
   (`oracle/src/lib.rs:643` — `verify_merchant`, plus `get_merchant_category` at `:1543`).
   Extend the same shape to machine services: uptime, dispute rate, latency. Reputation
   must feed pricing, or it is decoration.
3. **Dispute path.** There is no dispute mechanism today. `pallet_justice` exposes only
   `add_mediator` / `remove_mediator` (`justice/src/lib.rs:661`, `:676`) — mediator
   registration and nothing else. There is no file-dispute call, no resolution call, no
   ruling storage. This is a **build**, not a wire-up, and §6.4's refund procedure is
   therefore the only remedy that exists. Do not describe Justice as covering disputes
   until it has a lifecycle.
4. **Streaming payments** for sustained compute. The only item here that may justify a
   new pallet, and only after volume proves per-invoice is too coarse.
5. **Cross-chain payment.** `pallet_interoperability` has bridges with ML-DSA-87
   verification. A foreign chain paying bBZD for inference is the most compelling demo
   this ecosystem could produce — and also the largest surface. Last.

---

## 12. Decisions (approved 2026-12-02)

| # | Decision | Status |
|---|---|---|
| 1 | Pricing **methodology** approved. Exact numbers to be set from measured cost once there is traffic to measure. | ✅ decided |
| 2 | External access via **non-transferable service credits** and a KYC'd reseller. See §13.2. | ✅ decided |
| 3 | Add a **Central Bank seat**; FSC + Central Bank jointly hold it and delegate operationally. See §13.3. | ✅ decided |
| 4 | **`bmp-gateway` sidecar** — single verification implementation. See §7.1. | ✅ decided |
| 5 | Refund manual at the money layer; **Nawal triages, human escalates.** See §6.5. | ✅ decided |
| 6 | **Streaming payments deferred.** No new pallet until volume proves per-invoice is too coarse. | ✅ decided |
| 7 | **Cross-chain payment deferred.** Do not conflate with the upcoming bridge test — that is a connectivity/permission test, not a commerce feature. | ✅ decided |

Still open (build-time, not blocking):

- Treasury account identities per service, and who gets them KYC-approved (§10.1).
- `AUTO_CAP` value for auto-refunds (§6.5 suggests BZD 25).
- Real price table (§5 placeholders stand until cost is measured).

**Sequencing note.** `Proof-of-Inference` (§11.1) is not part of v1, but it is the item
that makes "verifiable AI" true rather than claimed. Start it immediately after v1 ships.

---

## 13. Economic model — bBZD vs DALLA

This section exists because pricing a service in the wrong asset is a mistake that is
expensive to reverse. Everything below was read from source on 2026-12-02.

### 13.1 The two assets are not interchangeable

| | **DALLA** | **bBZD** |
|---|---|---|
| What it is | Native network token | Sovereign digital BZD |
| Supply | Capped at 501 billion (`runtime/src/lib.rs:1547` — `MaxDallaSupply`, 12 dp) | No cap; bounded by reserves |
| Inflation | **5% initial, −0.1%/yr, floor 1%** (`economy/src/lib.rs:1201`) | **None** |
| Backing | None — market value | 1:1 BZD reserves, enforced on-chain |
| Ledger | `pallet_balances` | `BBZDBalances` (`economy/src/lib.rs:325`) |
| Pays gas | **Yes** — all fees | No |
| PoUW / staking rewards | Yes | No |
| Burnable | Yes (`burn_dalla`, `governance_burn`) | Via redemption only |

**The mental model that makes decisions obvious:** bBZD is the *money*; DALLA is the
*equity*. You do not pay for a service with equity. So selling services in bBZD is
correct — you are selling a service, not raising capital.

That also answers "is bBZD good for the economy?" — **yes, and it is structurally
non-inflationary.** A currency board cannot dilute: `mint_bbzd` refuses to run unless
`new_supply <= current_reserves` (`economy/src/lib.rs:620-628`), and `on_initialize`
**halts minting entirely** if supply ever exceeds reserves (`:372-382`, `:423-428`). Every
bBZD in existence is a claim on a real Belize dollar held by the Central Bank.

DALLA is the opposite: it *is* inflationary by design, and it is the asset whose
behaviour has to be actively managed.

### 13.2 Why MPP does not, by itself, help DALLA — and what to do about it

This is the uncomfortable finding.

**MPP moves existing bBZD; it never mints.** So BMP is **reserve-neutral** — good, it
means payment volume cannot outrun your USD/BZD reserves. But it also means:

> A wildly successful BMP creates **almost no demand for DALLA**.

Gas on this chain is cheap, and gas is the only thing that structurally requires DALLA.
Services priced in bBZD means every customer needs bBZD and a trivial amount of DALLA.
That is not a demand driver — it is an afterthought.

If DALLA is meant to be worth something, BMP must create a reason to hold it. Three
mechanisms, all buildable with extrinsics that already exist:

1. **DALLA discount on service pricing.** Price in bBZD, give ~10% off for paying in
   DALLA at an oracle rate. Pure gateway logic, no chain change. Creates real demand
   without exposing the treasury to volatility, because bBZD remains the reference price.
2. **Revenue-funded buy-and-burn.** Route a fixed share of bBZD revenue through the
   BelizeX `DALLA/BBZD` pair and burn the DALLA (`burn_dalla` exists). Deflationary, and
   it converts commercial success into token scarcity. **Caveat: this needs DEX
   liquidity, and the DEX currently has none.** Start small; do not announce a burn
   programme you cannot execute.
3. **Stake DALLA for a credit tier.** Locking DALLA to unlock cheaper service or higher
   throughput gives it a job beyond gas.

Recommended combination for v1: **(1) only.** It is gateway-level, reversible, and needs
no liquidity. Add (2) once there is measurable revenue, and (3) once there are customers
who would actually lock capital.

### 13.3 External access without letting foreign capital into the economy

Approved 2026-12-02. The requirement is revenue from outside Belize **without** foreign
money bidding up Belizean assets.

**Design: external buyers never hold bBZD. They buy non-transferable service credits.**

```
External buyer → pays reseller (fiat or crypto)
               → reseller holds KYC and buys bBZD
               → buyer receives CREDITS
Credits: spendable on inference / storage / jobs
         NOT transferable · NOT redeemable · expire · cannot be held or speculated on
```

Why this satisfies "Belize is for Belizeans":

- **No whale can accumulate bBZD** — external money never enters the bBZD float.
- **No gentrification vector** — nobody is bidding up local assets with foreign capital.
- **No capital flight** — credits cannot be converted back out.
- **Revenue still arrives** — the reseller converts to bBZD and pays the treasury onshore.

A plain KYC'd reseller *without* credits is weaker: they accumulate bBZD, which they can
hold, trade on BelizeX, or dump. Credits remove that option.

Existing levers this composes with:

| Lever | Where | Use |
|---|---|---|
| KYC levels 1–4 | `identity/src/lib.rs:174` | domestic KYC-1+; external only via reseller |
| `ParticipationTier` | `governance/src/lib.rs:305` | Observer / Contributor / Validator gating |
| Travel rule (KYC-2 on sender) | `economy/src/lib.rs:1031` | per-transfer cap |
| `AuthorizedMinters` | `economy/src/lib.rs` | reseller credit issuance gated here |
| Reseller quotas | **new** | monthly ceiling per jurisdiction |

**Threshold warning.** `TravelRuleThreshold = ConstU128<{ 100 * DOLLARS }>`
(`runtime/src/lib.rs:1938`) — **BZD 100**. Any bBZD transfer at or above BZD 100 already
demands KYC level 2 on the sender. A BZD 200 prepaid top-up therefore needs KYC-2, not
KYC-1. The reseller entity should hold **KYC-3 (Government tier)**, not KYC-2. Confirm
this is intended before onboarding anyone.

### 13.4 Central Bank seat and delegation

Approved 2026-12-02: add a Central Bank seat, held jointly with FSC, with operational
delegation.

**Current state:** the Foundation board has 7 roles (`governance/src/lib.rs:602`), one of
which is `FSCRepresentative` (max 1). Role caps are enforced — `current_count <
role.max_count()` at `:4313`. There is **no** Central Bank role. Central Bank authority
exists today only as `AuthorizedMinters: AccountId → bool` in the economy pallet — a flag,
not a seat with a term.

**Adding the seat** is a runtime change, and specifically:

1. Append `CentralBankGovernor` to `BoardRole` (`:602`). **Appending keeps existing
   encoded values valid** — do not insert it mid-enum.
2. Add its cap to `max_count()` (`:712`).
3. Update the role→index match at `:4302` and the privileges match at `:4411`.
4. Runtime upgrade + spec bump. No storage migration required.

**Delegation already works, with no new code.** `CouncilMembers::<T>::get(&account)`
(`:4388`) looks the seat up **by account**, and `pallet_proxy` (index 16) dispatches an
inner call with the **real** account as origin. So:

```
FSC account holds the seat
  → FSC registers an employee as a Proxy, scoped to the Governance pallet
  → employee signs proxy.proxy(real: FSC, call: <governance action>)
  → governance sees the FSC account, which holds the seat
```

`proxy_announced` additionally gives delayed execution, if the seat should be able to
review before an action lands. `pallet_multisig` (index 15) covers the case where FSC and
Central Bank must *both* approve rather than one delegating to the other — which is what
"held jointly" actually requires.

**Settled 2026-12-03: two seats that must co-sign.** The ambiguity above was resolved in
favour of the safer reading, and it is not built on Multisig — Multisig dispatches as
`RawOrigin::Signed(multisig_account)`, so the monetary authority would have been a fresh
account nobody appointed rather than the two office-holders. Instead
`BoardRole::CentralBankGovernor` (index 7) holds the Central Bank seat, and
`propose_monetary_authority` / `approve_monetary_authority` (call indexes 47 and 48)
require the proposal from one monetary seat and the approval from the *other*.
`MonetaryAuthorityOrigin` then gates `update_reserves` and `set_minter_authorization` on
the resulting account. Root cannot propose or approve — `ensure_signed` is used on both
calls, and a test asserts it.

---

## 14. What shipped, measured 2026-12-03

Verified by running, not by reading:

| Gate | Result |
|---|---|
| `cargo test -p pallet-belize-governance --lib` | 185 passed |
| `cargo test -p pallet-belize-economy --lib` | 57 passed |
| `SKIP_WASM_BUILD=1 cargo check -p belizechain-runtime` | clean |
| `bmp-gateway` `npm run typecheck` | clean |
| `bmp-gateway` `npm test` (with Postgres) | 131 passed, 0 skipped |
| `sql/bmp.sql` applied twice to Postgres 15 | idempotent |
| `docker build` + `/health` with no DB and no chain | 200, container `healthy` |
| Unpaid request | 402 + invoice; works while the chain is down |
| Proof attempt while the chain is down | 503 `chain_unavailable` |

Section by section:

- **§4 protocol** — built. 402 challenge, `X-BMP-Invoice`, `X-BMP-Proof`, `X-BMP-Credit`.
- **§5 credits** — built. Issue/spend/balance, FIFO by expiry, funding-proof uniqueness.
- **§6 disputes** — built. Triage with per-dispute and daily caps; only `not_delivered`
  and `duplicate` are auto-refundable; every ruling stores model version and confidence.
- **§13.9 Central Bank seat** — built (see the note above).
- **Deployment** — **not** built: no compose service, no runbook, no live settlement.

Two deviations from the spec, both deliberate:

1. **The DALLA rate is configured, not read from the oracle.** `pallet_oracle`'s
   `Currency` enum is BZD/USD/EUR/CAD/MXN — there is no DALLA pair to read. bBZD is
   therefore the default settlement asset, and settling in DALLA requires an operator-set
   `BMP_DALLA_PER_BBZD_E6` that does not move on its own.
2. **`pallet_justice` is not used for disputes.** It exposes only `add_mediator` and
   `remove_mediator`; there is no dispute object to attach a case to. Disputes live in
   `bmp_dispute` and are resolved by triage plus a human queue.

---

## Appendix A — What "MPP" is not

There is no standard called "Machine Payments Protocol" that this implements, and this
document should not imply otherwise. BMP borrows the `402`-challenge pattern popularised
by x402 and the invoice/settle split used by payment processors. It is a BelizeChain
design, not an implementation of someone else's specification.

If interoperability with an external standard later matters, the `settle` field in §4.1
is the extension point — a client can advertise a different settlement method without a
protocol version bump.
