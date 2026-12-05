# Finality stall, 2026-12-05 — promoting reef to a second authority

**Severity:** no finality for ~73 minutes (11:51–13:03 UTC). Block production degraded but
never fully stopped. No funds moved, no chain data lost, no re-genesis.

**Outcome:** rolled back. Chain is `Jade`, spec 129, single authority on Ceiba, finality
lag 2, 0 firing alerts, 12/12 scrape targets up. Reef is a synced full node (`Role: FULL`).

## What we set out to do

Promote the Oracle Always Free AMD micro `reef` from full node to the second authority, so
GRANDPA would go from 1-of-1 to 2-of-2. The preparation all worked:

| Step | Result |
|---|---|
| Fund validator `r1Tf3Qc…` with 1,100 DALLA from the issuer | ✅ |
| `identity.registerIdentity` (id 6) | ✅ |
| `identity.issueSsn` + `identity.issuePassport` → KYC L2 | ✅ |
| `author_rotateKeys` on reef | ✅ |
| `session.setKeys` with a proof of possession | ✅ |
| `staking.joinValidators` (1,000 DALLA) | ✅ |
| Authority set rotated at block ~855,043, epoch 2860 | ✅ 2 BABE / 2 GRANDPA, weight 1 each |

The failure was not in the promotion mechanics. It was in the choice of hardware.

## Timeline (UTC)

| Time | Event |
|---|---|
| 11:44:56 | Boundary enacts the 2-authority set. Reef appears as BABE/GRANDPA authority. |
| 11:51 | Finality reaches 855,076, then stops. Best keeps advancing. |
| 11:57 | Reef restarted now that it is synced. Finality jumps to 855,122, then stalls again at 855,131. |
| 12:03 | Both nodes sit at GRANDPA **round 84** with **frozen** vote counters. |
| 12:04 | `session.purgeKeys()` submitted for reef. |
| 12:15 | Boundary recomputes the queue: `queued = [ceiba]` (reef filtered for having no `NextKeys`). |
| 12:46 | Boundary enacts `session.validators = [ceiba]`. **Finality still frozen** — the GRANDPA voter did not reinitialise. |
| ~12:50 | BABE finality-lag backoff bites: block production falls to ~0.5 blocks/min. |
| 13:03:09 | `docker restart ceiba-node` — the standard remedy for a wedged GRANDPA voter. |
| 13:03:45 | **Finality recovered**: best 855,219 / finalized 855,217, lag 2. Production back to ~9 blocks/min. |
| 13:05 | Reef restored to `Role: FULL` (no `--validator`). |
| 13:07 | Reef synced to head; block 855,237 hash matches Ceiba exactly. |

## Root cause

**A 1/8-OCPU, 952 MB Oracle Always Free AMD micro cannot sustain GRANDPA voting.**

Measured: reef cast **73 precommits in 20 minutes** against Ceiba's sustained rate — roughly
one round in several, when 2-of-2 needs both authorities to vote in *every* round. Rounds
timed out, so finality advanced only in occasional bursts. Once the rounds fell far enough
behind, the voter wedged: both nodes stalled at round 84 with counters that did not move for
an hour, and even after reef was removed from the set the surviving voter stayed wedged
until the node was restarted.

This is a capacity failure, not a configuration error. The node was healthy throughout —
`Idle`, 1 peer, 1.27% CPU, 342 MB available, synced to head. It simply could not vote fast
enough, and being idle while rounds stalled is the signature: it was not overloaded, it was
waiting on rounds it had already missed.

## The mistake worth recording

The footprint measured before promotion — 552 MiB RAM, ~1% CPU, 481 MB DB — was taken while
the node was **syncing a full node**. A voter is a different workload. That measurement was
treated as representative when it was not, and the live chain's finality was committed to a
host on the strength of it.

What should have happened: validate authorship on a low-stakes set, or stage a third
non-authority node so a bad voter could be swapped without putting finality at risk. Two
authorities is the worst possible place to discover a voter is too slow, because 2-of-2
means the weak member *is* the availability ceiling.

## Why this made the chain worse rather than better

| Authorities | Threshold | One node down |
|---|---|---|
| 1 | 1-of-1 | block production halts |
| 2 | **2-of-2** | **block production continues, finality freezes** |
| 4 | 3-of-4 | tolerates one failure |

1 → 2 is a *liveness* change, not redundancy. With one authority the failure mode is loud
(production stops). With two under-powered members it is quiet: blocks keep arriving, so
every health check that watches head height stays green while nothing is finalizing. The
`CeibaChainStalled` alert is driven by `substrate_block_height`, so it did not fire.

**Gap to fix:** finality lag needs its own alert. `finalized` is already exported as
`substrate_block_height{status="finalized"}`, so a `best − finalized > 25 for 10m` rule
would have paged within ten minutes of 11:51 instead of being found by hand.

## Recovering a wedged GRANDPA voter

Removing an authority does not unwedge the surviving voter. Purging reef's keys and letting
the set revert to 1-of-1 left finality frozen for another 17 minutes; only the node restart
cleared it. Record that: **a set change fixes the *membership* problem, a restart fixes the
*state* problem, and after a long stall you need both.**

## Current state

| Item | Value |
|---|---|
| Chain | `Jade`, spec 129, finality lag 2 |
| Authorities | 1 — Ceiba (`r1UTSEND…`), BABE `0x6e451283…`, GRANDPA `0xfdf20563…` |
| Reef | `Role: FULL`, synced to head, block 855,237 hash matches Ceiba |
| Reef validator account | `r1Tf3Qc…`, **1,000 DALLA staked**, no session keys on-chain (purged) |
| `staking.validatorCount` | 3 — Ceiba, reef, and the stale keyless `r1WdCQ9…` |
| Monitoring | 0 firing, 12/12 targets up |

Reef's keystore still holds the rotated BABE/GRANDPA keys locally. They are not registered
on-chain, so they author nothing; they are kept only so a future promotion does not have to
re-rotate.

## What would make a second authority viable

1. A host with real CPU — not a 1/8-OCPU micro. The A1 ARM shape (2 OCPU / 12 GB) is the
   smallest Always Free option that is plausibly enough, and it is currently consumed by the
   edge proxy.
2. A third node first, so a candidate voter can be exercised without touching the live set.
3. Then aim at **4 authorities / 3-of-4**, which is the first configuration that tolerates a
   failure at all. Three authorities is 3-of-3 and buys nothing.
4. The finality-lag alert above, in place *before* the set is touched.
