//! Property-based tests for governance arithmetic and finalization invariants.
//!
//! These complement the example-based unit tests: `cargo-mutants` and these
//! properties catch arithmetic edge cases that a handful of fixed cases miss.

use crate::{conviction_multiplier, isqrt_u128, CONVICTION_MULTIPLIERS, MAX_CONVICTION};
use proptest::prelude::*;

proptest! {
    #[test]
    fn conviction_multiplier_matches_table(conviction: u8) {
        let result = conviction_multiplier(conviction);
        if conviction <= MAX_CONVICTION {
            prop_assert_eq!(
                result,
                Some(CONVICTION_MULTIPLIERS[conviction as usize]),
                "conviction {} must use the documented multiplier",
                conviction
            );
        } else {
            prop_assert_eq!(result, None, "conviction {} must be rejected", conviction);
        }
    }

    #[test]
    fn isqrt_is_floor_sqrt(n: u128) {
        let root = isqrt_u128(n);
        let square = root.checked_mul(root);
        prop_assert!(
            square.is_some_and(|sq| sq <= n),
            "root^2 must not exceed n (n={}, root={})",
            n,
            root
        );
        let next_square = root.checked_add(1).and_then(|r| r.checked_mul(r));
        prop_assert!(
            next_square.map_or(true, |sq| sq > n),
            "(root+1)^2 must exceed n (n={}, root={})",
            n,
            root
        );
    }
}

mod finalization {
    use super::*;
    use crate::{
        mock::*, Config, Proposal, ProposalStatus, ProposalType, VoteTally, VotingThreshold,
    };
    use frame_support::{assert_ok, traits::Get};

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(24))]

        #[test]
        fn finalize_never_approves_below_quorum(
            ayes in 0u32..=1_000_000u32,
            nays in 0u32..=1_000_000u32,
            abstentions in 0u32..=1_000_000u32,
        ) {
            new_test_ext().execute_with(|| {
                let total_weight = ayes.saturating_add(nays).saturating_add(abstentions);
                let quorum = <Test as Config>::MinQuorumPercentage::get();

                let proposal = Proposal {
                    id: 0u32,
                    proposer: 1u64,
                    title: b"Property proposal".to_vec().try_into().unwrap(),
                    description: b"Property description".to_vec().try_into().unwrap(),
                    proposal_type: ProposalType::Economic,
                    threshold: VotingThreshold::SimpleMajority,
                    deposit: 0u128,
                    voting_start: 1u64,
                    voting_end: 1u64,
                    vote_tally: VoteTally {
                        ayes,
                        nays,
                        abstentions,
                        total_weight,
                        participation: 0,
                    },
                    status: ProposalStatus::Voting,
                    is_emergency: false,
                    department: None,
                    district: None,
                    requires_cross_approval: false,
                    cross_approved_by: Default::default(),
                    action: None,
                    executed_at: None,
                };
                crate::Proposals::<Test>::insert(0u32, proposal);
                System::set_block_number(2);

                assert_ok!(crate::Pallet::<Test>::finalize_proposal(
                    RuntimeOrigin::signed(1),
                    0u32
                ));

                let finalized = crate::Proposals::<Test>::get(0u32).unwrap();
                let participation = finalized.vote_tally.participation;
                let status = finalized.status.clone();
                prop_assert!(
                    participation <= 100,
                    "participation is a percentage: {}",
                    participation
                );
                prop_assert!(
                    matches!(
                        &status,
                        ProposalStatus::Approved | ProposalStatus::Rejected
                    ),
                    "finalization must resolve the proposal, got {:?}",
                    status
                );
                if participation < quorum {
                    prop_assert_eq!(
                        &status,
                        &ProposalStatus::Rejected,
                        "proposal approved below {}% quorum with participation {}",
                        quorum,
                        participation
                    );
                }
                if status == ProposalStatus::Approved {
                    prop_assert!(participation >= quorum);
                }
                Ok(())
            })?;
        }
    }
}
