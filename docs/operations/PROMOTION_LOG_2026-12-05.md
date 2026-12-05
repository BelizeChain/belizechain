# Reef promotion — transaction log

Validator account `r1Tf3QcNEaWKUCnpXBcVkDJwLJKDgrT1W1ezohNou4wHRPYxc`.
Issuer (signer) `r1T7BYVAQEF6GVZJFuvCqaHQt7tfdw8zdHyaNwjeHYmbdkYaP`.
Chain `Jade`, spec 129, around block 850,860 on 2026-12-05.

| Step | Extrinsic | Block hash |
|---|---|---|
| Fund validator 1,100 DALLA | `balances.transferKeepAlive` | `0xb50a386383fe667371601b067c5efb5e744fcabe8c6fd5c6ce94f88c0fe6f152` |
| Register identity (id **6**) | `identity.registerIdentity` | `0xfaec073cd7319feeaa5f25a950762fa0c6228c4165e2075114a3046090f3e43e` |
| Issue SSN | `identity.issueSsn` | `0x0891bafcc7006211bcf5412b5f137774a752633cbcb2abc2c004f5ba2542fbfa` |
| Issue Passport | `identity.issuePassport` | `0xa2a0d333e3c97b9504be6580b7fac2f10958265a0fd5ca847b20241bd93933d4` |

Both attestations read back `Active`; KYC L2 satisfied, which is what
`staking.joinValidators` requires. No new issuer bonds were posted and no sudo
call was made: the recovered issuer key already held all three.

## Session keys and joining

Reef's keystore was rotated with `author_rotateKeys` (the container was briefly
recreated with `--rpc-methods Unsafe`; the RPC stays bound to `127.0.0.1`, so
this was never network-reachable, and the container was recreated back to
`Safe` immediately afterwards). The same recreation added
`--log-opt max-size=50m --max-file=3`, because the per-block
`BelizeSessionManager` keyless-validator warning had filled an unbounded
json-file log.

| Step | Extrinsic | Block hash |
|---|---|---|
| Queue session keys | `session.setKeys` | `0x78332c96b1577361f5d6ffdbe6fadd8986b7730d754b0575deb08bc0bc9be86c` |
| Join validator set | `staking.joinValidators` | `0x37582e84749adad528ae704e3f29aedd62a87523d9cab23bd514b752b679b595` |

Session keys: BABE `0x706d9eb1…a403d` (sr25519), GRANDPA `0x13d9669e…825c3` (ed25519).

**`session.setKeys` was rejected the first time with `session.InvalidProof`.**
This runtime's `impl_opaque_keys!` enforces a proof of possession, so the older
"submit the keys with an empty proof" flow no longer works. The required proof
(`sp_core::proof_of_possession`) is:

```
statement = b"POP_" || SCALE(account_id)      // AccountId32 → its 32 raw bytes
proof     = SCALE((sig_babe_sr25519, sig_grandpa_ed25519))
```

Both signatures are over the same statement; the proof is 128 bytes.
`scripts/promote-validator.js` builds it from the
node's own keystore. Any future rotation hits the same error without it.

Post-state: `staking.validatorCount` **3** — Ceiba's authority, reef, and the
stale keyless `r1WdCQ9…` from block ~9.5k, which `pallet_session` drops when it
builds the authority set because it has no `NextKeys`.

## What changes once 2 authorities are enacted

GRANDPA threshold is `total − (total−1)/3`, so two authorities is **2-of-2**: losing
either one **freezes finality** while BABE keeps producing blocks on the survivor. This
is a liveness improvement over a single authority (which halts block production outright),
not fault tolerance. Genuine tolerance of one failure needs **four** authorities (3-of-4).

Reef is a 1/8-OCPU, 952 MB micro: 449 MB available and 1.75 GB swap free measured before
the switch, node at 220 MiB resident. It is the weaker half of the pair, so it is the half
to watch.

### Rollback

| Symptom | Action |
|---|---|
| Reef crashed / unreachable | `ssh reef 'docker start reef-node'` — restoring it is faster than removing it from the set, because a set change needs a session boundary (~30 min) |
| Reef healthy but cannot keep up | From the validator account: `session.purgeKeys()`, then `staking.leaveValidators()`; the set reverts to Ceiba alone at the next boundary |
| Need finality to survive more than one failure | Not achievable by adding a third node — plan 4 authorities |

Roll back **before** the next boundary if reef is not keeping up: a 2-of-2 set with one
unhealthy member finalizes nothing, and the chain will already be behind by the time the
next boundary arrives.

---

# Outcome: ROLLED BACK

**This promotion was reverted the same day. Reef is a full node again.**
Full analysis: [`FINALITY_STALL_2026-12-05.md`](FINALITY_STALL_2026-12-05.md).

The table above records a promotion that *succeeded mechanically and failed in
practice*. The authority set did rotate at block ~855,043 and Reef did become a
BABE/GRANDPA authority — but a 1/8-OCPU micro cast only 73 precommits in 20
minutes, rounds timed out, and **finality froze for 73 minutes**, with block
production degrading to ~0.5 blocks/min once BABE's finality-lag backoff
engaged.

Recovery, in order:

1. `session.purgeKeys()` for reef — removed it from the queued set.
2. Two session boundaries for that to be enacted (12:15 recompute, 12:46 enact).
3. **Still frozen** after the revert: the surviving voter stayed wedged at round 84.
4. `docker restart ceiba-node` at 13:03 — finality back to lag 2 within 36 seconds.

Reef's validator account `r1Tf3Qc…` keeps its **1,000 DALLA stake** and its KYC L2
identity; only the session keys were purged. Re-promoting on a properly-sized host
therefore needs `author_rotateKeys` → `session.setKeys` → nothing else.

Lessons, so this is not repeated:

- **Measure the vote workload, not the sync workload.** The pre-flight footprint
  (552 MiB, ~1% CPU) was taken while syncing a full node and does not describe a voter.
- **Never make the live chain's 2-of-2 pair depend on an unproven voter.** Stage a third
  non-authority node first, or validate authorship on a throwaway set.
- **Adding a second authority is not redundancy.** It converts a loud failure (production
  stops) into a quiet one (blocks arrive, nothing finalizes). Alert on finality lag, not
  head height — `ChainFinalityLagging` now does.
- **A set change fixes membership; a restart fixes state.** After a long stall you need both.
