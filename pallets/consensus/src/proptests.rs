//! Property-based tests for consensus validator admission rules.

use crate::mock::*;
use crate::{Config, Pallet as Consensus};
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    #[test]
    fn join_requires_balance_to_cover_stake(stake in 0u128..=200_000_000u128) {
        new_test_ext().execute_with(|| {
            let min_stake = <Test as Config>::MinConsensusStake::get();
            let free = Balances::free_balance(ALICE);

            let result = Consensus::<Test>::join_consensus_validator(
                RuntimeOrigin::signed(ALICE),
                stake,
                test_pq_signature(128),
            );

            if stake < min_stake || stake > free {
                prop_assert!(
                    result.is_err(),
                    "join must reject stake {} (min={}, free={})",
                    stake,
                    min_stake,
                    free
                );
            } else {
                prop_assert!(
                    result.is_ok(),
                    "join must accept funded stake {} (min={}, free={})",
                    stake,
                    min_stake,
                    free
                );
                prop_assert_eq!(Consensus::<Test>::global_ai_metrics().active_validators, 1);
            }
            Ok(())
        })?;
    }
}
