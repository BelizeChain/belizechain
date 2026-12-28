#![no_main]

use arbitrary::Arbitrary;
use belizechain_fuzz::{conviction_multiplier, isqrt_u128};
use libfuzzer_sys::fuzz_target;

#[derive(Arbitrary, Debug)]
struct FuzzInput {
    conviction: u8,
    n: u128,
}

fuzz_target!(|input: FuzzInput| {
    // conviction_multiplier accepts only documented levels; every accepted
    // level maps to a positive multiplier and out-of-range values return None.
    if let Some(multiplier) = conviction_multiplier(input.conviction) {
        assert!(multiplier >= 1);
    }

    // floor(sqrt(n)) invariants: root^2 <= n < (root + 1)^2
    let root = isqrt_u128(input.n);
    if let Some(square) = root.checked_mul(root) {
        assert!(square <= input.n, "root^2 > n for n={}", input.n);
    }
    if let Some(next) = root.checked_add(1) {
        if let Some(next_square) = next.checked_mul(next) {
            assert!(
                next_square > input.n,
                "(root+1)^2 <= n for n={} root={}",
                input.n,
                root
            );
        }
    }
});
