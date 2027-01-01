//! BelizeChain Runtime - Substrate FRAME v42
//!
//! Sovereign blockchain infrastructure for Belize combining:
//! - Traditional blockchain governance
//! - Federated AI integration (Proof of Useful Work)
//! - Quantum-resistant cryptography
//! - National digital identity system

#![cfg_attr(not(feature = "std"), no_std)]
#![recursion_limit = "256"]

// Make the WASM binary available
#[cfg(feature = "std")]
include!(concat!(env!("OUT_DIR"), "/wasm_binary.rs"));

// Runtime upgrade utilities
pub mod migrations;

extern crate alloc;
use alloc::borrow::Cow;

use codec::{Decode, DecodeWithMemTracking, Encode, MaxEncodedLen};
use frame_support::{
    construct_runtime, derive_impl,
    genesis_builder_helper::{build_state, get_preset},
    parameter_types,
    traits::{ConstBool, ConstU128, ConstU32, ConstU64, ConstU8, EitherOfDiverse, Get},
    weights::{constants::WEIGHT_REF_TIME_PER_SECOND, Weight},
    PalletId,
};
use frame_system::EnsureRoot;
use pallet_collective::{EnsureProportionAtLeast, EnsureProportionMoreThan};
use pallet_grandpa::AuthorityId as GrandpaId;
use scale_info::TypeInfo;
use sp_api::impl_runtime_apis;
use sp_consensus_babe::AuthorityId as BabeId;
use sp_core::{crypto::KeyTypeId, OpaqueMetadata, H256};
use sp_runtime::{
    generic, impl_opaque_keys,
    traits::{
        AccountIdConversion, AccountIdLookup, BlakeTwo256, Block as BlockT, IdentifyAccount,
        NumberFor, Verify,
    },
    transaction_validity::{TransactionSource, TransactionValidity},
    ApplyExtrinsicResult, MultiSignature, Perbill, Perquintill,
};
use sp_std::prelude::*;
use sp_version::RuntimeVersion;

// Re-exports for downstream
pub use frame_support::{
    traits::{KeyOwnerProofSystem, Randomness, StorageInfo},
    weights::{constants::RocksDbWeight, IdentityFee},
    StorageValue,
};
pub use frame_system::Call as SystemCall;
pub use pallet_balances::Call as BalancesCall;
pub use pallet_timestamp::Call as TimestampCall;
pub use pallet_transaction_payment::{FungibleAdapter, Multiplier, TargetedFeeAdjustment};
#[cfg(any(feature = "std", test))]
pub use sp_runtime::BuildStorage;
pub use sp_runtime::Permill;

/// Type aliases
pub type BlockNumber = u32;
pub type Signature = MultiSignature;
pub type AccountId = <<Signature as Verify>::Signer as IdentifyAccount>::AccountId;
pub type Balance = u128;
pub type Nonce = u32;
pub type Hash = H256;

/// Opaque types for light client support
pub mod opaque {
    use super::*;
    pub use sp_runtime::OpaqueExtrinsic as UncheckedExtrinsic;
    pub type Header = generic::Header<BlockNumber, BlakeTwo256>;
    pub type Block = generic::Block<Header, UncheckedExtrinsic>;
    pub type BlockId = generic::BlockId<Block>;

