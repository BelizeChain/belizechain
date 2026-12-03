//! Weights for `pallet-belize-proximity`.
//!
//! **Unbenchmarked.** These are hand-set upper bounds, not measured values, and
//! the pallet has not been through `benchmarking.rs`. They are deliberately
//! generous so a wrong guess overcharges rather than undercharges — the failure
//! mode of an under-set weight is a block that takes longer than it declared.
//!
//! Replace with `WeightInfo` generated from benchmarks before mainnet. Until
//! then, any claim that these are accurate is false.

use frame_support::traits::Get as _;
use frame_support::weights::Weight;

pub trait WeightInfo {
    fn attest_presence() -> Weight;
    fn revoke_presence() -> Weight;
}

/// Hand-set bounds. See the module docs.
pub struct SubstrateWeight<T>(core::marker::PhantomData<T>);

impl<T: frame_system::Config> WeightInfo for SubstrateWeight<T> {
    /// One `Attestations` insert, one `AttestationNonces` read+write, one
    /// `NextNonce` read+write, one `WitnessedCount` mutate, plus up to
    /// `MaxAttestationsPerSubject` storage reads while pruning.
    fn attest_presence() -> Weight {
        Weight::from_parts(45_000_000, 4_096)
            .saturating_add(T::DbWeight::get().reads(6))
            .saturating_add(T::DbWeight::get().writes(4))
    }

    /// One `Attestations` take plus one `AttestationNonces` read+write.
    fn revoke_presence() -> Weight {
        Weight::from_parts(20_000_000, 2_048)
            .saturating_add(T::DbWeight::get().reads(2))
            .saturating_add(T::DbWeight::get().writes(2))
    }
}

impl WeightInfo for () {
    fn attest_presence() -> Weight {
        Weight::from_parts(45_000_000, 4_096)
            .saturating_add(frame_support::weights::RuntimeDbWeight::default().reads(6))
            .saturating_add(frame_support::weights::RuntimeDbWeight::default().writes(4))
    }

    fn revoke_presence() -> Weight {
        Weight::from_parts(20_000_000, 2_048)
            .saturating_add(frame_support::weights::RuntimeDbWeight::default().reads(2))
            .saturating_add(frame_support::weights::RuntimeDbWeight::default().writes(2))
    }
}
