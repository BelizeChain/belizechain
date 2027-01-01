# LandLedger + Proximity — first live use (2027-01-01)

**Status: DONE.** Before this pass, none of `LandLedger`, `Proximity` or the mesh-node path
had ever executed on the live chain: `LandLedger.NextPropertyId`, `LandLedger.NextTransferId`
and `Proximity.NextNonce` all read `0`, and `LandLedger.Properties`, `Proximity.Attestations`,
`Mesh.MeshNodes`, `Oracle.MerchantCategories` were empty. Three extrinsics changed that.

## What ran

| Step | Extrinsic | Block | Extrinsic hash |
|---|---|---|---|
| 1 | `mesh.registerNode([0xba,0x11,0x00,0x01], Client, HeltecV3, US915, 175045660, -881962130, 5, Belize, Coastal)` — oracle-1 | 1,248,399 | `0x19d067a49900d2e44d1465d54c3054c3f223aa99561df707c400096443feee70` |
| 2 | `proximity.attestPresence(oracle-2, MeshNode, Belize, 100)` — oracle-1 | 1,248,400 | `0xdf3d41243bd5ba0e2776ab22dc130831d67f763e5a83beaf1e17c332453cd5b6` |
| 3 | `landLedger.registerProperty("BZ-TEST-PARCEL-0001", description, (17_504_600, -88_196_200), 450, 0, 180000 × 10¹²)` — `r1T7BYVAQ…` | 1,248,456 | `0xb01a88064ec44ab01cd8f873f6b3209df44b50cddec476cd529e53c111aa6136` |

## What each step proved

**1 — `Mesh.registerNode` (first mesh node).** Oracle-1 (`r1T2JCTaZ…`, KYC `Full` via the
Oracle pallet) registered node `0xba110001` (`active: true`, `Mesh.NetworkStats` 1/1). The KYC
gate (`MeshIdentityProviderImpl::get_kyc_level` → `Identity::get_verified_kyc_level` → Oracle
fallback = 3 ≥ `min_kyc_for_registration` 1), the Belize bounding-box check
(`geo::is_within_belize`) and the 10-DALLA `NodeRegistrationDeposit` reserve all executed.
Events: `balances.Reserved` 10 DALLA, `mesh.NodeRegistered`.

**2 — `Proximity.attestPresence` (first proximity call, `PresenceMethod::MeshNode`).** There
were no verified merchants (`Oracle.MerchantCategories` empty), so the witness path used the
mesh registry instead: oracle-1 passes `ProximityIdentity::kyc_level ≥ 2` (Oracle `Full` → 3)
and `ProximityMeshRegistry::is_belizean_mesh_witness` (owns an active node). Subject
oracle-2 (`r1Ux2wHsp…`, `Full`, not sanctioned) passes `MinSubjectKyc` 1. `ttl_blocks` 100 is
under `MaxAttestationTtl` (30 min = 300 blocks). Result: `proximity.PresenceAttested` with
nonce `0`, `attested_at` 1,248,400, `expires_at` 1,248,500; `NextNonce` → 1,
`WitnessedCount[oracle-1]` → 1.

**3 — `LandLedger.registerProperty` (first property, id 0).** Caller `r1T7BYVAQ…` is the sole
identity issuer account: identity #5, `ResidencyOf` = `Citizen` (`permits_land_holding`),
SSN attestation `Active` until block 1,535,403 (> head 1,248,456) → `is_kyc_verified(L1)`
true. Coordinates `(17_504_600, -88_196_200)` are Belize City ×1e6, inside the pallet's
bounds; assessed value 180,000 DALLA is below `MaxPropertyPrice`. Result:
`landLedger.PropertyRegistered` id `0`, 100-DALLA `RegistrationDeposit` reserved,
`NextPropertyId` → 1, `PropertyOwners[owner]` = `[0]`, and a `LandTitle` anchor was created
(`PropertyAnchorChain[0]` = `0x61f374133634c39531461357612cd3bd84a99a73975e325a0044343b08f12bd3`,
1 entry in `LandAnchors` and `ContentHashLatestAnchor`).

## Not exercised yet (stated so this is not read as broader than it is)

- **Proximity consumption and revocation.** `consume_presence` is only reached through a
  consumer pallet, and none has run against this attestation; `revoke_presence` was not
  called. The attestation will simply expire at block 1,248,500.
- **LandLedger transfer path.** `transfer_property` needs `Oracle::verify_land_owner` to pass
  and consumes presence; neither was tried. `approve_transfer`, `verify_property`,
  `survey_property`, `set_zoning`, `add/remove_encumbrance` are authority-gated
  (GovernanceCouncilMajority / TechnicalCouncilMember) and were not called.
- **Merchant witness path.** `Oracle.verify_merchant` requires `TechnicalCouncilMajority` and
  was not exercised; witnesses so far are mesh nodes only.