    impl_opaque_keys! {
        pub struct SessionKeys {
            pub babe: Babe,
            pub grandpa: Grandpa,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codec::{Decode, Encode};
    use frame_support::traits::{OnFinalize, OnInitialize};
    use sp_runtime::testing::{Digest, DigestItem};

    fn test_ext_with_session_validator(validator: AccountId) -> sp_io::TestExternalities {
        let mut storage = frame_system::GenesisConfig::<Runtime>::default()
            .build_storage()
            .expect("system genesis storage builds");

        pallet_session::GenesisConfig::<Runtime> {
            keys: vec![(
                validator.clone(),
                validator,
                opaque::SessionKeys {
                    babe: sp_core::sr25519::Public::from_raw([1u8; 32]).into(),
                    grandpa: sp_core::ed25519::Public::from_raw([2u8; 32]).into(),
                },
            )],
            ..Default::default()
        }
        .assimilate_storage(&mut storage)
        .expect("session genesis storage assimilates");

        pallet_babe::GenesisConfig::<Runtime> {
            epoch_config: BABE_GENESIS_EPOCH_CONFIG,
            ..Default::default()
        }
        .assimilate_storage(&mut storage)
        .expect("babe genesis storage assimilates");

        sp_io::TestExternalities::new(storage)
    }

    /// Spec 124 handed the DEX provider `BBZD_USD_PEG` as a fallback, which made
    /// the deviation guard satisfiable unconditionally: `execute_trade` rejects a
    /// guarded trade only when the provider answers `None`, so a constant on this
    /// path made that rejection unreachable. With nothing in Oracle storage the
    /// provider must now report the absence — in both orientations — so a dark
    /// feed halts the pair instead of pricing it at the peg.
    #[test]
    fn dex_oracle_provider_reports_a_dark_feed_as_no_rate() {
        let mut ext = sp_io::TestExternalities::new(
            frame_system::GenesisConfig::<Runtime>::default()
                .build_storage()
                .expect("system genesis storage builds"),
        );

        ext.execute_with(|| {
            use pallet_belize_belizex::{AssetId, BelizeXOracleProvider as OracleProvider};

            let wusdc = AssetId::WUSDC.as_u8();
            let bbzd = AssetId::BBZD.as_u8();

            assert_eq!(
                <BelizeXOracleProvider as OracleProvider<AccountId>>::get_crypto_exchange_rate(
                    wusdc, bbzd
                ),
                None,
                "WUSDC/bBZD must not be priced from the protocol peg"
            );
            assert_eq!(
                <BelizeXOracleProvider as OracleProvider<AccountId>>::get_crypto_exchange_rate(
                    bbzd, wusdc
                ),
                None,
                "bBZD/WUSDC must not be priced from the protocol peg either"
            );
        });
    }

    fn babe_secondary_plain_digest(slot: u64) -> Digest {
        let pre_digest = sp_consensus_babe::digests::PreDigest::SecondaryPlain(
            sp_consensus_babe::digests::SecondaryPlainPreDigest {
                authority_index: 0,
                slot: sp_consensus_babe::Slot::from(slot),
            },
        );
        Digest {
            logs: vec![DigestItem::PreRuntime(
                sp_consensus_babe::BABE_ENGINE_ID,
                pre_digest.encode(),
            )],
        }
    }

    fn jump_to_block(block: BlockNumber, slot: u64) {
        <Babe as OnFinalize<BlockNumber>>::on_finalize(System::block_number());
        <Session as OnFinalize<BlockNumber>>::on_finalize(System::block_number());

        if System::block_number() + 1 != block {
            System::set_block_number(block - 1);
        }

        let parent_hash = if System::block_number() > 1 {
            System::finalize().hash()
        } else {
            System::parent_hash()
        };
        let pre_digest = babe_secondary_plain_digest(slot);

        System::reset_events();
        System::initialize(&block, &parent_hash, &pre_digest);
        <Babe as OnInitialize<BlockNumber>>::on_initialize(block);
        <Session as OnInitialize<BlockNumber>>::on_initialize(block);
    }

    fn has_babe_next_epoch_digest() -> bool {
        System::digest().logs.iter().any(|log| {
            log.as_consensus().is_some_and(|(id, mut data)| {
                id == sp_consensus_babe::BABE_ENGINE_ID
                    && matches!(
                        sp_consensus_babe::ConsensusLog::decode(&mut data),
                        Ok(sp_consensus_babe::ConsensusLog::NextEpochData(_))
                    )
            })
        })
    }

    #[test]
    fn session_manager_reuses_current_validators_when_staking_is_empty() {
        let validator = AccountId::new([7u8; 32]);
        let mut ext = test_ext_with_session_validator(validator.clone());

        ext.execute_with(|| {
            assert!(pallet_belize_staking::Validators::<Runtime>::iter_keys()
                .next()
                .is_none());
            assert_eq!(Session::validators(), vec![validator.clone()]);
            assert_eq!(
                <BelizeSessionManager as pallet_session::SessionManager<AccountId>>::new_session(1),
                Some(vec![validator])
            );
        });
    }

    /// Registers `account` in the staking validator map without touching
    /// `pallet_session`'s key registry — i.e. a validator that joined (or was
    /// seeded) but never called `Session::set_keys`.
    fn insert_staking_validator(account: AccountId) {
        pallet_belize_staking::Validators::<Runtime>::insert(
            account.clone(),
            pallet_belize_staking::ValidatorInfo {
                account,
                stake: 10_000u128 * 1_000_000_000_000,
                compute_capacity: 100,
                location: Default::default(),
                compliance_score: 100,
                last_fl_contribution: 0,
                quality_score: 80,
                timeliness_score: 90,
                honesty_score: 95,
                total_contributions: 0,
            },
        );
    }

    /// SESSION-1 regression: a staking validator with no session keys must never be
    /// returned, because `pallet_session` silently drops it while building the
    /// queued set.
    #[test]
    fn session_manager_excludes_keyless_staking_validators() {
        let keyed = AccountId::new([7u8; 32]);
        let keyless = AccountId::new([9u8; 32]);
        let mut ext = test_ext_with_session_validator(keyed.clone());

        ext.execute_with(|| {
            insert_staking_validator(keyed.clone());
            insert_staking_validator(keyless);

            assert_eq!(
                <BelizeSessionManager as pallet_session::SessionManager<AccountId>>::new_session(1),
                Some(vec![keyed])
            );
        });
    }

    /// SESSION-1 regression: when *every* staking validator lacks session keys the
    /// current authority set must be kept. Returning the keyless accounts would let
    /// `pallet_session` empty the queue, and BABE would then enact an epoch with no
    /// authorities and never author again.
    #[test]
    fn session_manager_falls_back_when_all_staking_validators_are_keyless() {
        let current = AccountId::new([7u8; 32]);
        let keyless = AccountId::new([9u8; 32]);
        let mut ext = test_ext_with_session_validator(current.clone());

        ext.execute_with(|| {
            insert_staking_validator(keyless);

            assert_eq!(
                <BelizeSessionManager as pallet_session::SessionManager<AccountId>>::new_session(1),
                Some(vec![current])
            );
        });
    }

    /// SESSION-1 regression, end to end: rotating the session while a keyless
    /// validator sits in the staking set must still queue real authorities. An empty
    /// queue is precisely what makes BABE enact a zero-authority epoch and stop the
    /// chain permanently.
    #[test]
    fn session_rotation_never_queues_an_empty_authority_set() {
        let validator = AccountId::new([7u8; 32]);
        let keyless = AccountId::new([9u8; 32]);
        let mut ext = test_ext_with_session_validator(validator);

        ext.execute_with(|| {
            insert_staking_validator(keyless);

            jump_to_block(1, 1);
            jump_to_block(
                BabeEpochDuration::get() as BlockNumber + 1,
                BabeEpochDuration::get() + 1,
            );

            assert!(
                !Session::queued_keys().is_empty(),
                "rotation queued no session keys — BABE would have no authorities"
            );
            assert!(
                !pallet_babe::NextAuthorities::<Runtime>::get().is_empty(),
                "rotation announced a BABE epoch with no authorities"
            );
        });
    }

    #[test]
    fn session_rotation_aligns_with_babe_epoch_boundary() {
        let validator = AccountId::new([7u8; 32]);
        let mut ext = test_ext_with_session_validator(validator);

        ext.execute_with(|| {
            jump_to_block(1, 1);
            assert_eq!(Session::current_index(), 0);

            jump_to_block(
                BabeEpochDuration::get() as BlockNumber,
                BabeEpochDuration::get(),
            );
            assert_eq!(Session::current_index(), 0);
            assert!(!has_babe_next_epoch_digest());

            jump_to_block(
                BabeEpochDuration::get() as BlockNumber + 1,
                BabeEpochDuration::get() + 1,
            );
            assert_eq!(Session::current_index(), 1);
            assert!(has_babe_next_epoch_digest());
        });
    }

    /// The 24 h epoch is the shipping default; only the explicit
    /// `testnet-fast-epoch` feature may shorten it. This guards against the
    /// testnet-only value leaking into a default build and changing mainnet
    /// consensus timing.
    #[test]
    fn babe_epoch_duration_respects_build_feature() {
        let expected = if cfg!(feature = "testnet-fast-epoch") {
            300
        } else {
            14_400
        };
        assert_eq!(BabeEpochDuration::get(), expected);
    }

    /// Every Belize pallet must declare a storage version, and a version bump
    /// must be closed by a migration.
    ///
    /// The `StorageVersion` type annotation fails to compile for any pallet missing
    /// `#[pallet::storage_version(...)]`. The remaining check is stronger than
    /// "in-code equals on-chain": on a fresh chain the two differ precisely when a
    /// migration is pending, so the test **runs** `CoordinatedUpgrade` and then
    /// requires equality. A bump with no registered migration therefore fails here,
    /// which is the invariant `try-runtime post_upgrade` enforces against live state.
    #[test]
    fn every_belize_pallet_declares_matching_storage_version() {
        use frame_support::traits::{GetStorageVersion, OnRuntimeUpgrade, StorageVersion};

        macro_rules! assert_storage_version {
            ($pallet:ty) => {{
                let in_code: StorageVersion =
                    <$pallet as GetStorageVersion>::in_code_storage_version();
                let on_chain: StorageVersion =
                    <$pallet as GetStorageVersion>::on_chain_storage_version();
                assert!(
                    in_code >= on_chain,
                    concat!(
                        stringify!($pallet),
                        ": on-chain storage version is AHEAD of the code. A downgrade ",
                        "cannot be migrated — this needs a forward fix, not a version bump."
                    )
                );
            }};
        }

        macro_rules! assert_migration_closed_the_gap {
            ($pallet:ty) => {{
                let in_code: StorageVersion =
                    <$pallet as GetStorageVersion>::in_code_storage_version();
                let on_chain: StorageVersion =
                    <$pallet as GetStorageVersion>::on_chain_storage_version();
                assert_eq!(
                    in_code, on_chain,
                    concat!(
                        stringify!($pallet),
                        ": in-code and on-chain storage versions still differ after ",
                        "`CoordinatedUpgrade` ran. Bump `STORAGE_VERSION` only together ",
                        "with a migration registered in runtime/src/migrations.rs"
                    )
                );
            }};
        }

        sp_io::TestExternalities::default().execute_with(|| {
            assert_storage_version!(Economy);
            assert_storage_version!(Identity);
            assert_storage_version!(Governance);
            assert_storage_version!(Compliance);
            assert_storage_version!(Staking);
            assert_storage_version!(Oracle);
            assert_storage_version!(Payroll);
            assert_storage_version!(Interoperability);
            assert_storage_version!(BelizeX);
            assert_storage_version!(LandLedger);
            assert_storage_version!(Consensus);
            assert_storage_version!(Quantum);
            assert_storage_version!(Community);
            assert_storage_version!(Bns);
            assert_storage_version!(Mesh);
            assert_storage_version!(BelizeJustice);
            assert_storage_version!(BelizeWhistleblower);
            assert_storage_version!(BelizeModeration);
            assert_storage_version!(StorageProof);
            assert_storage_version!(ZkAttestation);
            assert_storage_version!(Proximity);

            // A pending migration is the expected state on a fresh chain; running
            // the coordinator must close every gap.
            migrations::CoordinatedUpgrade::<Runtime>::on_runtime_upgrade();

            assert_migration_closed_the_gap!(Economy);
            assert_migration_closed_the_gap!(Identity);
            assert_migration_closed_the_gap!(Governance);
            assert_migration_closed_the_gap!(Compliance);
            assert_migration_closed_the_gap!(Staking);
            assert_migration_closed_the_gap!(Oracle);
            assert_migration_closed_the_gap!(Payroll);
            assert_migration_closed_the_gap!(Interoperability);
            assert_migration_closed_the_gap!(BelizeX);
            assert_migration_closed_the_gap!(LandLedger);
            assert_migration_closed_the_gap!(Consensus);
            assert_migration_closed_the_gap!(Quantum);
            assert_migration_closed_the_gap!(Community);
            assert_migration_closed_the_gap!(Bns);
            assert_migration_closed_the_gap!(Mesh);
            assert_migration_closed_the_gap!(BelizeJustice);
            assert_migration_closed_the_gap!(BelizeWhistleblower);
            assert_migration_closed_the_gap!(BelizeModeration);
            assert_migration_closed_the_gap!(StorageProof);
            assert_migration_closed_the_gap!(ZkAttestation);
            assert_migration_closed_the_gap!(Proximity);
        });
    }

    /// Residency must be recordable by the passport issuer, not only by Root.
    ///
    /// The product flow collects residency during KYC/signup, where a passport
    /// scan is the evidence. If this origin regressed to sudo-only, onboarding
    /// would still work for everything except residency — and the failure would
    /// look like a land bug, not an origin bug.
    #[test]
    fn residency_origin_accepts_a_passport_issuer_and_root() {
        use frame_support::traits::EnsureOrigin;

        sp_io::TestExternalities::default().execute_with(|| {
            let issuer: AccountId = AccountId::from([11u8; 32]);
            let stranger: AccountId = AccountId::from([12u8; 32]);

            pallet_belize_identity::PassportIssuers::<Runtime>::put(
                frame_support::BoundedVec::truncate_from(vec![issuer.clone()]),
            );

            assert!(
                PassportIssuerOrRoot::try_origin(RuntimeOrigin::signed(issuer.clone())).is_ok(),
                "a seated passport issuer must be able to record residency"
            );
            assert!(
                PassportIssuerOrRoot::try_origin(RuntimeOrigin::signed(stranger)).is_err(),
                "an account that is not a passport issuer must not"
            );
            assert!(
                PassportIssuerOrRoot::try_origin(RuntimeOrigin::root()).is_ok(),
                "Root must stay accepted so governance can correct a determination"
            );
        });
    }

    /// `CommunityKycProvider` is a thin forwarder over `Identity`, and the
    /// `BelizeKyc` trait *defaults* `residency` to `Unknown`. If the forward
    /// were dropped, land would still compile and every transfer would fail
    /// closed on the live chain — indistinguishable from "nobody is a
    /// Belizean". This asserts the forward reads real storage.
    #[test]
    fn community_kyc_provider_forwards_residency() {
        use pallet_belize_identity::{BelizeKyc, Residency, ResidencyOf};

        sp_io::TestExternalities::default().execute_with(|| {
            let who: AccountId = AccountId::from([7u8; 32]);

            assert_eq!(
                CommunityKycProvider::residency(&who),
                Residency::Unknown,
                "an unrecorded residency must read as Unknown, not a permission"
            );

            ResidencyOf::<Runtime>::insert(&who, Residency::Citizen);
            assert_eq!(
                CommunityKycProvider::residency(&who),
                Residency::Citizen,
                "the provider must forward to identity storage, not the trait default"
            );

            ResidencyOf::<Runtime>::insert(&who, Residency::NonResident);
            assert_eq!(
                CommunityKycProvider::residency(&who),
                Residency::NonResident
            );
        });
    }
}

#[sp_version::runtime_version]
pub const VERSION: RuntimeVersion = RuntimeVersion {
    spec_name: Cow::Borrowed("belizechain"),
    impl_name: Cow::Borrowed("belizechain"),
    authoring_version: 1,
    // AR-2: bumped to 101 — pallet_session added (validator rotation enabled).
    // AR-3: bumped to 104 — pallet_sudo ungated for testnet bootstrapping.
    // Phase 2: bumped to 105 — align session rotation with BABE epoch changes.
    // Stage A: bumped to 106 — pallets/storage-proof added at index 38
    // (on-chain Merkle storage proof verification for Pakit).
    // M-5: bumped to 107 — every pallet weight is now a benchmarked value, and
    // three origin/behaviour fixes landed alongside it: the technical-council
    // origin (`SignedTechnicalCouncilMember`) actually admits signed members,
    // the oracle price feed can bootstrap past `InsufficientConsensus`, and
    // `is_emergency_authority` reads the new NEMO registry instead of a KYC
    // proxy. That registry adds `mesh::EmergencyAuthorities`,
    // `mesh::EmergencyAuthorityCount`, `MaxEmergencyAuthorities` and the
    // `add_/remove_emergency_authority` extrinsics — all `ValueQuery`-backed, so
    // they read empty on upgrade and need no storage migration.
    // EMPTY-EPOCH: bumped to 108 — the session-key check on the staking join
    // paths is relaxed from a hard rejection to a warning, so PoUW-only
    // participants (the A1 Nawal signer) can register again. The
    // `SessionKeysNotRegistered` error variant is removed; it was the last
    // variant, so no other error index moved. No storage migration.
    // CONS-006: bumped to 109 — `AIAuthorityOrigin` moves from any single
    // TechnicalCouncil member to `TechnicalCouncilSuperMajority` (>2/3 council
    // motion, or Root) for `validate_ai_model`, `start_consensus_round`, and
    // `finalize_consensus_round`. No storage migration.
    // BNS-1: bumped to 110 — reverse resolution (`primaryDomain` storage plus
    // `set_primary_domain` / `clear_primary_domain` / `set_text_record` /
    // `remove_text_record`). The runtime migration V1 → V2 also lands here: it
    // seeds `interoperability::ChainConfigurations`, which no extrinsic can
    // create, so the bridge is usable on a chain that launched without the
    // interoperability genesis patch.
    // BNS-2: bumped to 111 — `pallet-belize-bns` weights regenerated from the
    // current pallet source. The 110 file predated the 2026-10-07 pallet edits
    // and carried hand-set placeholders for `set_text_record`,
    // `remove_text_record`, `set_avatar`, `set_primary_domain`, and
    // `clear_primary_domain`; benchmarks for those five were missing entirely
    // and have now been added. No storage migration.
    //
    // Bumped to 112:
    // - `Staking::join_validators` now records community participation through
    //   `StakingCommunityParticipation`, so joining the validator set scores as
    //   `ActivityType::ValidatorActive` in the Community pallet.
    // - `pallet-belize-bns` weights regenerated for real, replacing the five
    //   hand-set placeholders the 111 note above claimed were already gone.
    // - `pallet-belize-interoperability` gained benchmarks and measured weights
    //   for `register_bridge_validator` and `submit_incoming_unlock`; both
    //   previously charged `initiate_bridge`'s weight.
    // - `pallet-belize-landledger` gained `ContentHashLatestAnchor` so
    //   `get_latest_anchor` resolves any content hash in a chain's history to
    //   the current tip instead of a stale anchor.
    //
    // No storage migration needed: `LandAnchors`, `PropertyAnchorChain` and
    // `Properties` are all empty on chain, so `ContentHashLatestAnchor` has
    // nothing to backfill and no existing anchor loses its lookup.
    //
    // Bumped to 113 — audit remediation:
    // - Council size is now actually enforced: `MIN_COUNCIL_MEMBERS` (7) and
    //   `MAX_COUNCIL_MEMBERS` (12) gate `GovernanceParameter::CouncilSize`
    //   updates, and genesis no longer seeds an out-of-range value (was 15).
    // - Economy inflation follows the whitepaper §3.3 schedule (5% initial,
    //   decreasing 0.1%/year, 1% floor) instead of a flat 2%.
    // - `pallet-belize-bns` gained `approve_external_domain` (call index 20),
    //   the governance approval half of external-domain verification.
    // - `pallet-belize-landledger` gained `grant_environmental_clearance`
    //   (call index 8).
    // - Dead event declarations removed (`belizex::OrderExecuted`,
    //   `mesh::MeshTransactionProcessed`); `interop::BridgeTransactionExecuted`
    //   is now emitted, and `landledger::EnvironmentalClearanceGranted` carries
    //   a `cleared` flag.
    //
    // No storage migration needed: the new `Economy::InflationEpochs` is
    // `ValueQuery` storage, so it reads 0 on upgrade and the first epoch mints
    // at the schedule's start rate (5%).
    //
    // - 114: added `pallet-utility` (14), `pallet-multisig` (15) and
    //   `pallet-proxy` (16). These fill the previously-unused 14-19 index gap,
    //   so no existing pallet index moves. No storage migration: all three
    //   start from empty storage.
    // - 115: `pallet-storage-proof` gains the storage commitment registry —
    //   `commit_storage` (call 2), `refund_expired` (call 3),
    //   `challenge_provider` (call 4) and `claim_challenge_failed` (call 5),
    //   plus `Commitments` / `ClientCommitmentCount` storage. Purely additive:
    //   no existing call index, storage key or value shape changes, so there is
    //   no migration. `submit_storage_proof` now requires a funded commitment
    //   and pays from the client's escrow instead of minting.
    //
    // - 116: regenerated FRAME weights for all 19 benchmarked pallets. Measured
    //   on AC power at steps=50/repeat=20 with a 1.25x safety multiplier applied
    //   to `ref_time` only (`BENCH_MUL`, `scripts/bench_weights.sh`). No pallet
    //   logic, call index, storage key or storage value shape changes, so there
    //   is no migration and `transaction_version` is unchanged.
    //
    //   This supersedes two classes of stale value:
    //   * `submit_storage_proof` shipped in 115 at a figure benchmarked while the
    //     benchmark host was on battery power, where it throttles to about a
    //     third of its clocks. Those weights came out 1.4-1.8x inflated; this
    //     corrects the whole affected set.
    //   * Five extrinsics had weights older than storage changes on the same
    //     pallet, so they under-counted reads/writes: `economy::update_inflation`
    //     (3/5 -> 4/6), `landledger::register_property` (4/6 -> 4/7),
    //     `landledger::transfer_property` (7/8 -> 7/10),
    //     `mesh::submit_mesh_transaction` (6/4 -> 7/5) and
    //     `governance::veto_emergency` (270/69 -> 271/69, proof 520977 ->
    //     523564 bytes).
    //
    // - 117: removed `pallet-belize-community`'s `FeeCalculator` trait and the
    //   whole SRS fee-exemption path (`calculate_effective_fee`,
    //   `apply_fee_discount`, `calculate_fee_discount`,
    //   `check_fee_exemption_limit`, `apply_fee_exemption`, the
    //   `FeeExemptionUsage` map, the `FeeExemptionReset` event and the
    //   `FeeExemptionLimitExceeded` error), plus the runtime's
    //   `CommunityFeeCalculatorProvider` and `FeeExemptionMonthlyLimit`.
    //
    //   Nothing ever called the trait, so no transfer was ever discounted and
    //   the exemption path never ran. `FeeExemptionMonthlyLimit` was also
    //   `ConstU32<100>`, which lands in `BalanceOf` as 100 planck — not the
    //   "100 dBZD" its comment claimed. Neither had an observable effect.
    //
    //   No storage migration: `FeeExemptionUsage` was written only from the
    //   uncalled path, so it is empty on every account. Substrate derives each
    //   storage key from the pallet prefix plus the item name, so removing an
    //   item shifts no other item's keys. `transaction_version` is unchanged
    //   because no call index was added, removed or reordered.
    //
    // - 118 (NOT YET DEPLOYED — the chain runs 117):
    //   - `pallet-belize-interoperability`: new call index 12
    //     `acknowledge_message`, which finally sets
    //     `CrossChainMessage.delivered = true`. Nothing wrote that field before,
    //     so outbound messaging was an append-only log.
    //   - `pallet-belize-governance`: new call index 46
    //     `unlock_conviction`; `cast_vote` and `reveal_vote` now reject
    //     `conviction > 3` (`InvalidConviction`) and use the documented
    //     1x/2x/3x/6x table instead of `(conviction as u32).max(1)`, which
    //     accepted 255 as a free 255x multiplier; a bond is reserved per level.
    //   - `pallet-belize-economy`: `transfer_bbzd` self-transfer now reports
    //     `CannotTransferToSelf` instead of `InsufficientBbzdBalance`.
    //   - `pallet-belize-staking`: `distribute_rewards` now enforces
    //     `EpochDuration` against a new `LastRewardDistribution` storage item.
    //     It was permissionless AND ungated, and it clears `ModelSubmissions`
    //     — the per-epoch "already submitted" guard — so
    //     `submit_model_delta` → `distribute_rewards` could be repeated inside
    //     one block, minting a full reward round per iteration. The counter
    //     `CurrentEpoch` could not gate this because the call increments it
    //     itself. `EpochDuration` already existed (14,400 blocks) and was never
    //     read; it is now enforced.
    //   - `pallet-belize-mesh`: `submit_mesh_transaction` now verifies a real
    //     sr25519 signature (P1-07). `signature_hash: H256` became
    //     `signature: [u8; 64]` — a 32-byte field cannot hold an Ed25519 or
    //     post-quantum signature, which is what its own doc comment claimed it
    //     held. The previous check only required the hash to be non-zero, so
    //     any value passed. The sender's key must now be registered by a
    //     gateway owner via new call index 16 `register_mesh_sender_key`.
    //     New storage `MeshSenderKeys`; mesh `STORAGE_VERSION` 0 -> 1.
    //     `transaction_version` is unchanged: index 16 was appended after the
    //     previous maximum (15) and no existing call was removed or reordered.
    //     No migration needed — `MeshSenderKeys` starts empty and no mesh
    //     transaction has ever been submitted on a live chain, so the
    //     `PendingMeshTransactions` encoding change affects nothing in
    //     practice. That assumption must be re-checked before this ships to a
    //     chain that has seen mesh traffic.
    //
    //   - `pallet-belize-belizex`: settlement is now real. Every trade,
    //     liquidity add/remove and order settlement used `T::Currency`, so it
    //     moved native DALLA no matter which asset the pair named — a
    //     DALLA/bBZD trade debited and credited DALLA on both legs and bBZD
    //     never moved at all. `T::Assets: AssetLedger` replaces that: DALLA and
    //     TourismDALLA route to `Balances`, bBZD to `Economy::bbzd_balances`
    //     with the same sanction check the economy pallet applies, and WUSDC to
    //     `BelizeX::WusdcBalances` — the pallet's own ledger, minted by the
    //     governance-gated `issue_wusdc` and burned by `burn_wusdc`. WUSDC
    //     originally had no ledger at all, which made the WUSDC/bBZD pair
    //     unseedable and left the pallet's oracle deviation guard unreachable;
    //     that guard is live now. New storage `PairOrders` indexes open limit
    //     orders by pair and
    //     side (`bids`/`asks`, bounded by new `MaxOrdersPerPair = 256`), with
    //     `open_orders(pair)` as the reader. Limit orders still do not match —
    //     the index is the prerequisite, not the engine.
    //     Behaviour note: a pair whose quote asset is bBZD previously settled
    //     in DALLA. Balances will differ after this upgrade for any such pair.
    //     The testnet has no open limit orders and no bBZD pair liquidity, so
    //     nothing is orphaned in practice; that must be re-checked before this
    //     ships to a chain with bBZD activity.
    //
    //   No storage migration: `ConvictionLocks`, `LastRewardDistribution`,
    //   `MeshSenderKeys` and `PairOrders` are all new and start empty, and no
    //   existing key is re-derived. `PairOrders` uses `ValueQuery`, so an
    //   unvisited pair reads as two empty books without an initialisation pass. The first `distribute_rewards` call on a chain that has
    //   never distributed is always allowed, so bootstrap is unaffected.
    //   `transaction_version` is unchanged because the new call indices were
    //   appended after the previous maximum and no call was removed or
    //   reordered.
    //   Behaviour does change for conviction > 0: those votes now require the
    //   bond, so a caller who previously voted at level 3 needs 2,000 DALLA
    //   free. Existing recorded votes are untouched.
    // - 120: three changes that ship together and have not been deployed.
    //   1. `pallet-storage-proof` gains a content-metadata registry —
    //      `register_content` (7), `update_content_metadata` (8),
    //      `deregister_content` (9), plus the `ContentMetadata` map.
    //   2. `pallet-belize-quantum` routes `mint_achievement_nft`'s fee to
    //      `Treasury` instead of burning it, matching `buy_nft` and the account
    //      `pallet-belize-economy` pays. Behavioural only — the destination of
    //      an existing charge changed; total issuance now falls by the fee only
    //      through fees, not through this path.
    //   3. `pallet-belize-oracle` validates merchant credentials: empty
    //      `certification`/`license` are rejected and one certification number
    //      cannot be held by two merchants (`CertificationOwners` index).
    //   All three are additive in storage terms: the two new maps start empty,
    //   so no storage migration is needed and both pallets' `STORAGE_VERSION`
    //   stays 0 (same reasoning as `ConvictionLocks` in 118).
    //   `transaction_version` is unchanged because every new call index was
    //   appended after the previous maximum.
    //   ⚠️ Oracle's `verify_merchant` and Quantum's `mint_achievement_nft` gained
    //   storage access, so their committed weights under-charge until they are
    //   regenerated — see `scripts/bench_weights.sh`.
    // - 121: `pallet-belize-interoperability` collapses two bridges into one.
    //   The pallet held a value path (`initiate_bridge` → `BridgeTransactions`)
    //   and a parallel message path (`send_cross_chain_message` →
    //   `CrossChainMessages`) with its own id counter, its own status and its own
    //   `delivered` flag. `BridgeOperation::MessagePassing` was already declared
    //   in the operation enum but never constructed, so the message path was a
    //   duplicate bolted on beside the design it should have used.
    //   1. `send_cross_chain_message` (index 4) now queues a `BridgeTransaction`
    //      with `MessagePassing`, sharing `NextTxId`, `BridgeTransaction`,
    //      `BridgeStatus` and `BridgeValidators` with value transfers.
    //   2. Call index 12 changes from `acknowledge_message(message_id)` to
    //      `confirm_external_delivery(tx_id, external_tx_hash)`, which is the
    //      only writer of `BridgeTransaction::external_confirmation`. That field
    //      was declared but never set, so `Finalized` described this chain's
    //      bookkeeping and nothing about the far side.
    //   Storage removal: `CrossChainMessages` and `NextMessageId` are gone.
    //   Substrate derives each key from the pallet prefix plus the item name, so
    //   removing an item shifts no other item's keys; the orphaned prefix is
    //   inert, and `on_runtime_upgrade` has no cross-item work to do. Rows under
    //   it are stale records of the retired path and are cleared by
    //   `system.killStorage` if anyone wants the deposit back.
    //   ⚠️ Call index 12 keeps its index but changes meaning, so an in-flight
    //   `acknowledge_message` from before the upgrade would be interpreted as
    //   `confirm_external_delivery`. Nothing calls it yet; do not ship this
    //   upgrade while a relayer is in `acknowledge` mode.
    //   3. Call index 13 is new: `set_evm_address(evm_address)`, backed by the
    //      additive `EvmAddressOf` map. The EVM receiver verifies `secp256k1`
    //      signatures from EVM addresses while this pallet verifies ML-DSA-87
    //      signatures from accounts, and neither key derives from the other — so
    //      the contract's validator set and this pallet's were two unrelated
    //      lists. Recording the address does not enforce agreement (that needs
    //      the far chain to read this registry, i.e. BEEFY); it makes the sets
    //      comparable, which is what `infra/relayer/scripts/check-validator-sets.mjs`
    //      reconciles. `EvmAddressOf` starts empty, so no migration.
    //   `transaction_version` is unchanged: no index was added or reordered.
    //   ✅ WEIGHTS REGENERATED 2026-10-25 on AC power with
    //   `BENCH_MUL=1.25 ./scripts/bench_weights.sh pallet_belize_interoperability`.
    //   `send_message` measures 9 reads / 3 writes / 110.6 ms;
    //   `confirm_external_delivery` 8 reads / 1 write / 66.6 ms but a **155 KB**
    //   proof estimate — a `BridgeTransactions` row carries up to 32 ML-DSA-87
    //   signatures (~149 KB), so this is the real worst case, not a mistake.
    //   `set_evm_address` 7 reads / 1 write / 57.2 ms. No AMENDMENT blocks were
    //   present, so the regeneration lost nothing.
    // - 122: `pallets/zk-attestation` added at index 39 — privacy-preserving
    //   registry attestations. A ministry publishes a Poseidon commitment root
    //   over its registry; a citizen submits a Groth16 proof that their record is
    //   under that root and clears a threshold, disclosing neither. Merkle proofs
    //   cannot express this, because verifying one requires handing over the leaf.
    //
    //   What the runtime actually executes is a BLS12-381 pairing check. There is
    //   no Poseidon, no constraint system and no prover anywhere in the wasm: the
    //   shared `belizechain-zk-attestation` crate exposes the verifier
    //   unconditionally and the circuit only behind its `prover` feature, which
    //   this runtime does not enable. Roots arrive from governance and are
    //   validated as canonical field elements; the chain never builds a tree.
    //
    //   Storage is all new (`RegistryRoots`, `VerifyingKeys`, `UsedNullifiers`,
    //   `AttestationCount`), so a fresh pallet at `STORAGE_VERSION = 1` needs no
    //   migration and no coordinator entry.
    //
    //   ⚠️ Three properties an operator must not overstate:
    //   1. This layer is **not post-quantum** — Groth16 over BLS12-381 rests on
    //      discrete log. The ML-DSA-87 machinery elsewhere in the runtime is
    //      unaffected; an attestation is the one proof type a quantum adversary
    //      could forge.
    //   2. Groth16 needs a **trusted setup per circuit**. Until a real multi-party
    //      ceremony produces the verifying key, anyone who ran the local setup
    //      could forge proofs. `setup_for_testing` is named to say so.
    //   3. Submitting is a signed extrinsic, so an observer learns which account
    //      attested against which registry. The record stays hidden; the link does
    //      not.
    //
    //   `submit_attestation` was originally weighted by a **hand-derived
    //   constant** (10 ms), on the stated grounds that no benchmark can produce
    //   a valid proof without linking the prover into the runtime. That premise
    //   was wrong and the number was replaced in 123 — see below.
    //
    //   `transaction_version` is unchanged: a new pallet adds no call to an
    //   existing one.
    //
    // - 123: weights corrected from measurement, and four typed RPC runtime APIs
    //   added. No storage layout changes, no new pallets, so no migration and no
    //   coordinator entry.
    //
    //   `pallet_belize_quantum`'s four NFT-auction extrinsics (`create_auction`,
    //   `place_bid`, `settle_auction`, `cancel_auction`) had no benchmark run at
    //   all. They are now generated, and the auction path was charging nothing
    //   for work it does.
    //
    //   `pallet_belize_zk_attestation::submit_attestation` is the correction that
    //   matters. The 122 note argued a benchmark was impossible because a
    //   synthetic proof cannot pass verification, so any measurement would time
    //   the *rejection* path — four orders of magnitude too cheap. The premise is
    //   true; the conclusion was not. The benchmark embeds a **real Groth16 proof
    //   and its verifying key**, produced once offline with the `prover` feature
    //   the runtime does not enable, so verification takes the acceptance path.
    //   Measured: **22.6 ms** ref_time against the 10 ms that was charged. The
    //   old constant under-charged by 2.3×, which is the unsafe direction: a
    //   block full of attestations would have been priced as if it fit.
    //
    //   The generated trait also dropped `submit_attestation`'s `key_len` /
    //   `proof_len` parameters. Both modelled a per-byte cost against inputs
    //   already bounded by `MaxProofLen` / `MaxVerifyingKeyLen`, while the real
    //   cost is four fixed pairings — the length term described a dependency that
    //   does not exist. `set_registry_root` was likewise hand-written and is now
    //   measured.
    //
    //   The four runtime APIs (`GovernanceApi`, `StakingApi`, `BridgeApi`,
    //   `OracleApi`) are **read-only projections** of existing storage. They add
    //   no storage and cannot mutate state, so they are inert with respect to
    //   consensus; their only effect is that `state_call` answers them.
    //   `transaction_version` is unchanged: no extrinsic was added or reordered,
    //   and `#[pallet::call]` indices are untouched.
    //
    // - 124: `BelizeXOracleProvider` answers both orientations of a bBZD pair and
    //   falls back to the protocol peg. `pallets/belizex`'s deviation guard now
    //   covers both directions instead of one.
    //
    //   Two defects, one visible from the other. The guard compared a single
    //   reference rate against `amount_out / amount_in`, which equals bBZD-per-USD
    //   only for `WUSDC -> BBZD`; in the reverse direction it equals the
    //   reciprocal, so `BBZD -> WUSDC` could never have matched a reference and
    //   was therefore simply not checked. The reverse pair does not exist in
    //   genesis (`TradingPairs` is keyed by an ordered tuple and only
    //   `(WUSDC, BBZD)` is listed), so nothing was exploitable — but the moment
    //   governance listed `(BBZD, WUSDC)`, which `create_trading_pair` permits, it
    //   would have shipped a second market for the same two assets with no price
    //   guard at all.
    //
    //   Widening the condition alone would have been worse than the bug:
    //   `get_crypto_exchange_rate` answered only when bBZD was the *quote* side
    //   and returned `None` otherwise, so the reverse direction would have been
    //   rejected outright by the fail-closed branch — an unchecked market turned
    //   into a dead one, indistinguishable from the guard working. So the
    //   provider answers in both orientations first (inverting when bBZD is the
    //   base), and only then does the guard widen.
    //
    //   The second defect is that no rate source could produce a value on Ceiba:
    //   `OracleOperators` is empty against `MinConsensusOperators = 3`, and the
    //   admin-written `ManualExchangeRates` expires after `MaxDataStaleness` (100
    //   blocks, 10 minutes). bBZD is *defined* as 1:1 BZD, so the provider now
    //   treats `BBZD_USD_PEG` as a fallback. The live Oracle is still preferred —
    //   only a real feed can detect a depeg — but its absence no longer makes the
    //   pair untradeable.
    //
    //   Storage and extrinsic indices are unchanged, and 124 adds no extrinsic of
    //   its own. `transaction_version` does move to 3, but not for anything here —
    //   it corrects 123, which appended two BelizeX calls without the bump. See
    //   the note on that field.
    //
    //   The deviation arithmetic is unchanged (`MaxOracleDeviationBps`, 500 bps);
    //   it now runs for one more direction and against a reference that always
    //   exists.
    //
    //   125: P1-09 — `landledger::approve_transfer` (10) and
    //   `landledger::reject_transfer` (11) appended. `transfer_property` (1) now
    //   only creates a pending request instead of moving title, so this is the
    //   release that makes the government-approval gate real rather than nominal.
    //   Additive only: no existing call index was removed, reordered or
    //   reinterpreted, and `PendingTransfers` starts empty so no migration is
    //   needed. `transaction_version` moves because the extrinsic set grew.
    //
    //   126: the BelizeX deviation guard is fail-closed again. 124 gave
    //   `BelizeXOracleProvider` `BBZD_USD_PEG` as a fallback so a bBZD pair
    //   stayed tradeable while nothing was writing a USD/BZD observation. That
    //   was a defect, not a tradeoff: `execute_trade` rejects a guarded trade
    //   only when the provider answers `None`, so a constant on this path made
    //   `enforce_oracle_deviation`'s rejection unreachable — the documented
    //   "fails closed" guarantee could not fire, and a depegged market would
    //   have been priced at the peg instead of halted. The provider now reports
    //   only what the Oracle actually observed.
    //
    //   124's premise has also expired. It assumed no rate could ever exist
    //   because `OracleOperators` was empty against `MinConsensusOperators = 3`;
    //   three operators are seated now, so a real observation is obtainable.
    //   DALLA markets are untouched — `is_oracle_guarded` covers WUSDC/bBZD
    //   only, both orientations.
    //
    //   No storage, extrinsic index or `transaction_version` change: the guard
    //   logic itself is unchanged, only the input it can no longer be fed.
    //
    //   128: the learn-to-earn reward is now gated on an attestation.
    //   `community::complete_education_module` (call index 11) accepted any
    //   non-empty byte string as a "completion proof" and minted up to
    //   `EducationRewardAmount` (50 DALLA) for it. The proof is caller-supplied
    //   and the pallet had no way to read it, so `vec![0]` was worth 50 DALLA per
    //   module — the quiz in the wallet was the only thing standing between a
    //   caller and the mint, and a wallet is not a gate.
    //
    //   `community::attest_education_completion` (call index 15) is appended:
    //   the configured `OracleAttestationOrigin` — the seated learning provider —
    //   records that a learner actually sat and passed a module. Call 11 now
    //   refuses to mint without that record and consumes it, so one attestation
    //   buys exactly one payout. Additive: no call index was removed, reordered
    //   or reinterpreted, and `EducationAttestations` starts empty, so no
    //   migration is needed. `transaction_version` moves because the extrinsic
    //   set grew.
    //
    //   The same release fixes an event: `EducationModuleCompleted` and
    //   `EducationRewardClaimed` carried `module.reward_amount` (what the module
    //   advertises) while only the capped amount was minted. Module 1 is seeded
    //   with 75 against a 50 cap, so both events announced 75 for a 50 payout and
    //   no client could detect it — the cap is a runtime constant absent from
    //   metadata. They now carry the minted amount.
    //
    //   129: proof-of-presence, and land is closed to non-residents.
    //
    //   `pallet_belize_proximity` is added at index 40: a witness with standing
    //   (a verified merchant for `InPersonTap`, an active Belizean-owned mesh
    //   node for `MeshNode`) attests that an account was physically in Belize.
    //   Attestations are TTL-capped, consumed single-use newest-first, and
    //   sanctions are re-checked at consumption.
    //
    //   `identity::set_residency` (call index 20) is appended: residency lives in
    //   a new `ResidencyOf` map, not on `IdentityRecord`, because appending a
    //   field to that struct would leave every stored record one byte short and a
    //   short SCALE decode makes the map read `None` — i.e. every identity would
    //   appear deleted. A new map starts empty and needs no migration.
    //
    //   Land gates on it: `register_property`, `transfer_property` and
    //   `approve_transfer` now require a Citizen or Resident counterparty, and a
    //   transfer consumes an `InPersonTap` attestation. Tourism payments consume
    //   presence of either method.
    //
    //   `ResidencyOrigin` is `PassportIssuerOrRoot`: a seated passport issuer, or
    //   Root. Residency is granted on passport evidence, so the authority that
    //   already vouches for a passport can record what it implies, and KYC
    //   onboarding does not need a root action per citizen. Root is retained so
    //   governance can correct a determination when no provider is seated.
    //   `SsnIssuers` and `BiometricIssuers` are deliberately not admitted:
    //   those rungs prove identity, not nationality or residence.
    //
    //   ⚠️ `ResidencyOf` starts EMPTY, so land writes fail closed for every
    //   account until a determination is recorded. That is the intended default —
    //   an unrecorded residency is an absence, not a permission — but it is a
    //   behaviour change on a live chain: land registration and transfers stop
    //   working until `set_residency` is called for the accounts that need it.
    //
    //   Also fixes `mesh`: `register_node` had no coordinate check at all and
    //   `update_node_location` accepted the whole planet despite a comment
    //   claiming Belize bounds. Both now use a shared Belize bounding box,
    //   documented and tested as a prefilter rather than a border.
    //
    //   `transaction_version` moves because the extrinsic set grew (new pallet and
    //   a new identity call). Every new call index was appended after the
    //   previous maximum, so no existing index changes meaning.
    //
    //   130: re-measured weights, and the governance/consensus/staking hardening.
    //
    //   Carries the weights regenerated on AC power on 2026-12-05 for economy,
    //   governance, identity, landledger, mesh and oracle, plus the consensus
    //   and staking read-count corrections. The spec 129 blob still charges the
    //   2026-11-07 numbers, which under-charged the presence and residency
    //   gates.
    //
    //   Also ships the 2026-12-27 pallet hardening: governance, consensus and
    //   staking audit fixes with property tests, and a conservative emergency
    //   override weight with fallback.
    //
    //   No storage layout change, no new pallet, no call-index change, and
    //   `transaction_version` stays at 6: every change is logic or weights.
    //
    //   131: `Governance::set_proposal_action` (call index 49, appended after
    //   `approve_monetary_authority`).
    //
    //   `submit_proposal` stores `action: None` and no extrinsic wrote that field,
    //   so every approved proposal failed `execute_proposal` with
    //   `NoActionDefined`, and the runtime-upgrade chain written around it
    //   (`execute_runtime_upgrade` → `PendingRuntimeUpgrade` →
    //   `ratify_runtime_upgrade` → `apply_pending_runtime_upgrade`) could not be
    //   reached from an extrinsic. The new call lets the proposer attach the
    //   action before `voting_start`, on the same gate as `amend_proposal`, and
    //   only when no action is set yet.
    //
    //   Additive: no storage layout change, no changed encoding of existing
    //   calls. `transaction_version` moves 6 → 7 because the extrinsic set grew.
    //   Weights for the new call are regenerated from `pallet_belize_governance`'s
    //   benchmark run.
    spec_version: 131,
    impl_version: 1,
    apis: RUNTIME_API_VERSIONS,
    // Adding call indices to a live pallet is additive, but the version
    // advertises that the extrinsics set changed.
    //
    // Bumped to 3 to correct an omission in 123. That release appended
    // `BelizeX::issue_wusdc` (call index 11) and `BelizeX::burn_wusdc` (12) — the
    // wrapped-USDC mint/burn pair the DEX's WUSDC ledger needs — but shipped with
    // `transaction_version` still at 2, contrary to the convention above. Verified
    // against the live chain rather than assumed: spec 123 exposes 13 BelizeX
    // calls including both, while `state_getRuntimeVersion` reports 2. 124 adds no
    // extrinsic of its own; this bump covers the ones 123 already shipped.
    //
    // The indices were appended, never reordered, so existing call encoding is
    // unaffected — this is a metadata-accuracy fix, not a breaking change.
    //
    // Bumped to 4 for 125: `LandLedger::approve_transfer` (10) and
    // `LandLedger::reject_transfer` (11) were appended after the previous
    // maximum (9). Additive, so existing call encoding still decodes; the bump
    // advertises that the extrinsic set changed, per the convention above.
    //
    // Bumped to 5 for 128: `Community::attest_education_completion` (15) was
    // appended after the previous maximum (14).
    //
    // Bumped to 6 for 129, which added a new pallet and a new identity call.
    //
    // Bumped to 7 for 131: `Governance::set_proposal_action` (49) was appended
    // after the previous maximum (48). Additive, so existing call encoding still
    // decodes; the bump advertises that the extrinsic set changed.
    transaction_version: 7,
    system_version: 1,
};

const NORMAL_DISPATCH_RATIO: Perbill = Perbill::from_percent(75);

// Currency and time unit constants for readable configuration
pub const DOLLARS: Balance = 1_000_000_000_000; // 1 DALLA = 10^12 base units (12 decimals)
/// Smallest indivisible unit of DALLA — the base unit, analogous to wei/planck.
/// DALLA uses 12 decimals, so 1 DALLA = 1,000,000,000,000 Mahogany.
pub const MAHOGANY: Balance = 1;

/// Protocol value of the Belize dollar peg: **BZ$2.00 = US$1.00**, unchanged
/// since 1978. Expressed as bBZD per USD at the 1e6 scale the Oracle uses.
///
/// This is a *definition*, not a market observation. bBZD is issued 1:1 against
/// the Belize dollar, so the peg is what the token is — an oracle feed can only
/// confirm or contradict it, never establish it.
///
/// It is deliberately **not** a price source for `BelizeXOracleProvider`. That
/// provider feeds `pallets/belizex`'s deviation guard, which rejects a trade
/// exactly when it is handed `None`; substituting this constant on that path
/// satisfies the guard unconditionally and makes its fail-closed branch
/// unreachable, pricing a depegged market at the peg instead of halting it.
/// Spec 124 did that and spec 126 undoes it — see the `VERSION` note.
///
/// Changing it is a monetary-policy decision, not a configuration tweak.
pub const BBZD_USD_PEG: u128 = 2_000_000;

pub const MINUTES: BlockNumber = 10; // Blocks per minute (6-second block time: 60s ÷ 6s = 10 blocks)
pub const DAYS: BlockNumber = 14_400; // Blocks per day (assuming 6-second block time: 86400s/day ÷ 6s/block = 14400 blocks)

parameter_types! {
    pub const BlockHashCount: BlockNumber = 2400;
    pub const Version: RuntimeVersion = VERSION;
    pub BlockWeights: frame_system::limits::BlockWeights =
        frame_system::limits::BlockWeights::with_sensible_defaults(
            // DOS-006 FIX: Set proof_size to 5 MiB (matching BlockLength) instead of
            // u64::MAX which disabled PoV-weight metering entirely.
            Weight::from_parts(2u64 * WEIGHT_REF_TIME_PER_SECOND, 5 * 1024 * 1024),
            NORMAL_DISPATCH_RATIO,
        );
    pub BlockLength: frame_system::limits::BlockLength = frame_system::limits::BlockLength
        ::builder()
        .max_length(5 * 1024 * 1024)
        .modify_max_length_for_class(frame_support::dispatch::DispatchClass::Normal, |normal| {
            *normal = NORMAL_DISPATCH_RATIO * 5 * 1024 * 1024;
        })
        .build();
    pub const SS58Prefix: u16 = 1981; // Belize independence year
}

#[derive_impl(frame_system::config_preludes::SolochainDefaultConfig)]
impl frame_system::Config for Runtime {
    type Block = Block;
    type BlockWeights = BlockWeights;
    type BlockLength = BlockLength;
    type AccountId = AccountId;
    type RuntimeCall = RuntimeCall;
    type Lookup = AccountIdLookup<AccountId, ()>;
    type Nonce = Nonce;
    type Hash = Hash;
    type Hashing = BlakeTwo256;
    type RuntimeEvent = RuntimeEvent;
    type RuntimeOrigin = RuntimeOrigin;
    type BlockHashCount = BlockHashCount;
    type DbWeight = RocksDbWeight;
    type Version = Version;
    type PalletInfo = PalletInfo;
    type AccountData = pallet_balances::AccountData<Balance>;
    type OnNewAccount = ();
    type OnKilledAccount = ();
    type SystemWeightInfo = ();
    type SS58Prefix = SS58Prefix;
    type OnSetCode = ();
    type MaxConsumers = ConstU32<16>;
}

parameter_types! {
    /// BABE epoch duration in slots (= blocks at 6 s/slot).
    /// Aligned with SessionPeriod so epoch boundary = session boundary.
    ///
    /// A full epoch is ~24 h. The `testnet-fast-epoch` feature shortens it to
    /// ~30 min so a session rotation can actually be observed on a testnet;
    /// verifying one otherwise takes a day. The feature is off by default so the
    /// mainnet epoch length cannot change by accident.
    pub const BabeEpochDuration: u64 = if cfg!(feature = "testnet-fast-epoch") {
        300 // ~30 min at 6 s/slot
    } else {
        14_400 // ~24 hours
    };
    /// Expected block time in milliseconds.
    pub const ExpectedBlockTime: u64 = 6000; // 6 seconds
    /// How long equivocation reports remain valid (10 epochs).
    pub const ReportLongevity: u64 =
        BabeEpochDuration::get() * 10;
}

/// Genesis epoch configuration for BABE.
/// c = (1, 4): each VRF slot has a 1-in-4 chance of being a primary slot.
/// PrimaryAndSecondaryVRFSlots: empty primary slots are filled by secondary
/// VRF winners, guaranteeing block liveness even with skewed PoUW weights.
pub const BABE_GENESIS_EPOCH_CONFIG: sp_consensus_babe::BabeEpochConfiguration =
    sp_consensus_babe::BabeEpochConfiguration {
        c: (1, 4),
        allowed_slots: sp_consensus_babe::AllowedSlots::PrimaryAndSecondaryVRFSlots,
    };

impl pallet_babe::Config for Runtime {
    type EpochDuration = BabeEpochDuration;
    type ExpectedBlockTime = ExpectedBlockTime;
    type EpochChangeTrigger = pallet_babe::ExternalTrigger;
    type DisabledValidators = Session;
    // M-5: `()` looks like a placeholder but is the SDK's real measured default —
    // pallet-babe mounts `default_weights.rs`, which implements `WeightInfo for ()`
    // with hand-calibrated constants (the sibling `weights.rs` is not mounted).
    type WeightInfo = ();
    // CONS-021 FIX: align with MaxValidators = 100 in staking/consensus pallets.
    type MaxAuthorities = ConstU32<100>;
    type MaxNominators = ConstU32<0>;
    type KeyOwnerProof = sp_session::MembershipProof;
    type EquivocationReportSystem =
        pallet_babe::EquivocationReportSystem<Self, Offences, Historical, ReportLongevity>;
}

impl pallet_grandpa::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    // M-5: `()` looks like a placeholder but is the SDK's real measured default —
    // pallet-grandpa mounts `default_weights.rs`, which implements
    // `WeightInfo for ()` with hand-calibrated constants.
    type WeightInfo = ();
    // CONS-021 FIX: align with MaxValidators = 100 in staking/consensus pallets.
    type MaxAuthorities = ConstU32<100>;
    type MaxNominators = ConstU32<0>;
    // CRYPTO-001 fix: retain 7 historical set IDs so GRANDPA equivocation
    // proofs from recent authority rotations can still be verified and slashed.
    type MaxSetIdSessionEntries = ConstU64<7>;
    type KeyOwnerProof = sp_session::MembershipProof;
    type EquivocationReportSystem =
        pallet_grandpa::EquivocationReportSystem<Self, Offences, Historical, ReportLongevity>;
}

// ── Equivocation / Offences infrastructure ───────────────────────────────────

/// Trivial full-identification: we have no Substrate-native staking, so the
/// identification payload carried in equivocation reports is just unit.
pub struct FullIdentificationOf;
impl sp_runtime::traits::Convert<AccountId, Option<()>> for FullIdentificationOf {
    fn convert(_: AccountId) -> Option<()> {
        Some(())
    }
}

impl pallet_authorship::Config for Runtime {
    type FindAuthor = pallet_session::FindAccountFromAuthorIndex<Self, Babe>;
    type EventHandler = ();
}

impl pallet_session::historical::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    type FullIdentification = ();
    type FullIdentificationOf = FullIdentificationOf;
}

