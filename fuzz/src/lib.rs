//! Re-exports of the pallets' pure helpers for fuzzing.
//!
//! Keeping fuzz targets on the real crate functions means a fix to the pallet
//! automatically flows into the harness — unlike a copied implementation that
//! can drift.

pub use pallet_belize_governance::{conviction_multiplier, isqrt_u128};
pub use pallet_belize_staking::evaluate_model_quality;
