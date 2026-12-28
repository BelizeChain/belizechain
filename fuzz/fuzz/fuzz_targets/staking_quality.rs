#![no_main]

use belizechain_fuzz::evaluate_model_quality;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: Vec<u8>| {
    // BoundedVec<u8, ConstU32<1024>> is the production ceiling; clamp so the
    // harness matches reachable inputs.
    let delta = if data.len() > 1024 {
        &data[..1024]
    } else {
        &data[..]
    };

    let score = evaluate_model_quality(delta);
    assert!(score <= 100, "score {} exceeds 100", score);
    if delta.is_empty() {
        assert_eq!(score, 0, "empty delta must score 0");
    }
});