/// Bridges `pallet_offences` reports into `pallet_belize_staking::slash_validator`.
///
/// When BABE or GRANDPA equivocation is detected and reported via `pallet_offences`,
/// this handler applies the computed slash fraction against the offending validator's
/// stake using the existing PoUW slashing infrastructure with `ConsensusViolation`.
pub struct BelizeSlashHandler;

impl
    sp_staking::offence::OnOffenceHandler<
        AccountId,
        pallet_session::historical::IdentificationTuple<Runtime>,
        Weight,
    > for BelizeSlashHandler
{
    fn on_offence(
        offenders: &[sp_staking::offence::OffenceDetails<
            AccountId,
            pallet_session::historical::IdentificationTuple<Runtime>,
        >],
        slash_fraction: &[Perbill],
        _session: sp_staking::SessionIndex,
    ) -> Weight {
        // CONS-031: one storage read to locate the stake (active validator or
        // pending unbond) plus up to three writes (stake record, lock, slash
        // counter) per offender. Returning `Weight::zero()` under-reported the
        // block that finalized the offence.
        let per_offender_weight = RocksDbWeight::get().reads_writes(3, 3);
        let mut total_weight = Weight::zero();

        for (detail, &fraction) in offenders.iter().zip(slash_fraction.iter()) {
            let (ref account, _) = detail.offender;
            // An offender who has already fully withdrawn has no stake left to
            // slash. That is not a chain failure — but it must be visible, since
            // an equivocation that costs the offender nothing is exactly what an
            // operator needs to see.
            if let Err(error) = pallet_belize_staking::Pallet::<Runtime>::slash_validator(
                account,
                fraction,
                pallet_belize_staking::SlashReason::ConsensusViolation,
            ) {
                log::warn!(
                    target: "runtime::offences",
                    "equivocation slash had no effect for {:?}: {:?}",
                    account,
                    error
                );
            }

            total_weight = total_weight.saturating_add(per_offender_weight);
        }

        total_weight
    }
}

impl pallet_offences::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    type IdentificationTuple = pallet_session::historical::IdentificationTuple<Runtime>;
    type OnOffenceHandler = BelizeSlashHandler;
}

// ── AR-2: pallet_session — Validator rotation ────────────────────────────────
//
// Before this fix all validator rotation lived in `pallet_belize_staking`
// storage but was never surfaced to BABE/GRANDPA, meaning the block-production
// authority set was frozen at genesis.  Adding `pallet_session` bridges the two
// layers so that:
//  1. When a validator calls `join_validators` / `leave_validators` the new set
//     is queued for the next BABE epoch boundary.
//  2. At each BABE epoch boundary `BelizeSessionManager::new_session` reads
//     the live `Validators` map and returns the updated authority list.
//  3. BABE rotates its VRF authority set; GRANDPA rotates its voter set.
//  4. Compromised keys can be rotated via `Session::set_keys` without a runtime
//     upgrade (fixing the key-rotation gap identified in AR-2).

/// Bridges `pallet_belize_staking` to `pallet_session`.
///
/// `new_session` is called by `pallet_session` at each epoch boundary. It reads
/// the live validator set from `pallet_belize_staking::Validators` when the
/// Belize staking set is populated, otherwise it keeps the current session
/// validators so BABE still receives its external epoch-change trigger.
pub struct BelizeSessionManager;

impl pallet_session::SessionManager<AccountId> for BelizeSessionManager {
    fn new_session(_session_index: u32) -> Option<Vec<AccountId>> {
        // CONS-009 FIX: bound the validator set enumeration so a bloated staking map
        // cannot cause unbounded heap growth or block production stalls at session rotation.
        let staking_validators: Vec<AccountId> =
            pallet_belize_staking::Validators::<Runtime>::iter_keys()
                .take(100)
                .collect();

        // Pre-SESSION-1 FIX: only validators holding session keys may be returned.
        // `pallet_session` silently drops every validator whose `NextKeys` entry is
        // absent while it builds `QueuedKeys`. If that empties the queue, BABE
        // announces a next epoch with zero authorities, after which no slot is ever
        // claimable again and block production stops permanently. Filtering here
        // means an empty queue can only coincide with an empty current authority
        // set, which the fallback below already handles.
        let mut keyless = 0u32;
        let validators: Vec<AccountId> = staking_validators
            .into_iter()
            .filter(|account| {
                let keyed = pallet_session::NextKeys::<Runtime>::contains_key(account);
                if !keyed {
                    keyless = keyless.saturating_add(1);
                }
                keyed
            })
            .collect();

        if keyless > 0 {
            log::error!(
                target: "runtime::session",
                "BelizeSessionManager: {} staking validator(s) have no session keys and were \
                 excluded from the queued authority set. They cannot author until they call \
                 Session::set_keys. Keeping this set non-empty is what prevents the empty-\
                 authority BABE epoch that halts block production.",
                keyless
            );
        }

        if validators.is_empty() {
            let current_validators = pallet_session::Pallet::<Runtime>::validators();
            if current_validators.is_empty() {
                None
            } else {
                Some(current_validators)
            }
        } else {
            Some(validators)
        }
    }

    fn end_session(_end_index: u32) {}

    fn start_session(_start_index: u32) {
        inject_pouw_weights();
    }
}

/// Override BABE authority weights with PoUW quality scores.
///
/// Called in `start_session` AFTER `pallet_babe::OneSessionHandler`
/// has set `weight = 1` for every authority.  Rewrites `Authorities`
/// and `NextAuthorities` so each validator's VRF winning probability
/// is proportional to their `quality_score` (range 1–100).
///
/// S6-1 FIX: quality_score is NO LONGER used for BABE weights.
/// All validators receive equal weight (1) until ZK proof infrastructure
/// exists to verify model quality cryptographically (see PoUW Risk
/// Assessment §6). quality_score is still recorded and used for
/// reward calculation only, where gaming has economic (not consensus
/// safety) consequences.
fn inject_pouw_weights() {
    let babe_key_type = KeyTypeId(*b"babe");

    // Current epoch authorities
    let mut current = pallet_babe::Authorities::<Runtime>::get().into_inner();
    for (id, w) in current.iter_mut() {
        if let Some(_acct) =
            pallet_session::Pallet::<Runtime>::key_owner(babe_key_type, id.as_ref())
        {
            // S6-1: Equal BABE weights — quality_score decoupled from
            // consensus slot selection to prevent PoUW gaming attacks.
            *w = 1;
        }
    }
    // CONS-022 / P0-15 FIX: Refuse to silently truncate validators.
    // If the list exceeds MaxAuthorities, truncate explicitly and log error.
    let max_auths =
        <<Runtime as pallet_babe::Config>::MaxAuthorities as frame_support::traits::Get<u32>>::get()
            as usize;
    if current.len() > max_auths {
        log::error!(
            target: "consensus",
            "inject_pouw_weights: current authority list ({}) exceeds MaxAuthorities ({}); \
             truncating to fit — investigate session manager (P0-15)",
            current.len(), max_auths
        );
        current.truncate(max_auths);
    }
    pallet_babe::Authorities::<Runtime>::put(
        frame_support::WeakBoundedVec::try_from(current).expect("truncated to MaxAuthorities; qed"),
    );

    // Queued next-epoch authorities
    let mut next = pallet_babe::NextAuthorities::<Runtime>::get().into_inner();
    for (id, w) in next.iter_mut() {
        if let Some(_acct) =
            pallet_session::Pallet::<Runtime>::key_owner(babe_key_type, id.as_ref())
        {
            // S6-1: Equal BABE weights for next epoch too.
            *w = 1;
        }
    }
    // CONS-022 / P0-15 FIX (next epoch): same truncation guard for queued authority list.
    if next.len() > max_auths {
        log::error!(
            target: "consensus",
            "inject_pouw_weights: next authority list ({}) exceeds MaxAuthorities ({}); \
             truncating to fit — investigate session manager (P0-15)",
            next.len(), max_auths
        );
        next.truncate(max_auths);
    }
    pallet_babe::NextAuthorities::<Runtime>::put(
        frame_support::WeakBoundedVec::try_from(next).expect("truncated to MaxAuthorities; qed"),
    );
}

impl pallet_session::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    type ValidatorId = AccountId;
    /// Identity conversion: AccountId is already the ValidatorId.
    type ValidatorIdOf = sp_runtime::traits::ConvertInto;
    /// End sessions exactly when BABE expects an external epoch-change digest.
    type ShouldEndSession = Babe;
    type NextSessionRotation = Babe;
    /// Read validator set from BelizeChain staking pallet.
    type SessionManager = BelizeSessionManager;
    /// Let session keys (BABE + GRANDPA) drive the authority rotation.
    type SessionHandler =
        <opaque::SessionKeys as sp_runtime::traits::OpaqueKeys>::KeyTypeIdProviders;
    type Keys = opaque::SessionKeys;
    type WeightInfo = pallet_session::weights::SubstrateWeight<Runtime>;
    /// CONS-023 FIX: disable misbehaving validators up to 1/3 of active set,
    /// re-enabling lowest-severity offender when the limit is reached.
    type DisablingStrategy = pallet_session::disabling::UpToLimitWithReEnablingDisablingStrategy;
    /// Balances pallet handles key-deposit holds.
    type Currency = Balances;
    /// Zero deposit required for session keys on a permissioned chain.
    type KeyDeposit = ConstU128<0>;
}

impl pallet_timestamp::Config for Runtime {
    type Moment = u64;
    type OnTimestampSet = Babe;
    type MinimumPeriod = ConstU64<3000>;
    // S5-5 FIX: use calibrated weights instead of placeholder ()
    type WeightInfo = pallet_timestamp::weights::SubstrateWeight<Runtime>;
}

pub const EXISTENTIAL_DEPOSIT: u128 = 1_000_000_000; // 0.001 DALLA

impl pallet_balances::Config for Runtime {
    type MaxLocks = ConstU32<50>;
    type MaxReserves = ConstU32<50>;
    type ReserveIdentifier = [u8; 8];
    type Balance = Balance;
    type RuntimeEvent = RuntimeEvent;
    type DustRemoval = ();
    type ExistentialDeposit = ConstU128<EXISTENTIAL_DEPOSIT>;
    type AccountStore = System;
    type WeightInfo = pallet_balances::weights::SubstrateWeight<Runtime>;
    type FreezeIdentifier = RuntimeFreezeReason;
    type MaxFreezes = ConstU32<50>;
    type RuntimeHoldReason = RuntimeHoldReason;
    type RuntimeFreezeReason = RuntimeFreezeReason;
    type DoneSlashHandler = ();
}

// DOS-007 FIX: Congestion-responsive fee adjustment via TargetedFeeAdjustment.
// Fees increase when blocks are >25% full and decrease when below,
// preventing sustained spam at fixed cost.
parameter_types! {
    pub const TargetBlockFullness: Perquintill = Perquintill::from_percent(25);
    pub AdjustmentVariable: Multiplier = Multiplier::from_rational(75, 1_000_000);
    pub MinimumMultiplier: Multiplier = Multiplier::from_rational(1, 10);
    pub MaximumMultiplier: Multiplier = Multiplier::from_rational(10, 1);
}

impl pallet_transaction_payment::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    type OnChargeTransaction = FungibleAdapter<Balances, ()>;
    type OperationalFeeMultiplier = ConstU8<5>;
    type WeightToFee = IdentityFee<Balance>;
    type LengthToFee = IdentityFee<Balance>;
    type FeeMultiplierUpdate = TargetedFeeAdjustment<
        Self,
        TargetBlockFullness,
        AdjustmentVariable,
        MinimumMultiplier,
        MaximumMultiplier,
    >;
    type WeightInfo = pallet_transaction_payment::weights::SubstrateWeight<Runtime>;
}

// CONS-004: pallet_sudo provides root-level dispatch for testnet bootstrapping.
// Included unconditionally during testnet phase; will be gated or removed before mainnet.
impl pallet_sudo::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    type RuntimeCall = RuntimeCall;
    type WeightInfo = pallet_sudo::weights::SubstrateWeight<Runtime>;
}

// ==================== GEM SMART CONTRACT PLATFORM ====================
// Configuration for pallet-contracts (ink! smart contract execution)
// This enables the GEM smart contract ecosystem for BelizeChain

// Constants for smart contract limits
parameter_types! {
    pub const DepositPerItem: Balance = DOLLARS; // 1 DALLA per storage item
    pub const DepositPerByte: Balance = DOLLARS / 10_000; // 0.0001 DALLA per byte
    pub const DefaultDepositLimit: Balance = 1_000 * DOLLARS; // 1000 DALLA max deposit
    pub const MaxCodeLen: u32 = 128 * 1024; // 128 KB max contract code size (reduced for CallStack safety)
    pub const MaxStorageKeyLen: u32 = 128; // 128 bytes max storage key length
    pub DeletionQueueDepth: u32 = 128;
    pub Schedule: pallet_contracts::Schedule<Runtime> = Default::default();
    pub CodeHashLockupDepositPercent: Perbill = Perbill::from_percent(0);
    pub MaxDelegateDependencies: u32 = 32;
}

impl pallet_contracts::Config for Runtime {
    type Time = Timestamp;
    type Randomness = pallet_babe::RandomnessFromOneEpochAgo<Runtime>;
    type Currency = Balances;
    type RuntimeEvent = RuntimeEvent;
    type RuntimeCall = RuntimeCall;
    type CallFilter = ContractCallFilter;
    type DepositPerItem = DepositPerItem;
    type DepositPerByte = DepositPerByte;
    type DefaultDepositLimit = DefaultDepositLimit;
    type CallStack = [pallet_contracts::Frame<Self>; 5];
    type WeightPrice = pallet_transaction_payment::Pallet<Self>;
    type WeightInfo = pallet_contracts::weights::SubstrateWeight<Self>;
    type ChainExtension = ();
    type Schedule = Schedule;
    type AddressGenerator = pallet_contracts::DefaultAddressGenerator;
    type MaxCodeLen = MaxCodeLen;
    type MaxStorageKeyLen = MaxStorageKeyLen;
    type MaxTransientStorageSize = ConstU32<262_144>; // 256 KB transient storage
    type UnsafeUnstableInterface = ConstBool<false>;
    type UploadOrigin = frame_system::EnsureSigned<AccountId>;
    type InstantiateOrigin = frame_system::EnsureSigned<AccountId>;
    type MaxDebugBufferLen = ConstU32<262_144>; // 256 KB debug buffer
    type RuntimeHoldReason = RuntimeHoldReason;
    type Migrations = ();
    type CodeHashLockupDepositPercent = CodeHashLockupDepositPercent;
    type MaxDelegateDependencies = MaxDelegateDependencies;
    type Debug = ();
    type Environment = ();
    type ApiVersion = ();
    type Xcm = ();
}

