# BelizeX limit order + WUSDC — first live use (2027-01-01 → 2027-01-02)

**Status: DONE.** Before this pass the DEX order book had never been used and no WUSDC had ever
existed: `BelizeX.NextOrderId` was `0`, `OrderBook` and `PairOrders` were empty, `WusdcBalances`
was empty, while the three pairs `(0,1)` DALLA/bBZD, `(2,1)` TourismDALLA/bBZD and `(3,1)`
WUSDC/bBZD existed and `(3,1)` reported the thin `10 / 20` reserves flagged in
`plans/REMAINING_WORK.md` §2.2.

## Transactions

| Step | Extrinsic | Block | Extrinsic hash |
|---|---|---|---|
| 1a | `technicalCouncil.propose(4, belizeX.issueWusdc(oracle-1, 100 × 10¹²))` — Protocol-1 | 1,248,542 | `0x25b7fe03a2a57daae8d70d94aea9f2f9e9b80f10bd7c51fe909301a73b8ccd2b` |
| 1b | 4 ayes (Protocol-1/2/3, Security-1) then `technicalCouncil.close(0xc3df2b33…5bed7, 0, …)` — Protocol-1 | 1,248,549 | `0x609f9ae1292e3f95c7fbbcc7af4cb4f60679fa3e50092936935777d17297c77a` |
| 2 | `belizeX.placeLimitOrder(3, 1, 1, 100 × 10¹², 2_000_000, 10_000)` — oracle-1 | 1,252,462 | `0xc7e68621cf1a5e1a515fc3487565f9d3bc58aa411463662c6411c3c719f1e235` |
| 3 | `belizeX.placeLimitOrder(3, 1, 0, 20 × 10¹², 2_100_000, 10_000)` — market maker `r1T7BYVAQ…` | 1,252,463 | `0xce3b30ab58c0264739ed27400b91c97fd58811a4c2ccf8a8a278d7118f9e71b4` |
| 4a | `technicalCouncil.propose(4, belizeX.issueWusdc(market maker, 10_000 × 10¹²))` — Protocol-1 | 1,252,487 | `0xf5279a770128d596b6ac61de4790bb3a1ddba237c7a227b6caa19468aec94919` |
| 4b | 4 ayes then `technicalCouncil.close(0x405a590c…41a4, 1, …)` — Protocol-1 | 1,252,492 | `0x79c22f6526b5cd964ffacb68755e0a812cc22b84789dc633bcdff6f171b00c73` |
| 5 | `belizeX.addLiquidity(3, 1, 10_000 × 10¹², 20_000 × 10¹², 1)` — market maker | 1,252,500 | `0xeafd1f42a9cda8b2046c513d597485d84471bc6f76a22737b90315935d2b010c` |

## What each step proved

**1 — `issue_wusdc` through the real `PairListingOrigin` gate.** The mint authority is
`EitherOfDiverse<EnsureRoot, EnsureProportionMoreThan<TechnicalCouncil, 1, 2>>`. The proposal
was carried by the live council seats (threshold 4; Proposal 0 `0xc3df2b33…`, 4 ayes of 7:
Protocol-1/2/3 and Security-1) and closed, emitting `technicalCouncil.Closed` / `Approved` /
`Executed` and `belizeX.WusdcIssued(oracle-1, 100_000_000_000_000)` — the first WUSDC in
existence. `BelizeX.WusdcBalances[oracle-1]` read `100_000_000_000_000`.

**2 — first resting limit order.** Oracle-1 (DEX KYC via `Identity::get_verified_kyc_level`,
which falls back to its Oracle record `Full` → 3) posted a **Sell** on `(3,1)` WUSDC/bBZD for
100,000,000,000,000 at price `2_000_000` (PRICE_SCALE 1e6 → 2 bBZD/WUSDC). `OrderPlaced`
order id `0`; the full base amount moved to the order escrow account.

**3 — first cross and fill, at the maker's price.** The market maker posted a **Buy** for
20,000,000,000,000 at `2_100_000`. Escrow was `ceil(20e12 × 2.1) = 42 × 10¹²` bBZD; the buyer's
limit crossed the ask, so `match_order` filled the whole taker at the **maker's** price
`2_000_000`: `belizeX.OrderFilled(maker 0, taker 1, maker oracle-1, taker market maker,
base 20_000_000_000_000, quote 40_000_000_000_000, price 2_000_000)`.
Observed state after:
- `OrderBook[0]`: remaining `80_000_000_000_000`, escrow `80_000_000_000_000`, still resting;
  `PairOrders[(3,1)].asks = [0]`.
- `OrderBook[1]`: removed (fully filled) — the 2 × 10¹² bBZD escrow excess was refunded.
- oracle-1: WUSDC `0` (all escrowed; 20 × 10¹² delivered to the buyer from escrow), bBZD
  `40_000_000_000_000`; `AccountOrderCount[oracle-1]` 1.
- market maker: WUSDC `20_000_000_000_000`, bBZD down `40 × 10¹²` net; `AccountOrderCount` 0.

**4–5 — `WUSDC/bBZD` funded.** A second council mint (Proposal 1 `0x405a590c…`, 4 ayes)
issued 10,000 WUSDC to the market maker, which called
`addLiquidity(3, 1, 10_000e12, 20_000e12, 1)`: `belizeX.LiquidityAdded(…, [3,1],
10_000e12, 20_000e12, LP 5_477_225_000)`. Pair `(3,1)` after: base reserve `1.001 × 10¹⁶`,
quote reserve `2.002 × 10¹⁶`, `total_lp_tokens` `5_482_702_225`; `LPBalances[market maker,
(3,1)]` = `5_477_225_000`; market maker bBZD `160_695_764_043_736_436`.

## Honest notes and what remains

- **The pre-existing `10 / 20` `(3,1)` reserve was not backed by any WUSDC balance.** No WUSDC
  existed before step 2, so the pair's stored `base_reserve` of 10 × 10¹² had no ledger
  counterpart. After `addLiquidity` the pool account's WUSDC balance is `10_000e12` while the
  reserve reads `10_010e12` — a 10 WUSDC gap inherited from the original seed.
- **Left behind on purpose:** order `0` (80 WUSDC ask @ 2 bBZD) is live and escrowed at the
  order-escrow account `r1USLkkB7…NdeC`. It expires at block 1,262,462 if not filled or
  cancelled.
- **Not exercised:** `burn_wusdc`, `cancel_order`, the expiry-purge path, `execute_trade`
  (AMM swap — the WUSDC↔bBZD direction is behind the bilateral USD/BZD deviation guard),
  `execute_multihop_trade`, `remove_liquidity`, `pause_global`/`resume_global`, self-trade
  skip, and any tourism-marked order (`TourismBuy`/`TourismSell`, which need
  `TourismTraders` membership).
