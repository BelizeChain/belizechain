//! Property-based tests for the staking pallet's pure scoring helpers.

use crate::evaluate_model_quality;
use proptest::prelude::*;

proptest! {
    #[test]
    fn quality_score_is_bounded(delta in proptest::collection::vec(any::<u8>(), 0..=1024)) {
        let score = evaluate_model_quality(&delta);
        prop_assert!(score <= 100, "score {} exceeds 100", score);
        if delta.is_empty() {
            prop_assert_eq!(score, 0, "empty delta must score 0");
        }
    }

    #[test]
    fn repeated_byte_payload_never_passes_gate(
        byte in any::<u8>(),
        len in 1usize..=1024,
    ) {
        let delta = vec![byte; len];
        let score = evaluate_model_quality(&delta);
        // Max size score is 80 and a single repeated byte trips the 50-point
        // entropy penalty, so the result can never exceed 30.
        prop_assert!(
            score <= 30,
            "constant payload (len={}) scored {}, expected <= 30",
            len,
            score
        );
    }
}