// ==================== OPERATIONAL PRIMITIVES ====================
// Atomic batching, delegated accounts, and account-level multisig.
//
// `pallet-utility` was previously absent, so multi-step operations (funding a
// council roster and seating it, for instance) had to go out as separate
// extrinsics with no atomicity. `pallet-proxy` lets a hot key act with a scoped,
// filterable subset of a cold key's authority, and `pallet-multisig` provides
// account-level n-of-m approval.
//
// NOTE: `pallet-multisig` is *account-level* multi-signature. It is NOT the
// governance mechanism - `GovernanceCouncilMajority` still gates treasury
// operations and is unaffected by this pallet.

/// Call filter for a proxy. `Any` is unrestricted; `NonTransfer` mirrors the
/// Polkadot semantic of "everything except balance transfers".
#[derive(
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Encode,
    Decode,
    DecodeWithMemTracking,
    Debug,
    TypeInfo,
    MaxEncodedLen,
    Default,
)]
pub enum ProxyType {
    /// Everything except balance transfers and contract calls.
    #[default]
    NonTransfer,
    /// Unrestricted. Only grant to a fully-trusted proxy.
    Any,
    /// Governance participation only.
    Governance,
    /// Staking / validator operations only.
    Staking,
}

impl frame_support::traits::InstanceFilter<RuntimeCall> for ProxyType {
    fn filter(&self, c: &RuntimeCall) -> bool {
        match self {
            ProxyType::Any => true,
            ProxyType::NonTransfer => {
                !matches!(c, RuntimeCall::Balances(..) | RuntimeCall::Contracts(..))
            }
            ProxyType::Governance => matches!(
                c,
                RuntimeCall::Governance(..)
                    | RuntimeCall::GovernanceCouncil(..)
                    | RuntimeCall::TechnicalCouncil(..)
            ),
            ProxyType::Staking => matches!(c, RuntimeCall::Staking(..)),
        }
    }

    fn is_superset(&self, other: &Self) -> bool {
        match (self, other) {
            (ProxyType::Any, _) => true,
            (_, ProxyType::Any) => false,
            (a, b) => a == b,
        }
    }
}

parameter_types! {
    /// Base deposit for registering a proxy.
    pub const ProxyDepositBase: Balance = DOLLARS;
    /// Additional deposit per proxied call.
    pub const ProxyDepositFactor: Balance = DOLLARS / 10;
    /// Maximum proxies an account may register.
    pub const MaxProxies: u32 = 32;
    /// Maximum outstanding proxy announcements.
    pub const MaxPending: u32 = 32;
    pub const AnnouncementDepositBase: Balance = DOLLARS;
    pub const AnnouncementDepositFactor: Balance = DOLLARS / 10;
    /// Base deposit for a multisig.
    pub const MultisigDepositBase: Balance = DOLLARS / 2;
    /// Additional deposit per multisig signatory.
    pub const MultisigDepositFactor: Balance = DOLLARS / 100;
    /// Maximum signatories in a single multisig.
    pub const MaxSignatories: u32 = 16;
}

impl pallet_utility::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    type RuntimeCall = RuntimeCall;
    type PalletsOrigin = OriginCaller;
    type WeightInfo = pallet_utility::weights::SubstrateWeight<Runtime>;
}

impl pallet_multisig::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    type RuntimeCall = RuntimeCall;
    type Currency = Balances;
    type DepositBase = MultisigDepositBase;
    type DepositFactor = MultisigDepositFactor;
    type MaxSignatories = MaxSignatories;
    type WeightInfo = pallet_multisig::weights::SubstrateWeight<Runtime>;
    type BlockNumberProvider = System;
}

impl pallet_proxy::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    type RuntimeCall = RuntimeCall;
    type Currency = Balances;
    type ProxyType = ProxyType;
    type ProxyDepositBase = ProxyDepositBase;
    type ProxyDepositFactor = ProxyDepositFactor;
    type MaxProxies = MaxProxies;
    type WeightInfo = pallet_proxy::weights::SubstrateWeight<Runtime>;
    type MaxPending = MaxPending;
    type CallHasher = BlakeTwo256;
    type AnnouncementDepositBase = AnnouncementDepositBase;
    type AnnouncementDepositFactor = AnnouncementDepositFactor;
    type BlockNumberProvider = System;
}

// BelizeChain Configuration Parameters
parameter_types! {
    pub const TreasuryPalletId: PalletId = PalletId(*b"py/trsry");
    pub const CommunityTreasuryPalletId: PalletId = PalletId(*b"py/comty");
    pub const IdentityPalletId: PalletId = PalletId(*b"py/ident");
    pub const PayrollPalletId: PalletId = PalletId(*b"py/payrl");
    pub const BelizeXPalletId: PalletId = PalletId(*b"py/bzdex");
    /// P1-08: limit-order escrow. Separate from `BelizeXPalletId` on purpose —
    /// the pool account's balance feeds the AMM curve, so escrow held there
    /// would be priced into every swap.
    pub const BelizeXOrderEscrowPalletId: PalletId = PalletId(*b"py/bzord");
    /// Holds the standing bid of an open NFT auction.
    ///
    /// Separate from `TreasuryPalletId` because these funds belong to bidders,
    /// not to the protocol, and separate from the quantum pallet's job-fee
    /// account because that balance is not a settlement pot.
    pub const QuantumAuctionEscrowPalletId: PalletId = PalletId(*b"py/qauct");
    pub const MaxDallaSupply: Balance = 501_000_000_000 * DOLLARS; // 501 billion DALLA (12 decimals)
    pub const MinValidatorStake: Balance = pallet_belize_staking::MIN_VALIDATOR_STAKE; // 1,000 DALLA (12 decimals)
    pub const BaseReward: Balance = DOLLARS; // 1 DALLA per PoUW epoch (not per block)
    pub const EpochDuration: BlockNumber = 14_400; // ~24 hours
    pub const MinimumDeposit: Balance = 10 * DOLLARS; // 10 DALLA
    pub const VotingPeriod: BlockNumber = 7_200; // ~12 hours
    pub const LaunchPeriod: BlockNumber = 14_400; // ~24 hours

    // ── Phase 1 governance structural constants ──────────────────────────────
    /// Maximum consecutive terms before a mandatory break (1B — consecutive term cap).
    pub const MaxConsecutiveTerms: u8 = 2;
    /// Maximum number of extensions for permanent-role members (1C).
    pub const MaxPermanentTermExtensions: u8 = 3;
    /// Minimum blocks between successive proposals from the same account (1D).
    /// Default: 43,200 blocks ≈ 3 days at 6 s/block.
    pub const ProposalCooldown: BlockNumber = 43_200;
    /// Enactment delay for Constitutional proposals: 201,600 blocks ≈ 14 days (1E).
    pub const EnactmentPeriodConstitutional: BlockNumber = 201_600;
    /// Enactment delay for Economic proposals: 100,800 blocks ≈ 7 days (1E).
    pub const EnactmentPeriodEconomic: BlockNumber = 100_800;
    /// Enactment delay for Standard / Technical / Community proposals: 50,400 ≈ 3.5 days (1E).
    pub const EnactmentPeriodStandard: BlockNumber = 50_400;

    // ── Phase 2 economic fairness constants ───────────────────────────────────
    /// PalletId for the public-goods treasury (Phase 2C).
    pub const PublicGoodsPalletId: PalletId = PalletId(*b"bz/pubgd");
    /// Percentage of annual inflation routed to the public-goods treasury (Phase 2C).
    /// 10 = 10% of inflation; remaining 90% goes to main treasury.
    pub const PublicGoodsRoutingPercent: u8 = 10;
    /// Enable quadratic voting (Phase 2A). Governance can disable by proposing a runtime upgrade.
    pub const QuadraticVotingEnabled: bool = true;
    /// Hard ceiling on any account's vote weight regardless of stake (Phase 2A).
    pub const MaxVotingUnits: u32 = 10_000;
    /// How many DALLA tokens equal 1 vote unit for QV calculation (Phase 2A).
    /// 100 DALLA = 100 * DOLLARS (12 decimal places).
    pub const StakeUnitSize: Balance = 100 * DOLLARS;
    /// Balance threshold above which an account is considered a "large holder" (Phase 2B).
    /// 50,000 DALLA.
    pub const LargeHolderStakeThreshold: Balance = 50_000 * DOLLARS;
    /// Minimum governance participation rate (%) required for large holders
    /// before a 50% voting-weight penalty is applied (Phase 2B).
    pub const LargeHolderMinParticipationRate: u8 = 30;

    // ── Conviction locks ─────────────────────────────────────────────────────
    /// Base bond reserved per conviction level. One `StakeUnitSize` (100 DALLA)
    /// keeps the bond denominated in the same unit as stake-derived weight:
    /// level 1 = 100, level 2 = 500, level 3 = 2,000 DALLA.
    pub const ConvictionBondBase: Balance = 100 * DOLLARS;
    /// Conviction level 1 lock: ~7 days at 6-second blocks.
    pub const ConvictionLockShort: BlockNumber = 100_800;
    /// Conviction level 2 lock: ~30 days at 6-second blocks.
    pub const ConvictionLockMedium: BlockNumber = 432_000;
    /// Conviction level 3 lock: ~90 days at 6-second blocks.
    pub const ConvictionLockLong: BlockNumber = 1_296_000;

    // ── Phase 3 oracle plurality + SRS attestation constants ─────────────────────
    /// Minimum distinct oracle operators whose KYC submissions must agree
    /// before identity data is committed on-chain (Phase 3A).
    pub const MinOracleAgreement: u32 = 3;
    /// Minimum distinct oracle attestations required before high-value SRS
    /// activities (ProposalApproved / CouncilMembership) are accepted
    /// from a self-reporting user (Phase 3B).
    pub const MinAttestationsRequired: u32 = 2;

    // ── Phase 4C: Exit right ──────────────────────────────────────────────────
    /// Validity period for exit proofs (~30 days at 6 s/block).
    pub const ExitProofValidity: BlockNumber = 432_000;

    // ── CONS-029: Emergency veto window ──────────────────────────────────────
    /// 24-hour veto window for emergency declarations (~14,400 blocks at 6 s/block).
    pub const EmergencyVetoWindow: BlockNumber = 14_400;

    // ── CONS-030: Action-type timelocks ──────────────────────────────────────
    /// 7-day minimum timelock for runtime upgrade proposals.
    pub const RuntimeUpgradeMinTimelock: BlockNumber = 100_800;
    /// 48-hour minimum timelock for parameter change proposals.
    pub const ParameterChangeMinTimelock: BlockNumber = 28_800;

    // ── S5-4: Treasury per-period spend cap ──────────────────────────────
    /// Maximum cumulative treasury spend per period.
    /// 500,000 DALLA per 24-hour period (12 decimals).
    pub const MaxTreasurySpendPerPeriod: Balance = 500_000_000_000_000_000;
    /// Length of each treasury spending period: 14,400 blocks (~24h at 6s/block).
    pub const TreasurySpendPeriod: BlockNumber = 14_400;

    // ── S6-2: Domain contribution per-epoch cap ─────────────────────────
    /// Maximum domain contributions a single validator can record per epoch.
    pub const MaxDomainContributionsPerEpoch: u32 = 100;

    // ── Phase 5A: Behavior flag cooldown ─────────────────────────────────────
    /// Cooldown length imposed on a flagged account (~24 h at 6 s/block).
    pub const BehaviorCooldownBlocks: BlockNumber = 14_400;

    // ── Phase 5B: Wellbeing treasury ──────────────────────────────────────────
    /// PalletId for the wellbeing sub-treasury (Phase 5B).
    pub const WellbeingPalletId: PalletId = PalletId(*b"bz/wlbng");
    /// Percentage of the public-goods annual inflation carved to wellbeing treasury.
    /// 10 = 10% of the PG share (= 1% of total annual inflation at default settings).
    pub const WellbeingFundPercent: u8 = 10;

    // ── Phase 5C: Content moderation thresholds ────────────────────────────────
    /// Unique community flags needed to auto-queue content for review.
    pub const ModerationFlagThreshold: u32 = 5;
    /// Nawal risk score above which content is auto-queued (0–100).
    pub const ModerationNawalAutoQueueScore: u8 = 50;

    pub const MinimumPayment: Balance = DOLLARS; // 1 DALLA
    pub const MinBridgeAmount: Balance = 50 * DOLLARS; // 50 DALLA
    pub const BridgeFeeRate: u32 = 80; // 0.8% (80 basis points)
    pub const PQSignatureThreshold: u32 = 3; // 3 of 5 validators
    pub const InteroperabilityPalletId: PalletId = PalletId(*b"bz/intop");
}

// Treasury account — derived deterministically from TreasuryPalletId
pub struct TreasuryAccount;
impl Get<AccountId> for TreasuryAccount {
    fn get() -> AccountId {
        TreasuryPalletId::get().into_account_truncating()
    }
}

// Community treasury account (10% of treasury for community proposals)
pub struct CommunityTreasuryAccount;
impl Get<AccountId> for CommunityTreasuryAccount {
    fn get() -> AccountId {
        CommunityTreasuryPalletId::get().into_account_truncating()
    }
}

// Public-goods treasury — receives Phase 2C inflation routing.
// Governed separately from the main treasury via governance proposals.
pub struct PublicGoodsTreasuryAccount;
impl Get<AccountId> for PublicGoodsTreasuryAccount {
    fn get() -> AccountId {
        PublicGoodsPalletId::get().into_account_truncating()
    }
}

// Wellbeing treasury — Phase 5B carved from public-goods inflation share.
// Funded via annual inflation routing and `WellbeingFunding` governance proposals.
pub struct WellbeingTreasuryAccount;
impl Get<AccountId> for WellbeingTreasuryAccount {
    fn get() -> AccountId {
        WellbeingPalletId::get().into_account_truncating()
    }
}

// ==================== PHASE 0: MULTI-HOUSE GOVERNANCE COLLECTIVES ====================
//
// Three collectively-governed origin groups replace the single EnsureRoot / Sudo key
// that previously controlled all governance operations.
//
//   TechnicalCouncil (Instance1) — max 12 technical members; controls protocol-level
//     and security-sensitive origins (Oracle, Identity, AI Authority, Compliance).
//
//   GovernanceCouncil (Instance2) — max 32 members, maps to on-chain CouncilMembers;
//     controls democratic governance origins (Community, LandLedger, BNS, Mesh, BelizeX).
//
// SetMembersOrigin for both collectives is each house's own supermajority
// (see the Sudo-removal note on `pallet_collective::Config` below). It is no
// longer `EnsureRoot`-only: that was fine while genesis plus Sudo seeded the
// rosters, but once `Sudo` is deleted an `EnsureRoot`-only `SetMembersOrigin`
// would freeze both houses permanently, because this SDK's `set_members` has no
// collective-self fallback. Keeping members changeable is a precondition for
// removing Sudo at all.

parameter_types! {
    /// How long a motion stays open for voting before it expires.
    pub const TechnicalMotionDuration: BlockNumber = 5 * DAYS;   // 5 days
    pub const GovernanceMotionDuration: BlockNumber = 7 * DAYS;  // 7 days
    /// Max concurrent pending motions per collective.
    pub const TechnicalMaxProposals: u32 = 20;
    pub const GovernanceMaxProposals: u32 = 50;
    /// Member caps per collective.
    pub const TechnicalMaxMembers: u32 = 12;
    pub const GovernanceMaxMembers: u32 = 32;
    /// Max weight of a single collective proposal (75% of block weight).
    pub TechnicalMaxProposalWeight: Weight =
        Perbill::from_percent(75) * BlockWeights::get().max_block;
    pub GovernanceMaxProposalWeight: Weight =
        Perbill::from_percent(75) * BlockWeights::get().max_block;
}

type TechnicalCouncilInstance = pallet_collective::Instance1;
type GovernanceCouncilInstance = pallet_collective::Instance2;

impl pallet_collective::Config<TechnicalCouncilInstance> for Runtime {
    type RuntimeOrigin = RuntimeOrigin;
    type Proposal = RuntimeCall;
    type RuntimeEvent = RuntimeEvent;
    type MotionDuration = TechnicalMotionDuration;
    type MaxProposals = TechnicalMaxProposals;
    type MaxMembers = TechnicalMaxMembers;
    type DefaultVote = pallet_collective::PrimeDefaultVote;
    type WeightInfo = pallet_collective::weights::SubstrateWeight<Runtime>;
    // ── Sudo-removal readiness (P1-02) ───────────────────────────────────────
    // These three were `EnsureRoot`, which after `Sudo` is removed would leave
    // membership permanently frozen: this SDK's `pallet_collective::set_members`
    // requires `SetMembersOrigin` ONLY (frame/collective/src/lib.rs), with no
    // collective-self fallback, so Root would be the sole route forever.
    //
    // The alias keeps `EnsureRoot` inside its `EitherOfDiverse`, so this change is
    // strictly ADDITIVE: Root still works today, and the council path survives the
    // day Sudo is deleted. Each house renews its own roster rather than one house
    // controlling the other's composition.
    type SetMembersOrigin = TechnicalCouncilSuperMajority;
    /// A house may disapprove its own proposals once the bootstrap window closes.
    type DisapproveOrigin = TechnicalCouncilSuperMajority;
    /// As above: killing a proposal is a same-house action.
    type KillOrigin = TechnicalCouncilSuperMajority;
    /// No deposit/consideration required for collective proposals.
    type Consideration = ();
    type MaxProposalWeight = TechnicalMaxProposalWeight;
}

impl pallet_collective::Config<GovernanceCouncilInstance> for Runtime {
    type RuntimeOrigin = RuntimeOrigin;
    type Proposal = RuntimeCall;
    type RuntimeEvent = RuntimeEvent;
    type MotionDuration = GovernanceMotionDuration;
    type MaxProposals = GovernanceMaxProposals;
    type MaxMembers = GovernanceMaxMembers;
    type DefaultVote = pallet_collective::PrimeDefaultVote;
    type WeightInfo = pallet_collective::weights::SubstrateWeight<Runtime>;
    // ── Sudo-removal readiness (P1-02) — see the note on TechnicalCouncil above.
    type SetMembersOrigin = GovernanceCouncilSuperMajority;
    /// A house may disapprove its own proposals once the bootstrap window closes.
    type DisapproveOrigin = GovernanceCouncilSuperMajority;
    /// As above: killing a proposal is a same-house action.
    type KillOrigin = GovernanceCouncilSuperMajority;
    /// No deposit/consideration required for collective proposals.
    type Consideration = ();
    type MaxProposalWeight = GovernanceMaxProposalWeight;
}

// ── Origin type aliases ───────────────────────────────────────────────────────
// All origin types include an EnsureRoot fallback so that:
// 1. Sudo can bootstrap operations on dev / testnet chains.
// 2. `frame-benchmarking` can use `RawOrigin::Root` in benchmark harnesses.
// TODO: remove EnsureRoot fallback before mainnet launch.

parameter_types! {
    /// Default AccountId returned when Root bypasses a member-based origin check.
    /// Pallets discard this value; it exists only to satisfy the type system.
    pub RootAccountSuccess: AccountId = AccountId::new([0u8; 32]);
}

/// Any single member of TechnicalCouncil (low-risk admin operations), OR Root.
///
/// NOTE: this replaces `pallet_collective::EnsureMember`, whose membership branch
/// is unreachable for externally-signed calls — it only accepts the collective's
/// *internal* `RawOrigin::Member`, which `frame_system::ensure_signed` does not
/// recognise either. An origin built from it silently degrades "a council member
/// may call this" into "only Root may call this", and breaks any call that also
/// needs the acting account.
///
/// `Root` is still accepted (yielding [`RootAccountSuccess`]); pallets that only
/// need an authorisation gate discard that value.
pub struct SignedTechnicalCouncilMember;

impl frame_support::traits::EnsureOrigin<RuntimeOrigin> for SignedTechnicalCouncilMember {
    type Success = AccountId;

    fn try_origin(origin: RuntimeOrigin) -> Result<Self::Success, RuntimeOrigin> {
        match origin.clone().into() {
            Ok(frame_system::RawOrigin::Root) => Ok(RootAccountSuccess::get()),
            Ok(frame_system::RawOrigin::Signed(who)) => {
                if pallet_collective::Members::<Runtime, TechnicalCouncilInstance>::get()
                    .contains(&who)
                {
                    Ok(who)
                } else {
                    Err(origin)
                }
            }
            _ => Err(origin),
        }
    }

    /// Benchmarks need an origin guaranteed to pass this check. `Root` is
    /// accepted by `try_origin`, so it is the correct choice.
    ///
    /// Gated because the trait only declares this method under the benchmark
    /// feature.
    #[cfg(feature = "runtime-benchmarks")]
    fn try_successful_origin() -> Result<RuntimeOrigin, ()> {
        Ok(frame_system::RawOrigin::Root.into())
    }
}

/// A seated passport issuer, OR Root.
///
/// Residency is granted on passport evidence — that is the document that says
/// both who someone is and what they are to Belize. The authority that already
/// vouches for a passport is therefore the one that can record what it implies,
/// so a verification provider can attest the passport and set residency in the
/// same flow without a root action per citizen.
///
/// Root is kept deliberately: governance must be able to correct a wrong
/// determination even if every provider is de-seated, and a determination that
/// could never be undone would be worse than one that was wrong.
///
/// Deliberately **not** `SsnIssuers` or `BiometricIssuers`: those rungs prove
/// identity, not nationality or residence, and admitting them would let an
/// identity check silently grant land rights.
pub struct PassportIssuerOrRoot;

impl frame_support::traits::EnsureOrigin<RuntimeOrigin> for PassportIssuerOrRoot {
    type Success = AccountId;

    fn try_origin(origin: RuntimeOrigin) -> Result<Self::Success, RuntimeOrigin> {
        match origin.clone().into() {
            Ok(frame_system::RawOrigin::Root) => Ok(RootAccountSuccess::get()),
            Ok(frame_system::RawOrigin::Signed(who)) => {
                if pallet_belize_identity::PassportIssuers::<Runtime>::get().contains(&who) {
                    Ok(who)
                } else {
                    Err(origin)
                }
            }
            _ => Err(origin),
        }
    }

    #[cfg(feature = "runtime-benchmarks")]
    fn try_successful_origin() -> Result<RuntimeOrigin, ()> {
        Ok(frame_system::RawOrigin::Root.into())
    }
}

/// Any single *signed* member of TechnicalCouncil (low-risk admin operations), OR Root.
pub type TechnicalCouncilMember = SignedTechnicalCouncilMember;

/// Simple majority (>1/2) of TechnicalCouncil — standard technical decisions, OR Root.
pub type TechnicalCouncilMajority = EitherOfDiverse<
    EnsureRoot<AccountId>,
    EnsureProportionMoreThan<AccountId, TechnicalCouncilInstance, 1, 2>,
>;

/// Supermajority (>2/3) of TechnicalCouncil — sensitive compliance/security, OR Root.
pub type TechnicalCouncilSuperMajority = EitherOfDiverse<
    EnsureRoot<AccountId>,
    EnsureProportionMoreThan<AccountId, TechnicalCouncilInstance, 2, 3>,
>;

/// Three quarters (>=3/4) of TechnicalCouncil — emergency and critical actions, OR Root.
pub type TechnicalCouncilThreeQuarters = EitherOfDiverse<
    EnsureRoot<AccountId>,
    EnsureProportionAtLeast<AccountId, TechnicalCouncilInstance, 3, 4>,
>;

/// Simple majority (>1/2) of GovernanceCouncil — standard democratic decisions, OR Root.
pub type GovernanceCouncilMajority = EitherOfDiverse<
    EnsureRoot<AccountId>,
    EnsureProportionMoreThan<AccountId, GovernanceCouncilInstance, 1, 2>,
>;

/// Supermajority (>2/3) of GovernanceCouncil — sanctions and punitive actions, OR Root.
pub type GovernanceCouncilSuperMajority = EitherOfDiverse<
    EnsureRoot<AccountId>,
    EnsureProportionMoreThan<AccountId, GovernanceCouncilInstance, 2, 3>,
