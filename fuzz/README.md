# BelizeChain fuzz targets

Requires `cargo-fuzz` and a nightly toolchain:

```bash
cargo install cargo-fuzz
cargo +nightly fuzz run governance_math
cargo +nightly fuzz run staking_quality
```

The crate re-exports the real pure helpers from the pallets (`isqrt_u128`,
`conviction_multiplier`, `evaluate_model_quality`) so fuzzing exercises the same
arithmetic the runtime uses rather than a copy.

The fast stable-Rust equivalents live in the pallet `proptests` modules:

```bash
cargo test -p pallet-belize-governance --lib proptests
cargo test -p pallet-belize-staking --lib proptests
cargo test -p pallet-belize-consensus --lib proptests
```