>;

/// Origin for monetary-authority actions — reserve attestation and minter
/// authorization on the economy pallet.
///
/// Accepts only the account that **both** monetary seats have agreed on
/// (`Governance::monetary_authority()`): the `FSCRepresentative` proposes, the
/// `CentralBankGovernor` approves, or the reverse. In practice that account is a
/// 2-of-2 `pallet_multisig`, so the two seats co-sign the resulting call through
/// `pallet_multisig`, which already enforces threshold and replay protection.
///
/// Deliberately **not** an `EitherOfDiverse` with `Root`, unlike the council
/// origins above. Those gate political decisions, where a root override is the
/// standard escape hatch. This gates the bBZD backing invariant, and a root
/// bypass would reinstate exactly the single-signature control that the two-seat
/// approval exists to remove. Root can still change this type through a runtime
/// upgrade — but that is a visible, ratified act, not a quiet extrinsic.
///
/// While no account has been approved, every monetary call fails closed with
/// `BadOrigin`. That is intended: an unconfigured monetary authority must not
/// behave like an unconstrained one.
pub struct MonetaryAuthorityOrigin;

impl frame_support::traits::EnsureOrigin<RuntimeOrigin> for MonetaryAuthorityOrigin {
    type Success = AccountId;

    fn try_origin(origin: RuntimeOrigin) -> Result<Self::Success, RuntimeOrigin> {
        // `RuntimeOrigin` is not `Copy`, and both failure paths need to hand it
        // back. Keep one clone for the rejections and consume the original.
        let rejected = origin.clone();
        let who = match frame_system::ensure_signed(origin) {
            Ok(who) => who,
            Err(_) => return Err(rejected),
        };
        match Governance::monetary_authority() {
            Some(authority) if authority == who => Ok(who),
            _ => Err(rejected),
        }
    }

    /// Benchmarks need an origin that passes, and the authority is set at
    /// runtime by two seats, so a benchmark cannot come by one honestly. Seed
    /// the account this origin signs as — the same effect `approve_monetary_
    /// authority` has — so the measured path is the success path rather than a
    /// `BadOrigin` rejection.
    #[cfg(feature = "runtime-benchmarks")]
    fn try_successful_origin() -> Result<RuntimeOrigin, ()> {
        use sp_runtime::traits::AccountIdConversion;

        let who: AccountId = frame_support::PalletId(*b"bz/mntry").into_account_truncating();
        pallet_belize_governance::MonetaryAuthority::<Runtime>::put(&who);
        Ok(RuntimeOrigin::signed(who))
    }
}

// ==================== END PHASE 0 COLLECTIVES ====================

/// Calls a contract account may dispatch through the runtime (M-6).
///
/// `pallet_contracts` dispatches contract calls as `Signed(contract_account)`,
/// and a contract account has no private key — the runtime is the only way it
/// can act. `Everything` is the Substrate template default, but it also means a
/// contract could reach any *signed-origin* extrinsic. Cross-contract calls
/// (including `Contracts::call`) are intentionally allowed — blocking them would
/// break `seal_call` — so this filter blocks only the administrative
/// `System`/`Sudo` variants. Every variant below is root-gated today, which makes
/// this defense in depth: it keeps the surface closed if an origin check is ever
/// relaxed.
pub struct ContractCallFilter;

impl frame_support::traits::Contains<RuntimeCall> for ContractCallFilter {
    fn contains(call: &RuntimeCall) -> bool {
        !matches!(
            call,
            RuntimeCall::Sudo(..)
                | RuntimeCall::System(
                    frame_system::Call::set_heap_pages { .. }
                        | frame_system::Call::set_code { .. }
                        | frame_system::Call::set_code_without_checks { .. }
                        | frame_system::Call::set_storage { .. }
                        | frame_system::Call::kill_storage { .. }
                        | frame_system::Call::kill_prefix { .. }
                        | frame_system::Call::authorize_upgrade { .. }
                        | frame_system::Call::authorize_upgrade_without_checks { .. }
                        | frame_system::Call::apply_authorized_upgrade { .. }
                )
        )
    }
}

// BelizeChain custom pallet configurations.
//
// All Belize-specific pallets below are wired to generated `SubstrateWeight`
// implementations. The remaining unit-weight assignments in this file are
// limited to Substrate consensus/system pallets (for example BABE/GRANDPA),
// not the Belize pallets called out here.

impl pallet_belize_economy::Config for Runtime {
    type Currency = Balances;
    type Treasury = TreasuryAccount;
    type UnixTime = Timestamp;
    type WeightInfo = pallet_belize_economy::SubstrateWeight<Runtime>;
    type MaxSupply = MaxDallaSupply;
    type GovernanceOrigin = GovernanceCouncilMajority;
    // Monetary actions (reserve attestation, minter authorization) need the FSC
    // and Central Bank seats to agree, not a council majority. See
    // `MonetaryAuthorityOrigin`.
    type MonetaryOrigin = MonetaryAuthorityOrigin;
    type Oracle = EconomyOracleProvider;
    type MaxMintPerBlock = ConstU32<3>;

    #[cfg(feature = "runtime-benchmarks")]
    fn seed_bench_kyc(account: &AccountId, level: u8) {
        bench_seed_kyc(account, level);
    }

    #[cfg(feature = "runtime-benchmarks")]
    fn seed_bench_merchant(account: &AccountId, category: u8) {
        bench_seed_merchant(account, category);
    }

    #[cfg(feature = "runtime-benchmarks")]
    fn seed_bench_presence(account: &AccountId) {
        bench_seed_presence(account);
    }
    // Phase 2C — progressive public-goods routing
    type PublicGoodsTreasury = PublicGoodsTreasuryAccount;
    type PublicGoodsRoutingPercent = PublicGoodsRoutingPercent;
    // Phase 5B — wellbeing sub-treasury carved from PG share
    type WellbeingTreasury = WellbeingTreasuryAccount;
    type WellbeingFundPercent = WellbeingFundPercent;
    // COMP-CRIT-1: FATF travel rule threshold (100 DALLA, 12 decimals)
    type TravelRuleThreshold = ConstU128<{ 100 * DOLLARS }>;
    // COMP-CRIT-2: Wire structuring detection via compliance pallet
    type ComplianceReporter = pallet_belize_compliance::Pallet<Runtime>;
    // The incentive applies to spending that physically happened in Belize.
    type Presence = Proximity;
    type TourismPresenceMaxAge = TourismPresenceMaxAge;
}

impl pallet_belize_identity::Config for Runtime {
    type Currency = Balances;
    type PalletId = IdentityPalletId;
    type Treasury = TreasuryAccount;
    /// EnsureRoot fallback is built into the TechnicalCouncilSuperMajority alias.
    type AdminOrigin = TechnicalCouncilSuperMajority;
    // Residency comes from passport evidence, so the seated passport issuer can
    // record it — that is what makes KYC/signup onboarding possible without a
    // root action per citizen. Root is still accepted so governance can correct
    // a determination when no provider is seated.
    type ResidencyOrigin = PassportIssuerOrRoot;
    type RevokeOrigin = TechnicalCouncilSuperMajority;
    type Oracle = IdentityOracleProvider;
    type MaxAccountsPerIdentity = ConstU32<5>;
    type MaxNameLen = ConstU32<64>;
    type MaxAnchorLen = ConstU32<128>;
    type MaxIssuerCount = ConstU32<10>;
    type KycValidityBlocks = ConstU32<1_051_200>; // ~2 years
    type KycGraceBlocks = ConstU32<14_400>; // ~1 day
    type MaxHistoryLen = ConstU32<100>;
    type WeightInfo = pallet_belize_identity::weights::SubstrateWeight<Runtime>;
}

impl pallet_belize_governance::Config for Runtime {
    type Currency = Balances;
    type Randomness = pallet_babe::RandomnessFromOneEpochAgo<Runtime>;
    type CouncilOrigin = TechnicalCouncilMajority;
    type CommunityOrigin = GovernanceCouncilMajority;
    type ComplianceProvider = GovernanceComplianceProvider;
    type CommunityParticipation = GovernanceCommunityProvider;
    type MinimumDeposit = MinimumDeposit;
    type VotingPeriod = VotingPeriod;
    type LaunchPeriod = LaunchPeriod;
    type WeightInfo = pallet_belize_governance::weights::SubstrateWeight<Runtime>;
    type MaxCandidatesPerElection = ConstU32<200>;

    #[cfg(feature = "runtime-benchmarks")]
    fn seed_bench_kyc(account: &AccountId, level: u8) {
        bench_seed_kyc(account, level);
    }
    // Phase 1 — governance structural fixes
    type MaxConsecutiveTerms = MaxConsecutiveTerms;
    type MaxPermanentTermExtensions = MaxPermanentTermExtensions;
    type ProposalCooldown = ProposalCooldown;
    type EnactmentPeriodConstitutional = EnactmentPeriodConstitutional;
    type EnactmentPeriodEconomic = EnactmentPeriodEconomic;
    type EnactmentPeriodStandard = EnactmentPeriodStandard;
    // Phase 2A — quadratic voting + vote-weight cap
    type QuadraticVotingEnabled = QuadraticVotingEnabled;
    type MaxVotingUnits = MaxVotingUnits;
    type StakeUnitSize = StakeUnitSize;
    // Phase 2B — wealth → responsibility
    type LargeHolderStakeThreshold = LargeHolderStakeThreshold;
    type LargeHolderMinParticipationRate = LargeHolderMinParticipationRate;
    // Phase 4C — exit right
    type ExitProofValidity = ExitProofValidity;
    // Phase 5A — behavior flag circuit breaker
    type BehaviorFlags = GovernanceBehaviorProvider;
    // Phase 6A — dual-house constitutional ratification
    type DualHouseProvider = DualHouseMembershipProvider;
    // Phase 6B — constitutional parameter lock admin
    // Bootstrap: TechnicalCouncilSuperMajority (2/3 threshold).
    // TODO: replace with compound dual-council origin before mainnet.
    type ConstitutionalAdminOrigin = TechnicalCouncilSuperMajority;
    // CONS-029 — emergency veto window
    type EmergencyVetoWindow = EmergencyVetoWindow;
    // CONS-030 — action-type timelocks
    type RuntimeUpgradeMinTimelock = RuntimeUpgradeMinTimelock;
    type ParameterChangeMinTimelock = ParameterChangeMinTimelock;
    // S5-4 — treasury per-period spend cap
    type MaxTreasurySpendPerPeriod = MaxTreasurySpendPerPeriod;
    type TreasurySpendPeriod = TreasurySpendPeriod;
    // P0-17 — minimum quorum floor (10%)
    type MinQuorumPercentage = ConstU8<10>;
    // H-3 FIX: runtime upgrades are applied by a GovernanceCouncil supermajority
    // once both houses ratify the pending code hash. `Root` (sudo) remains a
    // bootstrap/emergency bypass on testnet.
    type RuntimeUpgradeOrigin = GovernanceCouncilSuperMajority;
    // Conviction locks — bond + lock period per conviction level.
    type ConvictionBondBase = ConvictionBondBase;
    type ConvictionLockShort = ConvictionLockShort;
    type ConvictionLockMedium = ConvictionLockMedium;
    type ConvictionLockLong = ConvictionLockLong;
}

parameter_types! {
    pub const VerificationValidityBlocks: BlockNumber = 100_800; // ~1 week
}

impl pallet_belize_compliance::Config for Runtime {
    type Currency = Balances;
    type UnixTime = Timestamp;
    type ComplianceOrigin = TechnicalCouncilSuperMajority;
    type SanctionsOrigin = GovernanceCouncilSuperMajority;
    type TravelRuleThreshold = ConstU128<{ 100 * DOLLARS }>; // 100 DALLA
    type VerificationValidityPeriod = VerificationValidityBlocks;
    type MaxAuditRecords = ConstU32<1000>;
    type MaxSuspiciousActivityReports = ConstU32<500>;
    // COMP-CRIT-2: Structuring detection sliding window (~1 day at 6s blocks)
    type StructuringWindowBlocks = ConstU32<14_400>;
    type MaxTransactionWindowEntries = ConstU32<50>;
    type WeightInfo = pallet_belize_compliance::weights::SubstrateWeight<Runtime>;
    // COMP-SANC-ISO: Unified sanctions — delegate to identity pallet's oracle-based check
    type AccountSanctionsChecker = IdentitySanctionsChecker;
}

/// Bridges dual-source sanctions check into compliance (Identity + Oracle).
pub struct IdentitySanctionsChecker;
impl pallet_belize_compliance::AccountSanctionsChecker<AccountId> for IdentitySanctionsChecker {
    fn is_sanctioned(account: &AccountId) -> bool {
        providers::runtime_is_sanctioned(account)
    }
}

impl pallet_belize_staking::Config for Runtime {
    type Currency = Balances;
    type Randomness = pallet_babe::RandomnessFromOneEpochAgo<Runtime>;
    type Identity = StakingIdentityProvider;
    type OracleVerifier = StakingOracleVerifier;
    type MaxValidators = ConstU32<100>;
    type MinValidatorStake = MinValidatorStake;
    type BaseReward = BaseReward;
    type EpochDuration = EpochDuration;
    type UnbondingPeriod = ConstU32<14_400>; // ~24 hours at 6s blocks
    type MaxSupply = MaxDallaSupply;
    type WeightInfo = pallet_belize_staking::weights::SubstrateWeight<Runtime>;
    // Phase 4A — first-offense slash intercept via justice pallet
    type JusticeProvider = StakingJusticeProvider;
    // S6-2 — per-epoch domain contribution cap
    type MaxDomainContributionsPerEpoch = MaxDomainContributionsPerEpoch;
    // Session-key gate: a keyless validator is silently dropped by
    // `pallet_session` and can permanently empty BABE's authority set.
    type SessionKeys = StakingSessionKeyRegistry;
    // Phase 6 — joining the validator set scores as community participation.
    type CommunityParticipation = StakingCommunityParticipation;
}

impl pallet_belize_oracle::Config for Runtime {
    type OracleAdminOrigin = TechnicalCouncilMember;
    // P1-06: merchant verification grants tourism-tax benefits, so it needs a
    // council majority rather than the single-member `OracleAdminOrigin` above.
    type MerchantVerificationOrigin = TechnicalCouncilMajority;
    // AR-7: wire token transfer capability so oracle rewards are actually disbursed
    type Currency = Balances;
    type TreasuryAccount = TreasuryAccount;
    type MaxOperators = ConstU32<10>;
    type MaxDataStaleness = ConstU32<100>;
    type MinConsensusOperators = ConstU32<3>;
    // Phase 3A: minimum distinct oracle agreements for KYC plurality
    type MinOracleAgreement = MinOracleAgreement;
    // Phase 5A: behavior-flag cooldown length
    type BehaviorCooldownBlocks = BehaviorCooldownBlocks;
    // C-5 FIX: Configurable KYC/merchant expiry duration (1 year at 6s blocks)
    type ExpiryDurationBlocks = ConstU32<5_256_000>;
    // C-3 FIX: Maximum price deviation from existing feed (50% = 5000 basis points)
    type MaxPriceDeviation = ConstU32<5000>;
    type WeightInfo = pallet_belize_oracle::weights::SubstrateWeight<Runtime>;
}

impl pallet_belize_payroll::Config for Runtime {
    type Currency = Balances;
    type TimeProvider = Timestamp;
    type PalletId = PayrollPalletId;
    type MaxEmployees = ConstU32<10_000>;
    type MaxDeductions = ConstU32<10>;
    type MaxDepartments = ConstU32<100>;
    type MinimumPayment = MinimumPayment;
    type MaxSchedulesPerBlock = ConstU32<50>;
    // CRIT-3 FIX: Cap salary/bonus to 1,000,000 DALLA per payment
    type MaxPaymentAmount = ConstU128<{ 1_000_000 * DOLLARS }>;
    type VerifierOrigin = TechnicalCouncilMember;
    type Oracle = PayrollOracleProvider;
    type WeightInfo = pallet_belize_payroll::weights::SubstrateWeight<Runtime>;

    #[cfg(feature = "runtime-benchmarks")]
    fn seed_bench_kyc(account: &AccountId, level: u8) {
        Identity::bench_seed_kyc(account, level);
    }
}

impl pallet_belize_interoperability::Config for Runtime {
    type Currency = Balances;
    type Randomness = pallet_babe::RandomnessFromOneEpochAgo<Runtime>;
    type Time = Timestamp;
    type GovernanceOrigin = GovernanceCouncilMajority;
    type Treasury = TreasuryAccount;
    type Identity = InteroperabilityIdentityProvider;
    type MaxBridgeValidators = ConstU32<21>;
    type MinBridgeAmount = MinBridgeAmount;
    type BridgeFeeRate = BridgeFeeRate;
    type PQSignatureThreshold = PQSignatureThreshold;
    // Challenge period: 100 blocks ≈ 10 minutes at 6s block time (§4.4b)
    type ChallengePeriod = ConstU32<100>;
    type WeightInfo = pallet_belize_interoperability::weights::SubstrateWeight<Runtime>;
    type MaxBridgePerBlock = ConstU32<5>;

    #[cfg(feature = "runtime-benchmarks")]
    fn seed_bench_kyc(account: &AccountId, level: u8) {
        bench_seed_kyc(account, level);
    }
    #[cfg(feature = "runtime-benchmarks")]
    fn seed_bench_oracle_operator(account: &AccountId) {
        pallet_belize_oracle::OracleOperators::<Runtime>::insert(account, true);
    }
    // AR-6: ML-DSA-87 (NIST FIPS 204) post-quantum signature verifier.
    #[cfg(not(feature = "runtime-benchmarks"))]
    type PQVerifier = pallet_belize_interoperability::MLDsaVerifier;
    #[cfg(feature = "runtime-benchmarks")]
    type PQVerifier = pallet_belize_interoperability::PassthroughPQVerifier;
    type PalletId = InteroperabilityPalletId;
    // P0-1: Oracle-attested burn proof verification
    type OracleCheck = InteropOracleCheck;
    type MinOracleConfirmations = ConstU32<2>;
}

impl pallet_belize_belizex::Config for Runtime {
    type Currency = Balances;
    // P1-08: DALLA settles against `Balances`, bBZD against the economy pallet's
    // `BBZDBalances`. Before this the DEX moved DALLA for every asset label.
    type Assets = BelizeXAssetLedger;
    type Randomness = pallet_babe::RandomnessFromOneEpochAgo<Runtime>;
    type TradingFeeRate = ConstU32<30>; // 0.3%
    type TourismDiscountRate = ConstU32<50>; // 0.5% discount
    type MinLiquidityAmount = ConstU128<1_000_000_000_000>; // 1 DALLA
    type Kyc = BelizeXKycProvider;
    type ProtocolFeeToTreasuryBps = ConstU32<3000>; // 30% to treasury
    type Oracle = BelizeXOracleProvider;
    type MaxOracleDeviationBps = ConstU32<500>; // 5% max deviation from Oracle rate for bBZD trades
    type DexPalletId = BelizeXPalletId;
    type OrderEscrowPalletId = BelizeXOrderEscrowPalletId;
    type TourismOrigin = GovernanceCouncilMajority;
    type PairListingOrigin = TechnicalCouncilMajority;
    type Treasury = TreasuryAccount;
    type MaxOrdersPerAccount = ConstU32<100>; // 100 open limit orders per account
                                              // Per-side cap on the pair index that a future matching pass walks.
                                              // 256 x 2 sides keeps the worst-case match bounded at 512 order reads.
    type MaxOrdersPerPair = ConstU32<256>;
    type WeightInfo = pallet_belize_belizex::weights::SubstrateWeight<Runtime>;

    #[cfg(feature = "runtime-benchmarks")]
    fn seed_bench_kyc(account: &AccountId, level: u8) {
        bench_seed_kyc(account, level);
    }
}

impl pallet_belize_landledger::Config for Runtime {
    type Currency = Balances;
    type BelizeKyc = CommunityKycProvider;
    type GovernmentOrigin = GovernanceCouncilMajority;
    type SurveyorOrigin = TechnicalCouncilMember;
    type EnvironmentalOrigin = GovernanceCouncilMajority;
    type Oracle = LandLedgerOracleProvider;
    type Presence = Proximity;
    type TransferPresenceMaxAge = TransferPresenceMaxAge;
    type RegistrationDeposit = ConstU128<{ 100 * DOLLARS }>; // 100 DALLA
    type TransferTaxRate = ConstU32<10>; // 0.1%
    type MaxDescriptionLength = ConstU32<256>;
    type WeightInfo = pallet_belize_landledger::weights::SubstrateWeight<Runtime>;
    // 100 million DALLA — upper bound; governance can raise via runtime upgrade
    type MaxPropertyPrice = ConstU128<{ 100_000_000 * DOLLARS }>;

    #[cfg(feature = "runtime-benchmarks")]
    fn seed_bench_kyc(account: &AccountId, level: u8) {
        bench_seed_kyc(account, level);
    }

    #[cfg(feature = "runtime-benchmarks")]
    fn seed_bench_belizean(account: &AccountId) {
        pallet_belize_identity::ResidencyOf::<Runtime>::insert(
            account,
            pallet_belize_identity::Residency::Citizen,
        );
    }

    #[cfg(feature = "runtime-benchmarks")]
    fn seed_bench_presence(account: &AccountId) {
        bench_seed_presence(account);
    }
}

impl pallet_belize_consensus::Config for Runtime {
    type Currency = Balances;
    type Randomness = pallet_babe::RandomnessFromOneEpochAgo<Runtime>;
    type UnixTime = Timestamp;
    // CONS-006: AI-authority actions (`validate_ai_model`,
    // `start_consensus_round`, `finalize_consensus_round`) require a >2/3
    // TechnicalCouncil motion (or Root) — no single member can drive the
    // federated-AI round lifecycle alone.
    type AIAuthorityOrigin = TechnicalCouncilSuperMajority;
    type Staking = ConsensusStakingProvider;
    type MaxValidators = ConstU32<100>;
    type MinConsensusStake = ConstU128<{ 50 * DOLLARS }>; // 50 DALLA
    type MinModelQualityScore = ConstU32<60>; // Minimum 60% quality
    type ConsensusReward = ConstU128<{ 5 * DOLLARS }>; // 5 DALLA per epoch
    type WeightInfo = pallet_belize_consensus::weights::SubstrateWeight<Runtime>;
    type MaxSubmitPerBlock = ConstU32<3>;
    #[cfg(not(feature = "runtime-benchmarks"))]
    type PqVerifier = pallet_belize_consensus::RealPqVerifier;
    #[cfg(feature = "runtime-benchmarks")]
    type PqVerifier = pallet_belize_consensus::SizeOnlyPqVerifier;
    type ValidatorUnbondingPeriod = ConstU32<{ 28 * DAYS }>; // 28-day unbonding
}

impl pallet_belize_quantum::Config for Runtime {
    type Currency = Balances;
    type MaxActiveJobs = ConstU32<100>; // Maximum 100 concurrent quantum jobs
    type DallaPerQubit = ConstU128<1_000_000>; // 0.000001 DALLA per qubit
    type DallaPerShot = ConstU128<100_000>; // 0.0000001 DALLA per shot
    type NFTMintingFee = ConstU128<500_000_000_000>; // 0.5 DALLA to mint NFT
    type Treasury = TreasuryAccount; // Q-1 FIX: marketplace fees go to treasury
    type AuctionEscrow = QuantumAuctionEscrowPalletId;
    type WeightInfo = pallet_belize_quantum::weights::SubstrateWeight<Runtime>;
}

impl pallet_belize_community::Config for Runtime {
    type WeightInfo = pallet_belize_community::weights::SubstrateWeight<Runtime>;
    type Currency = Balances;

    #[cfg(feature = "runtime-benchmarks")]
    fn seed_bench_kyc(account: &AccountId, level: u8) {
        bench_seed_kyc(account, level);
    }
    type BelizeKyc = CommunityKycProvider; // Use wrapper with benchmark bypass
    type ProposalDepositPercentage = ConstU32<10>; // 10% deposit for proposals
    type EducationRewardAmount = ConstU128<{ 50 * DOLLARS }>; // 50 DALLA per module
    type ReferralRewardAmount = ConstU128<{ 100 * DOLLARS }>; // 100 DALLA referral bonus
    type CommunityVotingPeriod = ConstU32<{ 7 * DAYS }>; // 7-day voting period
    type CommunityTreasuryAccount = CommunityTreasuryAccount; // Community treasury
    type GovernanceOrigin = GovernanceCouncilMajority; // Governance can sanction
    type MaxTitleLength = ConstU32<128>; // Max 128 chars for title
    type MaxDescriptionLength = ConstU32<1024>; // Max 1024 chars for description
    type MaxParticipationHistory = ConstU32<100>; // Track 100 participation events
    type MaxSupply = MaxDallaSupply; // CM-1/CM-2 FIX: same supply cap as economy pallet
                                     // Phase 3B: SRS oracle attestation for high-value activities
    type MinAttestationsRequired = MinAttestationsRequired;
    type OracleAttestationOrigin = TechnicalCouncilMember;
    // C-1/X-1: Rate-limit permissionless SRS recalculations (~1 day)
    type SrsUpdateCooldown = ConstU32<{ DAYS }>;
    // AUDIT FIX: Minimum 10 voters required for community proposals
    type MinProposalVoters = ConstU32<10>;

    // `attest_participation` needs a *signed* technical council member, so the
    // benchmark seats the caller in the collective.
    #[cfg(feature = "runtime-benchmarks")]
    fn make_council_member(account: &AccountId) {
        pallet_collective::Members::<Runtime, TechnicalCouncilInstance>::put(sp_std::vec![
            account.clone()
        ]);
    }
}

parameter_types! {
    pub const BnsPalletId: PalletId = PalletId(*b"py/bznss");
}

// BNS treasury account — derived from BnsPalletId for deterministic addressing
pub struct BnsTreasuryAccount;
impl Get<AccountId> for BnsTreasuryAccount {
    fn get() -> AccountId {
        BnsPalletId::get().into_account_truncating()
    }
}

impl pallet_belize_bns::Config for Runtime {
    type Currency = Balances;
    type TimeProvider = Timestamp;
    type Treasury = BnsTreasuryAccount;
    type MaxDomainsPerAccount = ConstU32<100>; // Max 100 domains per account
    type MaxDomainLength = ConstU32<64>; // Max 64 chars for domain name
    type MaxTextRecords = ConstU32<20>; // Max 20 text records
    type MinDomainLength = ConstU32<3>; // Min 3 chars for domain
    type WeightInfo = pallet_belize_bns::weights::SubstrateWeight<Runtime>; // Use proper weight implementation
    type Identity = BnsIdentityProvider; // KYC integration
    type GovernanceOrigin = GovernanceCouncilMajority; // Governance for external domain verification
    type MaxContentVersions = ConstU32<50>; // CRIT-1 FIX: Cap content history per domain
    type MaxExpiriesPerBlock = ConstU32<64>; // Bounds the per-block hosting expiry sweep

    #[cfg(feature = "runtime-benchmarks")]
    fn seed_bench_kyc(account: &AccountId, level: u8) {
        bench_seed_kyc(account, level);
    }
}

impl pallet_belize_mesh::Config for Runtime {
    type Currency = Balances;
    type UnixTime = Timestamp;
    type Identity = MeshIdentityProviderImpl;
    type SignatureVerifier = pallet_belize_mesh::Sr25519MeshVerifier;
    type GovernanceOrigin = GovernanceCouncilMajority;
    type EmergencyOrigin = TechnicalCouncilThreeQuarters; // NEMO / government emergency authority
    type MaxMeshNodes = ConstU32<5_000>; // 5,000 Meshtastic nodes across Belize
    type MaxPendingMeshTx = ConstU32<1_000>; // 1,000 pending off-grid transactions
    type MaxActiveAlerts = ConstU32<50>; // 50 concurrent emergency alerts
                                         // Bounded NEMO registry: the accounts allowed to raise and resolve
                                         // emergency alerts from a signed origin.
    type MaxEmergencyAuthorities = ConstU32<100>;
    type MaxRelayProofsPerClaim = ConstU32<100>; // 100 relay proofs per reward claim
    type RelayRewardPerTransaction = ConstU128<{ DOLLARS / 10 }>; // 0.1 DALLA per tx relay
    type RelayRewardPerBlockHeader = ConstU128<{ 5 * DOLLARS / 100 }>; // 0.05 DALLA per block header
    type RelayRewardPerEmergencyAlert = ConstU128<{ 5 * DOLLARS / 10 }>; // 0.5 DALLA per emergency relay
    type NodeRegistrationDeposit = ConstU128<{ 10 * DOLLARS }>; // 10 DALLA deposit to register node
    type HeartbeatTimeout = ConstU32<{ 10 * MINUTES }>; // Node inactive after 10 minutes no heartbeat
    type MaxMeshTxPerBlock = ConstU32<200>; // Max 200 mesh transactions per block (DoS protection)
    type WeightInfo = pallet_belize_mesh::weights::SubstrateWeight<Runtime>;
}

parameter_types! {
    /// Longest presence attestation a witness may grant: 30 minutes.
    ///
    /// A tap is evidence of *now*, not a standing permission. A land transfer
    /// that needs presence must consume it within the same session, so a witness
    /// cannot issue a decade-long "this person is in Belize".
    pub const ProximityMaxAttestationTtl: BlockNumber = 30 * MINUTES;

    /// Witnesses need KYC level 2.
    ///
    /// Non-zero on purpose: an attestation is only worth what the witness has to
    /// lose, and an anonymous witness makes a false statement free.
    pub const ProximityMinWitnessKyc: u8 = 2;

    /// Subjects need KYC level 1, matching the bBZD transfer floor.
    pub const ProximityMinSubjectKyc: u8 = 1;

    /// How fresh a tourist's presence must be to claim the tourism incentive.
    ///
    /// Ten minutes: this is a counter transaction. A longer window would let one
    /// tap subsidise an afternoon of payments from elsewhere.
    pub const TourismPresenceMaxAge: BlockNumber = 10 * MINUTES;

    /// How fresh a land transfer's presence must be.
    ///
    /// The same session as the registry visit. Kept equal to the witness TTL ceiling
    /// rather than longer, because an attestation cannot outlive the window the
    /// witness was allowed to grant anyway.
    pub const TransferPresenceMaxAge: BlockNumber = ProximityMaxAttestationTtl::get();
}

/// Merchants that may witness an in-person tap.
///
/// Reuses the oracle's merchant registry, so a merchant whose certification has
/// lapsed stops being able to witness at the same moment it stops being eligible
/// for the tourism fee discount. One source of truth for "verified business".
pub struct ProximityMerchantRegistry;
impl pallet_belize_proximity::MerchantRegistry<AccountId> for ProximityMerchantRegistry {
    fn is_verified_merchant(merchant: &AccountId) -> bool {
        // `get_merchant_category` already applies the expiry check, so an
        // expired certification reads as absent rather than as a stale `Some`.
        Oracle::get_merchant_category(merchant).is_some()
    }
}

/// Mesh nodes that may witness a relay.
///
/// Requires an **active** node whose owner registered it. Location is checked at
/// registration by `pallet_belize_mesh::geo`, so the node was inside Belize's
/// bounding box when it was registered — see that module for what the box does
/// and does not prove.
pub struct ProximityMeshRegistry;
impl pallet_belize_proximity::MeshRegistry<AccountId> for ProximityMeshRegistry {
    fn is_belizean_mesh_witness(who: &AccountId) -> bool {
        Mesh::nodes_by_owner(who)
            .iter()
            .any(|node_id| match Mesh::mesh_nodes(node_id) {
                Some(node) => node.active,
                None => false,
            })
    }
}

/// Identity and sanctions for the proximity pallet.
pub struct ProximityIdentity;
impl pallet_belize_proximity::IdentityGate<AccountId> for ProximityIdentity {
    fn kyc_level(account: &AccountId) -> u8 {
        // `0` means "no usable identity", which is the correct reading of both a
        // missing record and an expired one — the oracle helper already treats
        // expiry as absence.
        match Oracle::get_kyc_level(account) {
            Some(pallet_belize_oracle::types::KycLevel::None) => 0,
            Some(pallet_belize_oracle::types::KycLevel::Basic) => 1,
            Some(pallet_belize_oracle::types::KycLevel::Enhanced) => 2,
            Some(pallet_belize_oracle::types::KycLevel::Full) => 3,
            None => 0,
        }
    }

    fn is_sanctioned(account: &AccountId) -> bool {
        Oracle::is_sanctioned(account)
    }
}

impl pallet_belize_proximity::Config for Runtime {
    type Merchants = ProximityMerchantRegistry;
    type Mesh = ProximityMeshRegistry;
    type Identity = ProximityIdentity;
    type MaxAttestationTtl = ProximityMaxAttestationTtl;
    type MinWitnessKyc = ProximityMinWitnessKyc;
    type MinSubjectKyc = ProximityMinSubjectKyc;
    type MaxAttestationsPerSubject = ConstU32<8>;
    type WeightInfo = pallet_belize_proximity::SubstrateWeight<Runtime>;
}

// =============================================================================
// Phase 4A: Justice Pallet Configuration
// Dispute resolution with mediator council and cooling-off rehabilitation.
// =============================================================================
parameter_types! {
    /// Bond required to open a dispute — prevents frivolous filings.
    pub const JusticeOpenDisputeBond: Balance = 100 * DOLLARS;   // 100 DALLA
    /// Cooling-off / rehabilitation period: ~90 days at 6 s/block.
    pub const JusticeCoolingOffPeriod: BlockNumber = 1_296_000;
}

impl pallet_belize_justice::Config for Runtime {
    type Currency = Balances;
    /// Governance council majority required for appeals (constitutional-grade).
    type GovernanceOrigin = GovernanceCouncilMajority;
    /// A *signed* technical council member can act as mediator, or Root.
    ///
    /// Previously this was `pallet_collective::EnsureMember`, which only accepts
    /// the collective's internal member origin — unreachable for signed calls, so
    /// no mediator could ever open a case. The benchmark also swapped in
    /// `EnsureSigned`, meaning it exercised an origin production never had.
    type MediatorOrigin = SignedTechnicalCouncilMember;
    type OpenDisputeBond = JusticeOpenDisputeBond;
    type CoolingOffPeriod = JusticeCoolingOffPeriod;
    type MaxMediators = ConstU32<20>;
    type AppealTimeout = ConstU32<{ 14 * DAYS }>; // 14 days to resolve appeals before auto-close
    type WeightInfo = pallet_belize_justice::weights::SubstrateWeight<Runtime>;

    // `MediatorOrigin` requires a *signed* technical council member, so the
    // benchmark seats the caller in the collective instead of weakening the
    // origin for benchmark builds.
    #[cfg(feature = "runtime-benchmarks")]
    fn make_mediator(account: &AccountId) {
        pallet_collective::Members::<Runtime, TechnicalCouncilInstance>::put(sp_std::vec![
            account.clone()
        ]);
    }
}

// =============================================================================
// Phase 4B: Whistleblower Pallet Configuration
// Pseudonymous reporting with tiered rewards held in escrow.
// =============================================================================
parameter_types! {
    /// Bond required to submit a report — slashed if report is dismissed as bad-faith.
    pub const WhistleblowerReportBond: Balance = 10 * DOLLARS;      // 10 DALLA
    /// Reward paid to a verified fraud reporter (e.g. false KYC attestation).
    pub const WhistleblowerFraudReward: Balance = 2_000 * DOLLARS;  // 2,000 DALLA
    /// Reward paid to a verified systematic-abuse reporter.
    pub const WhistleblowerAbuseReward: Balance = 5_000 * DOLLARS;  // 5,000 DALLA
    /// Reward paid to a verified chain-exploit reporter.
    pub const WhistleblowerExploitReward: Balance = 20_000 * DOLLARS; // 20,000 DALLA
}

impl pallet_belize_whistleblower::Config for Runtime {
    type Currency = Balances;
    /// Technical council member reviews incoming reports.
    type ReviewerOrigin = TechnicalCouncilMember;
    /// Governance council majority required to fund the whistleblower pool via governance.
    type GovernanceOrigin = GovernanceCouncilMajority;
    type ReportBond = WhistleblowerReportBond;
    type FraudReward = WhistleblowerFraudReward;
    type AbuseReward = WhistleblowerAbuseReward;
    type ExploitReward = WhistleblowerExploitReward;
    type WeightInfo = pallet_belize_whistleblower::weights::SubstrateWeight<Runtime>;
    /// P0-06 FIX: Supply cap enforcement before minting rewards.
    type MaxDallaSupply = MaxDallaSupply;
    type MaxReportsPerBlock = ConstU32<20>;
}

// =============================================================================
// Phase 5C: Content Moderation Pallet Configuration
// Community-driven flagging + Nawal AI auto-queuing + moderator rulings.
// =============================================================================
impl pallet_belize_moderation::Config for Runtime {
    /// Governance council majority adds/removes moderators.
    type ModeratorAdminOrigin = GovernanceCouncilMajority;
    /// Technical council member (oracle operator) submits Nawal risk scores.
    type NawalOracleOrigin = TechnicalCouncilMember;
    type FlagThreshold = ModerationFlagThreshold;
    type NawalAutoQueueScore = ModerationNawalAutoQueueScore;
    type MaxModerators = ConstU32<50>;
    type MaxFlagsPerContent = ConstU32<500>; // MOD-01: Bound flags per content item
    type WeightInfo = pallet_belize_moderation::weights::SubstrateWeight<Runtime>;
}

// =============================================================================
// Phase 6A: Storage Proof Pallet Configuration
// Pakit DAG storage proof verification, plus the storage commitment registry
// that funds it. Nothing is minted: a provider is paid from the escrow of the
// client that asked for the data to be stored.
// =============================================================================
parameter_types! {
    /// ⚠️ POLICY PLACEHOLDER — needs product sign-off before mainnet.
    /// Minimum escrow per commitment (10 DALLA). Also guarantees a non-zero
    /// per-proof tranche after integer division.
    pub const MinStorageEscrow: Balance = 10 * DOLLARS;
    /// ⚠️ POLICY PLACEHOLDER — minimum blocks between paid proofs (~10 min at 6s).
    pub const MinStorageProofInterval: BlockNumber = 100;
    /// ⚠️ POLICY PLACEHOLDER — longest commitment term (~1 year at 6s).
    pub const MaxStorageCommitmentDuration: BlockNumber = 5_256_000;
    /// ⚠️ POLICY PLACEHOLDER — open commitments allowed per client.
    pub const MaxOpenStorageCommitments: u32 = 16;
    /// ⚠️ POLICY PLACEHOLDER — blocks a provider has to answer a challenge
    /// before the client may reclaim the remaining escrow (~10 min at 6s).
    /// A longer window is more forgiving but weaker, because a provider that has
    /// discarded the data could fetch it on demand inside the window.
    pub const StorageChallengeWindow: BlockNumber = 100;
}

impl pallet_storage_proof::Config for Runtime {
    /// Revoking a proof is a byzantine-storage-provider dispute action, so it is a
    /// protocol/security decision and belongs with the technical house.
    ///
    /// Was `EnsureRoot`. After `Sudo` is removed that would have made revocation
    /// permanently unreachable. The alias still accepts Root, so this is additive.
    type RevocationOrigin = TechnicalCouncilSuperMajority;
    type Currency = Balances;
    /// Refundable deposit per stored proof — prevents free permanent state growth.
    type StorageDeposit = ConstU128<DOLLARS>;
    type MinEscrow = MinStorageEscrow;
    type MinProofInterval = MinStorageProofInterval;
    type MaxCommitmentDuration = MaxStorageCommitmentDuration;
    type MaxOpenCommitments = MaxOpenStorageCommitments;
    type ChallengeWindow = StorageChallengeWindow;
    type WeightInfo = pallet_storage_proof::weights::SubstrateWeight<Runtime>;
}

parameter_types! {
    /// Encoded proof size cap. A real three-input Groth16 proof over BLS12-381 is
    /// 192 bytes; the headroom avoids a migration if the encoding is ever
    /// re-versioned.
    pub const MaxAttestationProofLen: u32 = pallet_zk_attestation::MAX_PROOF_LEN;
    /// Encoded verifying-key cap. Measured at 536 bytes for this circuit.
    pub const MaxAttestationVerifyingKeyLen: u32 =
        pallet_zk_attestation::MAX_VERIFYING_KEY_LEN;
}

impl pallet_zk_attestation::Config for Runtime {
    // Publishing a registry root asserts a fact about an entire ministry's records,
    // so it is a whole-population claim. That is the democratic house's call — this
    // matches the intent already recorded here — and it survives `Sudo` removal,
    // which the previous `EnsureRoot` would not have.
    type RegistryAuthority = GovernanceCouncilSuperMajority;
    type MaxProofLen = MaxAttestationProofLen;
    type MaxVerifyingKeyLen = MaxAttestationVerifyingKeyLen;
    type WeightInfo = pallet_zk_attestation::weights::SubstrateWeight<Runtime>;
}

// Construct runtime
// P0-14 FIX: Explicit pallet indices prevent runtime upgrade breakage.
// Adding/removing/reordering pallets will NOT shift call/storage indices.
// Index 6 is reserved for Sudo (dev-only) to keep stable numbering.
construct_runtime!(
    pub struct Runtime {
        System: frame_system = 0,
        Timestamp: pallet_timestamp = 1,
        Babe: pallet_babe = 2,
        Grandpa: pallet_grandpa = 3,
        Balances: pallet_balances = 4,
        TransactionPayment: pallet_transaction_payment = 5,
        // CONS-004: Sudo included during testnet; gate or remove before mainnet.
        Sudo: pallet_sudo = 6,
        // Phase 0: Multi-house governance collectives
        // TechnicalCouncil  (Instance1) — protocol-level & security-sensitive decisions
        // GovernanceCouncil (Instance2) — democratic governance and community decisions
        TechnicalCouncil: pallet_collective::<Instance1> = 7,
        GovernanceCouncil: pallet_collective::<Instance2> = 8,
        // AR-2: pallet_session enables on-chain validator set rotation.
        // At each SessionPeriod boundary (≈24 h) BelizeSessionManager reads
        // pallet_belize_staking::Validators and rotates BABE/GRANDPA authority sets.
        Session: pallet_session = 9,
        Authorship: pallet_authorship = 10,
        Historical: pallet_session::historical = 11,
        Offences: pallet_offences = 12,

        // Spike Smart Contract Platform
        Contracts: pallet_contracts = 13,

        // Operational primitives. These occupy the previously-unused 14-19 index
        // gap, so no existing pallet index changes and no storage migration is
        // needed.
        Utility: pallet_utility = 14,
        Multisig: pallet_multisig = 15,
        Proxy: pallet_proxy = 16,

        // BelizeChain Pallets
        Economy: pallet_belize_economy = 20,
        Identity: pallet_belize_identity = 21,
        Governance: pallet_belize_governance = 22,
        Compliance: pallet_belize_compliance = 23,
        Staking: pallet_belize_staking = 24,
        Oracle: pallet_belize_oracle = 25,
        Payroll: pallet_belize_payroll = 26,
        Interoperability: pallet_belize_interoperability = 27,
        BelizeX: pallet_belize_belizex = 28,
        LandLedger: pallet_belize_landledger = 29,
        Consensus: pallet_belize_consensus = 30,
        Quantum: pallet_belize_quantum = 31,
        Community: pallet_belize_community = 32,
        Bns: pallet_belize_bns = 33,
        Mesh: pallet_belize_mesh = 34,
        // Phase 4A: Dispute resolution, mediator rulings, rehabilitation tracking
        BelizeJustice: pallet_belize_justice = 35,
        // Phase 4B: Pseudonymous whistleblower reports with escrowed rewards
        BelizeWhistleblower: pallet_belize_whistleblower = 36,
        // Phase 5C: Community content moderation + Nawal AI auto-queuing
        BelizeModeration: pallet_belize_moderation = 37,
        // Phase 6A: Pakit DAG storage proof verification (Merkle-first, ZK-gated Stage B)
        StorageProof: pallet_storage_proof = 38,
        // Phase 7A: privacy-preserving registry attestations (Groth16 over
        // Poseidon commitments). Verify-only in wasm; the prover never ships.
        ZkAttestation: pallet_zk_attestation = 39,
        // Phase 8A: witnessed physical presence, for payments that require both
        // parties to be in Belize at the same time. Index 40 rather than filling
        // the 17-19 gap so the documented 20-pallet block (20-39) stays
        // contiguous; nothing shifted.
        Proximity: pallet_belize_proximity = 40,
    }
);

// Cross-Pallet Provider Implementations (AFTER Runtime is constructed)

// Phase 1 & 2 Providers (Economy, Payroll, Identity, LandLedger, Staking)

/// Oracle verifier for Staking pallet (Phase 3)
pub struct StakingOracleVerifier;
impl pallet_belize_staking::OracleVerifier<AccountId> for StakingOracleVerifier {
    fn is_authorized_operator(who: &AccountId) -> bool {
        Oracle::oracle_operators(who)
    }
}

/// Bridges `pallet_session`'s session-key registry to the staking pallet.
///
/// Reports whether an account holds the keys `pallet_session` will accept into a
/// queued validator set. Must stay consistent with the filter applied by
/// `BelizeSessionManager::new_session`.
pub struct StakingSessionKeyRegistry;
impl pallet_belize_staking::SessionKeyRegistry<AccountId> for StakingSessionKeyRegistry {
    fn has_session_keys(account: &AccountId) -> bool {
        // Always perform the lookup, even when the result is overridden below, so
        // benchmark weight measurements still include the storage read.
        let registered = pallet_session::NextKeys::<Runtime>::contains_key(account);
        // Benchmark setup force-joins freshly derived `account("validator", ..)`
        // accounts that can never appear in genesis, so the gate is relaxed in
        // `runtime-benchmarks` builds. Those builds only generate weights and are
        // never deployed; the gate itself is covered by the pallet and runtime unit
        // tests, which do not enable this feature.
        registered || cfg!(feature = "runtime-benchmarks")
    }
}

/// Phase 4A: Bridge justice pallet first-offense intercept to the staking pallet.
/// First-offense validator slashes are escrowed in the justice pallet and subject
/// to a cooling-off period and mediation before execution.  Repeat offenses bypass
/// this path and are slashed immediately by the staking pallet.
///
/// MUST be defined after construct_runtime! because it calls BelizeJustice::.
pub struct StakingJusticeProvider;
impl pallet_belize_staking::JusticeProvider<AccountId, Balance> for StakingJusticeProvider {
    fn try_escrow_slash(account: &AccountId, amount: Balance) -> sp_runtime::DispatchResult {
        BelizeJustice::escrow_slash(account, amount)
    }
    fn has_pending_review(account: &AccountId) -> bool {
        BelizeJustice::has_pending_review(account)
    }
}

/// Bridges validator registration to the Community pallet's participation
/// history, so joining the validator set scores as
/// `ActivityType::ValidatorActive`.
///
/// MUST be defined after construct_runtime! because it calls `Community::`.
pub struct StakingCommunityParticipation;
impl pallet_belize_staking::CommunityParticipation<AccountId> for StakingCommunityParticipation {
    fn record_validator_activity(account: &AccountId) -> bool {
        // `ActivityType::ValidatorActive` in `pallet_belize_community::types`.
        const VALIDATOR_ACTIVE_ACTIVITY_CODE: u8 = 8;

        // Root origin is required: `record_participation` treats a signed caller
        // as self-reporting and demands prior oracle attestation for the
        // high-value codes. Root is the documented cross-pallet path and bypasses
        // that gate, so on-chain automation is never blocked.
        Community::record_participation(
            frame_system::RawOrigin::Root.into(),
            account.clone(),
            VALIDATOR_ACTIVE_ACTIVITY_CODE,
        )
        .is_ok()
    }
}

/// Phase 5A: Bridge from Oracle behavior-flag storage to Governance pallet trait.
/// MUST be defined after construct_runtime! because it calls Oracle::<Runtime>::.
pub struct GovernanceBehaviorProvider;
impl pallet_belize_governance::BehaviorFlagProvider<AccountId, BlockNumber>
    for GovernanceBehaviorProvider
{
    fn has_active_flag(account: &AccountId) -> bool {
        Oracle::has_active_behavior_flag(account)
    }
    fn cooldown_end(account: &AccountId) -> Option<BlockNumber> {
        Oracle::behavior_cooldown_end(account)
    }
}

/// Phase 6A: Bridge pallet_collective membership lists to the governance
/// `DualHouseProvider` trait so constitutional ratification can verify that
/// the caller is a member of TechnicalCouncil or GovernanceCouncil.
///
/// Invariant: Membership reads are O(N) on the current council size.  Council
/// sizes are bounded (≤ MaxMembers in pallet_collective Config), so this is
/// deterministic.  MUST be defined after construct_runtime!.
pub struct DualHouseMembershipProvider;
impl pallet_belize_governance::DualHouseProvider<AccountId> for DualHouseMembershipProvider {
    fn is_technical_house_member(account: &AccountId) -> bool {
        pallet_collective::Members::<Runtime, TechnicalCouncilInstance>::get().contains(account)
    }
    fn is_governance_house_member(account: &AccountId) -> bool {
        pallet_collective::Members::<Runtime, GovernanceCouncilInstance>::get().contains(account)
    }

    /// Benchmark-only: seat `account` in both houses.
    ///
    /// `pallet_collective` has no members on a benchmark chain, so house-gated
    /// extrinsics would otherwise be unreachable. Seating a member here — rather
    /// than short-circuiting `is_*_house_member` — keeps the real membership
    /// lookup on the measured path.
    #[cfg(feature = "runtime-benchmarks")]
    fn make_house_member(account: &AccountId) {
        pallet_collective::Members::<Runtime, TechnicalCouncilInstance>::put(sp_std::vec![
            account.clone()
        ]);
        pallet_collective::Members::<Runtime, GovernanceCouncilInstance>::put(sp_std::vec![
            account.clone()
        ]);
    }
}

// =============================================================================
// Cross-Pallet Provider Implementations
// =============================================================================
//
// ## Provider Consolidation Roadmap (Audit §3.8)
//
// The runtime currently defines 14 provider structs to wire pallets together via
// trait implementations. This is a recognized architectural concern:
//
// - Many providers still return hardcoded or placeholder values (see P2 §2.7 fixes
//   for partial remediation — e.g. LandLedger ownership now uses real storage).
// - Future phases should consolidate providers into a shared `RuntimeProviders`
//   module that groups related trait impls and makes it easy to audit which
//   cross-pallet queries are "real" vs. stubbed.
// - Consider a macro-based approach (e.g. `impl_providers!`) to reduce boilerplate
//   and enforce that every provider method has an explicit "stub" or "live" label.
// =============================================================================

// ── AR-12: Shared provider helpers ───────────────────────────────────────────
//
// All cross-pallet KYC and sanctions queries MUST go through these three helpers.
// Benefits:
//  - Single reading point for the benchmark short-circuit logic.
//  - Audit surface for which pallet is the authoritative source at a glance.
//  - Future-proof: swap the underlying pallet call in one place.

/// Benchmark-only: seed real KYC state for `account` at `level`.
///
/// Every pallet that gates on KYC exposes `Config::seed_bench_kyc` and
/// implements it with a one-line call to this helper. The point is that the
/// benchmark writes the same storage production reads, so the gate stays on the
/// measured path — unlike a shim that answers "verified" for free.
///
/// **Both KYC sources are seeded, because pallets consult different ones.**
/// `Identity` reads its own attestation maps; `Economy` (and anything behind
/// `EconomyOracleProvider`) reads `Oracle::IdentityVerifications`. Seeding only
/// one leaves the other gate rejecting the call, and the failure mode is a
/// benchmark that cannot run at all rather than one that under-charges.
#[cfg(feature = "runtime-benchmarks")]
fn bench_seed_kyc(account: &AccountId, level: u8) {
    Identity::bench_seed_kyc(account, level);

    // Oracle's KYC record: a single map keyed by account.
    if level == 0 {
        return;
    }
    use pallet_belize_oracle::types::KycLevel as OracleKycLevel;
    let now = System::block_number();
    let oracle_level = match level {
        1 => OracleKycLevel::Basic,
        2 => OracleKycLevel::Enhanced,
        _ => OracleKycLevel::Full,
    };
    pallet_belize_oracle::IdentityVerifications::<Runtime>::insert(
        account,
        pallet_belize_oracle::types::IdentityInfo {
            account: account.clone(),
            kyc_level: oracle_level,
            id_hash: [0u8; 32],
            provider: frame_support::BoundedVec::truncate_from(b"bench".to_vec()),
            verified_at: now,
            expires_at: now.saturating_add(1_000_000u32.into()),
            biometric_verified: level >= 3,
            address_verified: level >= 2,
        },
    );
}

/// Benchmark-only: register `account` as a verified merchant in `category`.
///
/// `process_tourism_payment` checks `EconomyOracleProvider::is_merchant_verified`,
/// which reads `Oracle::MerchantCategories`. Without this the benchmark cannot
/// reach the code under test at all.
#[cfg(feature = "runtime-benchmarks")]
/// Give `subject` one fresh in-person presence attestation, witnessed by a
/// merchant seeded for the purpose.
///
/// Goes through the real `attest_presence` extrinsic rather than writing the
/// proximity maps directly: the storage shape (a nonce list plus a double map)
/// is exactly the kind of thing a hand-rolled seed gets subtly wrong, and a
/// benchmark that seeds impossible state measures nothing.
///
/// The TTL is the runtime maximum rather than `1`: the benchmark harness
/// advances the block between setup and the extrinsic call, so an attestation
/// whose `expires_at` lands on that next block is already unreadable when the
/// call tries to consume it. Freshness is still bounded by the consumer's own
/// `max_age`, so a long-lived attestation spent immediately is faithful.
#[cfg(feature = "runtime-benchmarks")]
fn bench_seed_presence(subject: &AccountId) {
    use pallet_belize_proximity::PresenceMethod;
    use sp_runtime::traits::AccountIdConversion;

    let witness: AccountId = frame_support::PalletId(*b"bz/witns").into_account_truncating();
    bench_seed_kyc(&witness, 2);
    bench_seed_merchant(&witness, 0);
    bench_seed_kyc(subject, 1);

    // A silent failure here surfaces as a downstream `...RequiresPresence`,
    // which points at the consuming extrinsic instead of this seed.
    if let Err(err) = Proximity::attest_presence(
        RuntimeOrigin::signed(witness),
        subject.clone(),
        PresenceMethod::InPersonTap,
        pallet_belize_mesh::types::BelizeDistrict::Belize,
        ProximityMaxAttestationTtl::get(),
    ) {
        panic!("bench_seed_presence failed for {subject:?}: {err:?}");
    }
}

#[cfg(feature = "runtime-benchmarks")]
fn bench_seed_merchant(account: &AccountId, category: u8) {
    use pallet_belize_oracle::types::{MerchantCategory, MerchantInfo, MAX_CERT_LEN};
    let now = System::block_number();
    let category = match category {
        0 => MerchantCategory::Accommodation,
        1 => MerchantCategory::FoodBeverage,
        2 => MerchantCategory::TourOperator,
        3 => MerchantCategory::Transportation,
        4 => MerchantCategory::Retail,
        _ => MerchantCategory::Other,
    };
    pallet_belize_oracle::MerchantCategories::<Runtime>::insert(
        account,
        MerchantInfo {
            merchant: account.clone(),
            category,
            certification: frame_support::BoundedVec::truncate_from(b"BENCH-CERT".to_vec()),
            license: frame_support::BoundedVec::truncate_from(b"BENCH-LIC".to_vec()),
            location: None,
            verified_at: now,
            expires_at: now.saturating_add(1_000_000u32.into()),
        },
    );
    let _ = MAX_CERT_LEN;
}
pub mod providers {
    //! Cross-pallet KYC and sanctions queries.
    //!
    //! **These must not short-circuit under `runtime-benchmarks`.** A shim that
    //! returns a permissive answer without touching storage makes every
    //! benchmark that passes through it measure a cheaper path than production
    //! takes — the unsafe direction, because the generated weight under-charges.
    //!
    //! Benchmark reachability is handled by *seeding real state* in the
    //! benchmark's setup instead (see [`Identity::bench_seed_kyc`]), which is
    //! the same idiom already used for council seating via
    //! `make_council_member` / `make_house_member` / `make_mediator`.
    use super::*;

    /// Canonical KYC level query for this runtime.
    ///
    /// Returns `None` if the account has never been verified.
    #[inline]
    pub fn runtime_kyc_level(account: &AccountId) -> Option<u8> {
        Identity::get_verified_kyc_level(account)
    }

    /// Canonical KYC level query via the Oracle pallet (secondary source).
    ///
    /// Used by providers that bridge to oracle-integrated external data.
    #[inline]
    pub fn oracle_kyc_level(account: &AccountId) -> Option<u8> {
        Oracle::get_kyc_level(account).map(|level| level as u8)
    }

    /// Returns `true` when the account's KYC level meets or exceeds `required`.
    ///
    /// Defaults to `false` when the account has no KYC record.
    #[inline]
    pub fn meets_kyc_requirement(account: &AccountId, required: u8) -> bool {
        Identity::meets_kyc_requirement_level(account, required)
    }

    /// Returns `true` when `account` appears on a sanctions list.
    ///
    /// Checks both the Identity pallet (primary) and Oracle pallet (secondary).
    #[inline]
    pub fn runtime_is_sanctioned(account: &AccountId) -> bool {
        Identity::is_account_sanctioned(account) || Oracle::is_sanctioned(account)
    }
}

/// Community KYC wrapper — delegates to the identity pallet.
pub struct CommunityKycProvider;
impl pallet_belize_identity::BelizeKyc<AccountId, BlockNumber> for CommunityKycProvider {
    fn is_kyc_verified(
        who: &AccountId,
        level: pallet_belize_identity::KycLevel,
        now: BlockNumber,
    ) -> bool {
        <Identity as pallet_belize_identity::BelizeKyc<AccountId, BlockNumber>>::is_kyc_verified(
            who, level, now,
        )
    }
    fn is_kyc_verified_or_grace(
        who: &AccountId,
        level: pallet_belize_identity::KycLevel,
        now: BlockNumber,
    ) -> bool {
        <Identity as pallet_belize_identity::BelizeKyc<AccountId, BlockNumber>>::is_kyc_verified_or_grace(
            who, level, now,
        )
    }

    /// Forwarded deliberately: the trait's default is `Unknown`, so omitting
    /// this would make every land transfer fail closed while looking wired up.
    fn residency(who: &AccountId) -> pallet_belize_identity::Residency {
        <Identity as pallet_belize_identity::BelizeKyc<AccountId, BlockNumber>>::residency(who)
    }
}

/// Oracle provider for Economy pallet - Merchant verification ONLY
///
/// bBZD peg is always 1:1 with BZD (USDC-style fiat-backed).
/// Oracle is NOT used for exchange rates - only for merchant verification.
pub struct EconomyOracleProvider;
impl pallet_belize_economy::OracleProvider<AccountId> for EconomyOracleProvider {
    fn is_merchant_verified(merchant: &AccountId, category: u8) -> bool {
        if let Some(cat) = Oracle::get_merchant_category(merchant) {
            let cat_u8 = match cat {
                pallet_belize_oracle::types::MerchantCategory::Accommodation => 0,
                pallet_belize_oracle::types::MerchantCategory::FoodBeverage => 1,
                pallet_belize_oracle::types::MerchantCategory::TourOperator => 2,
                pallet_belize_oracle::types::MerchantCategory::Transportation => 3,
                pallet_belize_oracle::types::MerchantCategory::Retail => 4,
                pallet_belize_oracle::types::MerchantCategory::Other => 5,
            };
            cat_u8 == category
        } else {
            false
        }
    }
    fn meets_kyc_requirement(account: &AccountId, required_level: u8) -> bool {
        Oracle::meets_kyc_requirement(
            account,
            match required_level {
                0 => pallet_belize_oracle::types::KycLevel::None,
                1 => pallet_belize_oracle::types::KycLevel::Basic,
                2 => pallet_belize_oracle::types::KycLevel::Enhanced,
                _ => pallet_belize_oracle::types::KycLevel::Full,
            },
        )
    }
    fn is_sanctioned(account: &AccountId) -> bool {
        providers::runtime_is_sanctioned(account)
    }
}

/// Oracle provider for Identity pallet (Phase 2)
pub struct IdentityOracleProvider;
impl pallet_belize_identity::IdentityOracleProvider<AccountId> for IdentityOracleProvider {
    fn get_kyc_level(account: &AccountId) -> Option<u8> {
        providers::oracle_kyc_level(account)
    }
    fn meets_kyc_requirement(account: &AccountId, level: u8) -> bool {
        providers::oracle_kyc_level(account).is_some_and(|kyc| kyc >= level)
    }
    fn is_sanctioned(account: &AccountId) -> bool {
        // Call Oracle pallet directly — NOT runtime_is_sanctioned() which calls
        // Identity::is_account_sanctioned() → T::Oracle::is_sanctioned() → infinite recursion.
        Oracle::is_sanctioned(account)
    }
}

/// Oracle provider for Payroll pallet (Phase 1)
pub struct PayrollOracleProvider;
impl pallet_belize_payroll::PayrollOracleProvider<AccountId> for PayrollOracleProvider {
    fn get_kyc_level(account: &AccountId) -> Option<u8> {
        providers::runtime_kyc_level(account)
    }
    fn meets_kyc_requirement(account: &AccountId, required_level: u8) -> bool {
        providers::meets_kyc_requirement(account, required_level)
    }
}

/// Identity provider for Staking pallet (Phase 2)
pub struct StakingIdentityProvider;
impl pallet_belize_staking::StakingIdentityProvider<AccountId> for StakingIdentityProvider {
    fn get_kyc_level(account: &AccountId) -> Option<u8> {
        providers::runtime_kyc_level(account)
    }
    fn meets_validator_kyc(account: &AccountId) -> bool {
        providers::meets_kyc_requirement(account, 2) // Level 2+ for validators
    }
    fn is_sanctioned(account: &AccountId) -> bool {
        providers::runtime_is_sanctioned(account)
    }
}

/// Compliance provider for Governance pallet
pub struct GovernanceComplianceProvider;
impl pallet_belize_governance::ComplianceCheck<AccountId> for GovernanceComplianceProvider {
    fn can_participate_in_governance(account: &AccountId) -> bool {
        providers::runtime_kyc_level(account).unwrap_or(0) >= 1
            && !providers::runtime_is_sanctioned(account)
    }

    /// CRIT-2 FIX: Return the number of KYC-verified accounts from compliance stats.
    fn eligible_voter_count() -> u32 {
        let (total_verified, _, _, _) = Compliance::compliance_stats();
        // Floor at 1 to prevent division-by-zero in quorum calculations
        total_verified.max(1)
    }
}

/// Community participation provider for Governance pallet (Phase 6 integration)
pub struct GovernanceCommunityProvider;
impl pallet_belize_community::GovernanceParticipation<AccountId> for GovernanceCommunityProvider {
    fn record_proposal_submission(account: &AccountId) -> Result<(), &'static str> {
        Community::record_proposal_submission(account)
    }

    fn record_vote_cast(account: &AccountId) -> Result<(), &'static str> {
        Community::record_vote_cast(account)
    }

    fn record_proposal_approval(account: &AccountId) -> Result<(), &'static str> {
        Community::record_proposal_approval(account)
    }

    fn record_council_membership(account: &AccountId) -> Result<(), &'static str> {
        Community::record_council_membership(account)
    }
}

/// Oracle provider for LandLedger pallet (Phase 2)
pub struct LandLedgerOracleProvider;
impl pallet_belize_landledger::LandLedgerOracleProvider<AccountId> for LandLedgerOracleProvider {
    fn verify_land_owner(property_id: u32, account: &AccountId) -> bool {
        // Delegate to on-chain LandLedger storage — check that `account` holds `property_id`
        LandLedger::property_owners(account).contains(&property_id)
    }
    fn get_kyc_level(account: &AccountId) -> Option<u8> {
        providers::runtime_kyc_level(account)
    }
    fn is_sanctioned(account: &AccountId) -> bool {
        providers::runtime_is_sanctioned(account)
    }
}

// Phase 3 Providers (BelizeX, Interoperability, Consensus)

/// Oracle provider for BelizeX DEX (Phase 3)
pub struct BelizeXOracleProvider;

impl pallet_belize_belizex::BelizeXOracleProvider<AccountId> for BelizeXOracleProvider {
    fn get_crypto_exchange_rate(base_asset: u8, quote_asset: u8) -> Option<u128> {
        use pallet_belize_oracle::types::{Currency, CurrencyPair};
        // The Oracle reports USD/BZD, i.e. bBZD per USD. `reference_rate` turns
        // that into whichever orientation the caller asked about.
        //
        // The `peg_bzd_per_usd` argument stays `None`: this is the price source
        // for the deviation guard, and that guard fails closed by rejecting the
        // trade when it is handed `None`. Handing it `BBZD_USD_PEG` would make
        // the rejection unreachable, so a dark feed would price the pair at the
        // peg rather than halt it. Do not pass the peg here.
        let observed = Oracle::get_exchange_rate(CurrencyPair {
            base: Currency::USD,
            quote: Currency::BZD,
        });
        pallet_belize_belizex::reference_rate(base_asset, quote_asset, observed, None)
    }

    fn is_tourism_merchant(account: &AccountId) -> bool {
        Oracle::get_merchant_category(account).is_some()
    }

    fn get_trading_volume_tier(account: &AccountId) -> u8 {
        // X-8 FIX: Basic volume tier based on LP token holdings
        // Full per-trade volume tracking deferred to Phase 4
        let lp_balance = BelizeX::get_lp_balance(account);
        match lp_balance {
            0 => 0,                                     // No LP activity
            1..=999_999_999_999 => 1,                   // < 1 DALLA equivalent
            1_000_000_000_000..=9_999_999_999_999 => 2, // 1-10 DALLA
            _ => 3,                                     // 10+ DALLA
        }
    }
}

/// KYC provider for BelizeX (checks Identity pallet)
pub struct BelizeXKycProvider;

impl pallet_belize_belizex::KycCheck<AccountId> for BelizeXKycProvider {
    fn is_kyc_ok(account: &AccountId) -> bool {
        Identity::get_verified_kyc_level(account).unwrap_or(0) >= 1
            && !providers::runtime_is_sanctioned(account)
    }

    fn is_sanctioned(account: &AccountId) -> bool {
        providers::runtime_is_sanctioned(account)
    }
}

/// Routes BelizeX settlement to the ledger that actually holds each asset
/// (P1-08).
///
/// Before this, `belizex` settled every `AssetId` through `Balances`, so a
/// DALLA/bBZD trade moved DALLA twice and `remove_liquidity` paid the two sides
/// as one native transfer. bBZD lives in `pallet-belize-economy`, which the DEX
/// pallet cannot depend on directly, so the mapping belongs here.
///
/// `TourismDALLA` is a discount flag rather than a separate balance and shares
/// the DALLA ledger. `WUSDC` settles against `pallet_belize_belizex`'s own
/// `WusdcBalances`, which is minted by the governance/bridge-gated
/// `issue_wusdc` and burned by `burn_wusdc`. It used to have no ledger at all,
/// which made the WUSDC/bBZD pair unseedable and left the pallet's oracle
/// deviation guard unreachable.
pub struct BelizeXAssetLedger;

impl pallet_belize_belizex::AssetLedger<AccountId> for BelizeXAssetLedger {
    fn balance_of(asset: pallet_belize_belizex::AssetId, who: &AccountId) -> u128 {
        use pallet_belize_belizex::AssetId;
        match asset {
            AssetId::DALLA | AssetId::TourismDALLA => Balances::free_balance(who),
            AssetId::BBZD => Economy::bbzd_balances(who),
            AssetId::WUSDC => BelizeX::wusdc_balances(who),
        }
    }

    fn transfer(
        asset: pallet_belize_belizex::AssetId,
        from: &AccountId,
        to: &AccountId,
        amount: u128,
    ) -> frame_support::dispatch::DispatchResult {
        use pallet_belize_belizex::{AssetId, Error as BelizeXError};

        if amount == 0 {
            return Ok(());
        }
        match asset {
            AssetId::DALLA | AssetId::TourismDALLA => {
                // SAFETY(saturated_into): u128 -> Balance is lossless on this
                // runtime (Balance is u128).
                <Balances as frame_support::traits::Currency<AccountId>>::transfer(
                    from,
                    to,
                    amount,
                    frame_support::traits::ExistenceRequirement::AllowDeath,
                )
                .map(|_| ())
                .map_err(|_| BelizeXError::<Runtime>::InsufficientBalance.into())
            }
            AssetId::BBZD => {
                // The DEX already checked KYC and pause state on entry, but
                // sanctions are re-checked here because bBZD transfers are
                // regulated and this path bypasses `transfer_bbzd`'s origin
                // check. Failing closed is the only safe default.
                if providers::runtime_is_sanctioned(from) || providers::runtime_is_sanctioned(to) {
                    return Err(BelizeXError::<Runtime>::Unauthorized.into());
                }
                let balance = Economy::bbzd_balances(from);
                if balance < amount {
                    return Err(BelizeXError::<Runtime>::InsufficientBalance.into());
                }
                pallet_belize_economy::BBZDBalances::<Runtime>::mutate(from, |b| {
                    *b = b.saturating_sub(amount)
                });
                pallet_belize_economy::BBZDBalances::<Runtime>::mutate(to, |b| {
                    *b = b.saturating_add(amount)
                });
                Ok(())
            }
            AssetId::WUSDC => {
                // bBZD's ledger is re-checked for sanctions because that path
                // bypasses `transfer_bbzd`'s origin check; WUSDC is not a
                // regulated instrument, so it only needs the balance check.
                let balance = BelizeX::wusdc_balances(from);
                if balance < amount {
                    return Err(BelizeXError::<Runtime>::InsufficientBalance.into());
                }
                pallet_belize_belizex::WusdcBalances::<Runtime>::mutate(from, |b| {
                    *b = b.saturating_sub(amount)
                });
                pallet_belize_belizex::WusdcBalances::<Runtime>::mutate(to, |b| {
                    *b = b.saturating_add(amount)
                });
                Ok(())
            }
        }
    }

    /// Benchmark-only funding hook. The pair's two assets live in different
    /// ledgers, so a DALLA/bBZD benchmark has to be able to fund both.
    #[cfg(feature = "runtime-benchmarks")]
    fn set_balance(asset: pallet_belize_belizex::AssetId, who: &AccountId, amount: u128) {
        use pallet_belize_belizex::AssetId;
        match asset {
            AssetId::DALLA | AssetId::TourismDALLA => {
                let _ =
                    <Balances as frame_support::traits::Currency<AccountId>>::make_free_balance_be(
                        who, amount,
                    );
            }
            AssetId::BBZD => {
                pallet_belize_economy::BBZDBalances::<Runtime>::insert(who, amount);
            }
            AssetId::WUSDC => {
                pallet_belize_belizex::WusdcBalances::<Runtime>::insert(who, amount);
            }
        }
    }
}

/// Identity provider for Interoperability bridges (Phase 3)
pub struct InteroperabilityIdentityProvider;
impl pallet_belize_interoperability::InteroperabilityIdentityProvider<AccountId>
    for InteroperabilityIdentityProvider
{
    fn get_kyc_level(account: &AccountId) -> Option<u8> {
        Identity::get_verified_kyc_level(account)
    }

    fn verify_bridge_operator(account: &AccountId) -> bool {
        Identity::meets_kyc_requirement_level(account, 3)
    }

    fn is_sanctioned(account: &AccountId) -> bool {
        providers::runtime_is_sanctioned(account)
    }
}

/// P0-1: Oracle operator check for bridge burn proof verification.
/// Delegates to the Oracle pallet's `OracleOperators` storage.
pub struct InteropOracleCheck;

impl pallet_belize_interoperability::OracleOperatorCheck<AccountId> for InteropOracleCheck {
    fn is_oracle_operator(who: &AccountId) -> bool {
        pallet_belize_oracle::OracleOperators::<Runtime>::get(who)
    }
}

/// Staking provider for Consensus pallet (Phase 3)
pub struct ConsensusStakingProvider;

impl pallet_belize_consensus::ConsensusStakingProvider<AccountId, Balance>
    for ConsensusStakingProvider
{
    fn get_validator_reputation(account: &AccountId) -> u8 {
        if let Some(validator) = pallet_belize_staking::Validators::<Runtime>::get(account) {
            let avg = (validator.quality_score as u16
                + validator.timeliness_score as u16
                + validator.honesty_score as u16)
                / 3;
            avg.min(100) as u8
        } else {
            10
        }
    }

    fn get_model_quality_score(account: &AccountId) -> u8 {
        pallet_belize_staking::Validators::<Runtime>::get(account)
            .map(|v| v.quality_score)
            .unwrap_or(0)
    }

    fn get_validator_stake(account: &AccountId) -> Balance {
        pallet_belize_staking::Validators::<Runtime>::get(account)
            .map(|v| v.stake)
            .unwrap_or(0)
    }

    fn update_reputation(account: &AccountId, quality_score: u8) -> bool {
        if let Some(mut validator) = pallet_belize_staking::Validators::<Runtime>::get(account) {
            let smoothed = (validator.quality_score as u32 * 70 + quality_score as u32 * 30) / 100;
            validator.quality_score = smoothed.min(100) as u8;
            pallet_belize_staking::Validators::<Runtime>::insert(account, validator);
            true
        } else {
            false
        }
    }
}

/// Mesh network Identity provider - integrates KYC and authority checks for Meshtastic nodes
pub struct MeshIdentityProviderImpl;

impl pallet_belize_mesh::MeshIdentityProvider<AccountId> for MeshIdentityProviderImpl {
    fn get_kyc_level(account: &AccountId) -> u8 {
        Identity::get_verified_kyc_level(account).unwrap_or(0)
    }

    fn is_emergency_authority(account: &AccountId) -> bool {
        // Authoritative NEMO registry, populated by governance via
        // `Mesh::add_emergency_authority`. Previously this was a KYC-level
        // proxy, which let any L3-verified, non-sanctioned citizen issue
        // emergency alerts because no authority registry existed.
        pallet_belize_mesh::EmergencyAuthorities::<Runtime>::get(account)
    }

    fn is_validator(account: &AccountId) -> bool {
        pallet_belize_staking::Validators::<Runtime>::contains_key(account)
    }
}

/// BNS Identity provider - integrates KYC checks for domain registration
pub struct BnsIdentityProvider;

impl pallet_belize_bns::BnsIdentityProvider<AccountId> for BnsIdentityProvider {
    fn can_register_domain(account: &AccountId) -> bool {
        let current_block = System::block_number();
        use pallet_belize_identity::{KycLevel, KycState};
        Identity::kyc_state(account, KycLevel::L1, current_block) == KycState::Valid
            && !providers::runtime_is_sanctioned(account)
    }

    fn can_register_verified(account: &AccountId) -> bool {
        let current_block = System::block_number();
        use pallet_belize_identity::{KycLevel, KycState};
        Identity::kyc_state(account, KycLevel::L3, current_block) == KycState::Valid
            && !providers::runtime_is_sanctioned(account)
    }

    fn is_sanctioned(account: &AccountId) -> bool {
        providers::runtime_is_sanctioned(account)
    }
}

// Runtime type definitions
pub type Address = sp_runtime::MultiAddress<AccountId, ()>;
pub type Header = generic::Header<BlockNumber, BlakeTwo256>;
pub type Block = generic::Block<Header, UncheckedExtrinsic>;
pub type SignedExtra = (
    frame_system::CheckNonZeroSender<Runtime>,
    frame_system::CheckSpecVersion<Runtime>,
    frame_system::CheckTxVersion<Runtime>,
    frame_system::CheckGenesis<Runtime>,
    frame_system::CheckEra<Runtime>,
    frame_system::CheckNonce<Runtime>,
    frame_system::CheckWeight<Runtime>,
    pallet_transaction_payment::ChargeTransactionPayment<Runtime>,
);

pub type UncheckedExtrinsic =
    generic::UncheckedExtrinsic<Address, RuntimeCall, Signature, SignedExtra>;
pub type SignedPayload = generic::SignedPayload<RuntimeCall, SignedExtra>;

// Offchain transaction support — required by BABE/GRANDPA equivocation reporting
impl<C> frame_system::offchain::CreateTransactionBase<C> for Runtime
where
    RuntimeCall: From<C>,
{
    type Extrinsic = UncheckedExtrinsic;
    type RuntimeCall = RuntimeCall;
}

impl<LocalCall> frame_system::offchain::CreateBare<LocalCall> for Runtime
where
    RuntimeCall: From<LocalCall>,
{
    fn create_bare(call: RuntimeCall) -> UncheckedExtrinsic {
        generic::UncheckedExtrinsic::new_bare(call)
    }
}

pub type Executive = frame_executive::Executive<
    Runtime,
    Block,
    frame_system::ChainContext<Runtime>,
    Runtime,
    AllPalletsWithSystem,
    migrations::CoordinatedUpgrade<Runtime>,
>;

// Type alias for contract events (required by Contracts API)
pub type EventRecord = frame_system::EventRecord<
    <Runtime as frame_system::Config>::RuntimeEvent,
    <Runtime as frame_system::Config>::Hash,
>;

// Benchmark configuration
#[cfg(feature = "runtime-benchmarks")]
impl frame_benchmarking::baseline::Config for Runtime {}

#[cfg(feature = "runtime-benchmarks")]
mod benches {
    frame_benchmarking::define_benchmarks!(
        [frame_benchmarking, BaselineBench::<Runtime>]
        [pallet_balances, Balances]
        [pallet_timestamp, Timestamp]
        [pallet_belize_economy, Economy]
        [pallet_belize_identity, Identity]
        [pallet_belize_governance, Governance]
        [pallet_belize_compliance, Compliance]
        [pallet_belize_staking, Staking]
        [pallet_belize_oracle, Oracle]
        [pallet_belize_community, Community]
        [pallet_belize_payroll, Payroll]
        [pallet_belize_interoperability, Interoperability]
        [pallet_belize_belizex, BelizeX]
        [pallet_belize_landledger, LandLedger]
        [pallet_belize_consensus, Consensus]
        [pallet_belize_quantum, Quantum]
        [pallet_belize_bns, Bns]
        [pallet_belize_mesh, Mesh]
        [pallet_belize_justice, BelizeJustice]
        [pallet_belize_whistleblower, BelizeWhistleblower]
        [pallet_belize_moderation, BelizeModeration]
        [pallet_storage_proof, StorageProof]
        [pallet_zk_attestation, ZkAttestation]
    );
}

// Runtime APIs implementation
impl_runtime_apis! {
    impl sp_api::Core<Block> for Runtime {
        fn version() -> RuntimeVersion {
            VERSION
        }

        fn execute_block(block: <Block as BlockT>::LazyBlock) {
            Executive::execute_block(block);
        }

        fn initialize_block(header: &<Block as BlockT>::Header) -> sp_runtime::ExtrinsicInclusionMode {
            Executive::initialize_block(header)
        }
    }

    impl sp_api::Metadata<Block> for Runtime {
        fn metadata() -> OpaqueMetadata {
            OpaqueMetadata::new(Runtime::metadata().into())
        }

        fn metadata_at_version(version: u32) -> Option<OpaqueMetadata> {
            Runtime::metadata_at_version(version)
        }

        fn metadata_versions() -> sp_std::vec::Vec<u32> {
            Runtime::metadata_versions()
        }
    }

    impl pallet_belize_governance_rpc_runtime_api::GovernanceApi<Block, AccountId, BlockNumber>
        for Runtime
    {
        fn council_members() -> Vec<
            pallet_belize_governance::CouncilMember<AccountId, BlockNumber>,
        > {
            pallet_belize_governance::CouncilMembers::<Runtime>::iter()
                .map(|(_, member)| member)
                .collect()
        }

        fn council_term() -> u32 {
            pallet_belize_governance::CouncilTerm::<Runtime>::get()
        }

        fn district_elections() -> Vec<(
            pallet_belize_governance::BelizeDistrict,
            pallet_belize_governance::Election<BlockNumber>,
        )> {
            pallet_belize_governance::DistrictElections::<Runtime>::iter().collect()
        }

        fn next_proposal_id() -> u32 {
            pallet_belize_governance::NextProposalId::<Runtime>::get()
        }
    }

    impl pallet_belize_staking_rpc_runtime_api::StakingApi<Block, AccountId, Balance, BlockNumber>
        for Runtime
    {
        fn validators() -> Vec<
            pallet_belize_staking::ValidatorInfo<AccountId, Balance, BlockNumber>,
        > {
            pallet_belize_staking::Validators::<Runtime>::iter()
                .map(|(_, validator)| validator)
                .collect()
        }

        fn validator_count() -> u32 {
            pallet_belize_staking::ValidatorCount::<Runtime>::get()
        }

        fn current_epoch() -> u32 {
            pallet_belize_staking::CurrentEpoch::<Runtime>::get()
        }

        fn last_reward_distribution() -> Option<BlockNumber> {
            pallet_belize_staking::LastRewardDistribution::<Runtime>::get()
        }
    }

    impl pallet_belize_interoperability_rpc_runtime_api::BridgeApi<Block, AccountId, BlockNumber>
        for Runtime
    {
        fn chain_configurations() -> Vec<(
            pallet_belize_interoperability::BridgeChain,
            pallet_belize_interoperability::ChainConfig,
        )> {
            pallet_belize_interoperability::ChainConfigurations::<Runtime>::iter().collect()
        }

        fn bridge_transactions() -> Vec<
            pallet_belize_interoperability::BridgeTransaction<AccountId, BlockNumber>,
        > {
            pallet_belize_interoperability::BridgeTransactions::<Runtime>::iter()
                .map(|(_, transaction)| transaction)
                .collect()
        }
    }

    impl pallet_belize_oracle_rpc_runtime_api::OracleApi<Block, BlockNumber> for Runtime {
        fn price_feeds() -> Vec<pallet_belize_oracle::types::PriceFeedData<BlockNumber>> {
            pallet_belize_oracle::PriceFeeds::<Runtime>::iter()
                .map(|(_, feed)| feed)
                .collect()
        }

        fn manual_exchange_rates() -> Vec<(
            pallet_belize_oracle::types::CurrencyPair,
            u128,
            BlockNumber,
        )> {
            pallet_belize_oracle::ManualExchangeRates::<Runtime>::iter()
                .map(|(pair, (price, updated_at))| (pair, price, updated_at))
                .collect()
        }
    }

    impl sp_block_builder::BlockBuilder<Block> for Runtime {
        fn apply_extrinsic(extrinsic: <Block as BlockT>::Extrinsic) -> ApplyExtrinsicResult {
            Executive::apply_extrinsic(extrinsic)
        }

        fn finalize_block() -> <Block as BlockT>::Header {
            Executive::finalize_block()
        }

        fn inherent_extrinsics(data: sp_inherents::InherentData) -> Vec<<Block as BlockT>::Extrinsic> {
            data.create_extrinsics()
        }

        fn check_inherents(
            block: <Block as BlockT>::LazyBlock,
            data: sp_inherents::InherentData,
        ) -> sp_inherents::CheckInherentsResult {
            data.check_extrinsics(&block)
        }
    }

    impl sp_transaction_pool::runtime_api::TaggedTransactionQueue<Block> for Runtime {
        fn validate_transaction(
            source: TransactionSource,
            tx: <Block as BlockT>::Extrinsic,
            block_hash: <Block as BlockT>::Hash,
        ) -> TransactionValidity {
            Executive::validate_transaction(source, tx, block_hash)
        }
    }

    impl sp_offchain::OffchainWorkerApi<Block> for Runtime {
        fn offchain_worker(header: &<Block as BlockT>::Header) {
            Executive::offchain_worker(header)
        }
    }

    impl sp_consensus_babe::BabeApi<Block> for Runtime {
        fn configuration() -> sp_consensus_babe::BabeConfiguration {
            let epoch_config = Babe::epoch_config().unwrap_or(BABE_GENESIS_EPOCH_CONFIG);
            sp_consensus_babe::BabeConfiguration {
                slot_duration: Babe::slot_duration(),
                epoch_length: BabeEpochDuration::get(),
                c: epoch_config.c,
                authorities: Babe::authorities().to_vec(),
                randomness: Babe::randomness(),
                allowed_slots: epoch_config.allowed_slots,
            }
        }

        fn current_epoch_start() -> sp_consensus_babe::Slot {
            Babe::current_epoch_start()
        }

        fn current_epoch() -> sp_consensus_babe::Epoch {
            Babe::current_epoch()
        }

        fn next_epoch() -> sp_consensus_babe::Epoch {
            Babe::next_epoch()
        }

        fn generate_key_ownership_proof(
            _slot: sp_consensus_babe::Slot,
            authority_id: BabeId,
        ) -> Option<sp_consensus_babe::OpaqueKeyOwnershipProof> {
            use codec::Encode;
            Historical::prove((sp_consensus_babe::KEY_TYPE, authority_id))
                .map(|p| p.encode())
                .map(sp_consensus_babe::OpaqueKeyOwnershipProof::new)
        }

        fn submit_report_equivocation_unsigned_extrinsic(
            equivocation_proof: sp_consensus_babe::EquivocationProof<<Block as BlockT>::Header>,
            key_owner_proof: sp_consensus_babe::OpaqueKeyOwnershipProof,
        ) -> Option<()> {
            let key_owner_proof = key_owner_proof.decode()?;
            Babe::submit_unsigned_equivocation_report(
                equivocation_proof,
                key_owner_proof,
            )
        }
    }

    impl sp_session::SessionKeys<Block> for Runtime {
        fn generate_session_keys(
            owner: Vec<u8>,
            seed: Option<Vec<u8>>,
        ) -> sp_session::OpaqueGeneratedSessionKeys {
    // CONS-038 FIX: Replace panicking assert with a logged fallback.
    // A short seed from a misconfigured client previously caused a node process panic
    // (DoS via the public RPC endpoint). Short seeds are now rejected with a warning
    // and keys are generated from secure random entropy instead.
    // Exception: Substrate dev URI seeds (e.g. "//Alice") are derivation paths,
    // not raw entropy, and are allowed regardless of length.
    let validated_seed = match seed {
        Some(s) if s.len() >= 32 => Some(s),
        Some(s) if s.starts_with(b"//") => Some(s),
        Some(s) => {
            log::warn!(
                target: "session",
                "generate_session_keys: seed too short ({} bytes, need \u{2265}32); \
                 ignoring caller seed and generating random keys (CONS-038/CRYPTO-004)",
                s.len()
            );
            None
        }
        None => None,
    };
    opaque::SessionKeys::generate(&owner, validated_seed).into()
        }

        fn decode_session_keys(
            encoded: Vec<u8>,
        ) -> Option<Vec<(Vec<u8>, KeyTypeId)>> {
            opaque::SessionKeys::decode_into_raw_public_keys(&encoded)
        }
    }

    impl sp_consensus_grandpa::GrandpaApi<Block> for Runtime {
        fn grandpa_authorities() -> sp_consensus_grandpa::AuthorityList {
            Grandpa::grandpa_authorities()
        }

        fn current_set_id() -> sp_consensus_grandpa::SetId {
            Grandpa::current_set_id()
        }

        fn submit_report_equivocation_unsigned_extrinsic(
            equivocation_proof: sp_consensus_grandpa::EquivocationProof<
                <Block as BlockT>::Hash,
                NumberFor<Block>,
            >,
            key_owner_proof: sp_consensus_grandpa::OpaqueKeyOwnershipProof,
        ) -> Option<()> {
            let key_owner_proof = key_owner_proof.decode()?;
            Grandpa::submit_unsigned_equivocation_report(
                equivocation_proof,
                key_owner_proof,
            )
        }

        fn generate_key_ownership_proof(
            _set_id: sp_consensus_grandpa::SetId,
            authority_id: GrandpaId,
        ) -> Option<sp_consensus_grandpa::OpaqueKeyOwnershipProof> {
            use codec::Encode;
            Historical::prove((sp_consensus_grandpa::KEY_TYPE, authority_id))
                .map(|p| p.encode())
                .map(sp_consensus_grandpa::OpaqueKeyOwnershipProof::new)
        }
    }

    impl frame_system_rpc_runtime_api::AccountNonceApi<Block, AccountId, Nonce> for Runtime {
        fn account_nonce(account: AccountId) -> Nonce {
            System::account_nonce(account)
        }
    }

    impl pallet_transaction_payment_rpc_runtime_api::TransactionPaymentApi<Block, Balance> for Runtime {
        fn query_info(
            uxt: <Block as BlockT>::Extrinsic,
            len: u32,
        ) -> pallet_transaction_payment_rpc_runtime_api::RuntimeDispatchInfo<Balance> {
            TransactionPayment::query_info(uxt, len)
        }
        fn query_fee_details(
            uxt: <Block as BlockT>::Extrinsic,
            len: u32,
        ) -> pallet_transaction_payment::FeeDetails<Balance> {
            TransactionPayment::query_fee_details(uxt, len)
        }
        fn query_weight_to_fee(weight: Weight) -> Balance {
            TransactionPayment::weight_to_fee(weight)
        }
        fn query_length_to_fee(length: u32) -> Balance {
            TransactionPayment::length_to_fee(length)
        }
    }

    // ── AR-11: Compliance runtime API implementation ──────────────────────────
    impl pallet_belize_compliance::runtime_api::ComplianceApi<Block> for Runtime {
        fn get_account_compliance_history(
            account: sp_runtime::AccountId32,
        ) -> sp_std::vec::Vec<pallet_belize_compliance::runtime_api::ComplianceAuditEntry> {
            use codec::Encode as _;
            pallet_belize_compliance::AuditRecords::<Runtime>::get(&account)
                .into_iter()
                .map(|r| pallet_belize_compliance::runtime_api::ComplianceAuditEntry {
                    action_type: r.action_type.encode().first().copied().unwrap_or(0),
                    timestamp: r.timestamp,
                    block_number: r.block_number,
                    success: r.success,
                    details: r.details.into_inner(),
                })
                .collect()
        }

        fn get_suspicious_activity_reports(
            account: sp_runtime::AccountId32,
        ) -> sp_std::vec::Vec<pallet_belize_compliance::runtime_api::SuspiciousActivityEntry> {
            use codec::Encode as _;
            pallet_belize_compliance::SuspiciousActivities::<Runtime>::get(&account)
                .into_iter()
                .map(|(activity_type, block_number, description)| {
                    pallet_belize_compliance::runtime_api::SuspiciousActivityEntry {
                        activity_type: activity_type.encode().first().copied().unwrap_or(0),
                        block_number,
                        description: description.into_inner(),
                    }
                })
                .collect()
        }
    }

    impl sp_genesis_builder::GenesisBuilder<Block> for Runtime {
        fn build_state(config: Vec<u8>) -> sp_genesis_builder::Result {
            build_state::<RuntimeGenesisConfig>(config)
        }

        fn get_preset(id: &Option<sp_genesis_builder::PresetId>) -> Option<Vec<u8>> {
            get_preset::<RuntimeGenesisConfig>(id, |_| None)
        }

        fn preset_names() -> Vec<sp_genesis_builder::PresetId> {
            vec![]
        }
    }

    // The Gem Smart Contract Platform - Runtime API
    impl pallet_contracts::ContractsApi<Block, AccountId, Balance, BlockNumber, Hash, EventRecord> for Runtime {
        fn call(
            origin: AccountId,
            dest: AccountId,
            value: Balance,
            gas_limit: Option<Weight>,
            storage_deposit_limit: Option<Balance>,
            input_data: Vec<u8>,
        ) -> pallet_contracts::ContractExecResult<Balance, EventRecord> {
            let gas_limit = gas_limit.unwrap_or(BlockWeights::get().max_block);
            // CONS-028 FIX: only expose debug info and events in dev builds
            #[cfg(feature = "dev")]
            let debug = pallet_contracts::DebugInfo::UnsafeDebug;
            #[cfg(not(feature = "dev"))]
            let debug = pallet_contracts::DebugInfo::Skip;

            #[cfg(feature = "dev")]
            let collect = pallet_contracts::CollectEvents::UnsafeCollect;
            #[cfg(not(feature = "dev"))]
            let collect = pallet_contracts::CollectEvents::Skip;

            Contracts::bare_call(
                origin,
                dest,
                value,
                gas_limit,
                storage_deposit_limit,
                input_data,
                debug,
                collect,
                pallet_contracts::Determinism::Enforced,
            )
        }

        fn instantiate(
            origin: AccountId,
            value: Balance,
            gas_limit: Option<Weight>,
            storage_deposit_limit: Option<Balance>,
            code: pallet_contracts::Code<Hash>,
            data: Vec<u8>,
            salt: Vec<u8>,
        ) -> pallet_contracts::ContractInstantiateResult<AccountId, Balance, EventRecord> {
            let gas_limit = gas_limit.unwrap_or(BlockWeights::get().max_block);
            // CONS-028 FIX: only expose debug info and events in dev builds
            #[cfg(feature = "dev")]
            let debug = pallet_contracts::DebugInfo::UnsafeDebug;
            #[cfg(not(feature = "dev"))]
            let debug = pallet_contracts::DebugInfo::Skip;

            #[cfg(feature = "dev")]
            let collect = pallet_contracts::CollectEvents::UnsafeCollect;
            #[cfg(not(feature = "dev"))]
            let collect = pallet_contracts::CollectEvents::Skip;

            Contracts::bare_instantiate(
                origin,
                value,
                gas_limit,
                storage_deposit_limit,
                code,
                data,
                salt,
                debug,
                collect,
            )
        }

        fn upload_code(
            origin: AccountId,
            code: Vec<u8>,
            storage_deposit_limit: Option<Balance>,
            determinism: pallet_contracts::Determinism,
        ) -> pallet_contracts::CodeUploadResult<Hash, Balance> {
            Contracts::bare_upload_code(origin, code, storage_deposit_limit, determinism)
        }

        fn get_storage(
            address: AccountId,
            key: Vec<u8>,
        ) -> pallet_contracts::GetStorageResult {
            Contracts::get_storage(address, key)
        }
    }

    #[cfg(feature = "runtime-benchmarks")]
    impl frame_benchmarking::Benchmark<Block> for Runtime {
        fn benchmark_metadata(extra: bool) -> (
            Vec<frame_benchmarking::BenchmarkList>,
            Vec<frame_support::traits::StorageInfo>,
        ) {
            use frame_benchmarking::{baseline, BenchmarkList};
            use frame_support::traits::StorageInfoTrait;
            use baseline::Pallet as BaselineBench;

            let mut list = Vec::<BenchmarkList>::new();
            list_benchmarks!(list, extra);

            let storage_info = AllPalletsWithSystem::storage_info();
            (list, storage_info)
        }

        fn dispatch_benchmark(
            config: frame_benchmarking::BenchmarkConfig,
        ) -> Result<Vec<frame_benchmarking::BenchmarkBatch>, alloc::string::String> {
            use frame_benchmarking::{baseline, BenchmarkBatch};
            use baseline::Pallet as BaselineBench;

            use sp_storage::TrackedStorageKey;
            let whitelist: Vec<TrackedStorageKey> = vec![
                // Block number
                hex_literal::hex!("26aa394eea5630e07c48ae0c9558cef702a5c1b19ab7a04f536c519aca4983ac").to_vec().into(),
                // Total issuance
                hex_literal::hex!("c2261276cc9d1f8598ea4b6a74b15c2f57c875e4cff74148e4628f264b974c80").to_vec().into(),
                // Execution phase
                hex_literal::hex!("26aa394eea5630e07c48ae0c9558cef7ff553b5a9862a516939d82b3d3d8661a").to_vec().into(),
                // Event count
                hex_literal::hex!("26aa394eea5630e07c48ae0c9558cef70a98fdbe9ce6c55837576c60c7af3850").to_vec().into(),
                // System events
                hex_literal::hex!("26aa394eea5630e07c48ae0c9558cef780d41e5e16056765bc8461851072c9d7").to_vec().into(),
            ];

            let mut batches = Vec::<BenchmarkBatch>::new();
            let params = (&config, &whitelist);
            add_benchmarks!(params, batches);
            Ok(batches)
        }
    }
}
