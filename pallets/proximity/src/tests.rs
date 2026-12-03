//! Tests for `pallet-belize-proximity`.
//!
//! The invariants at the top of `lib.rs` are each held down here by at least one
//! test, and the ones that would let a bad actor buy land are tested from the
//! attacker's side rather than the happy path.

use crate::mock::*;
use crate::{BelizeDistrict, Error, PresenceError, PresenceMethod, PresenceProvider};
use frame_support::{assert_noop, assert_ok};

// ============================================================================
// Happy paths
// ============================================================================

#[test]
fn merchant_can_attest_an_in_person_tap() {
    new_test_ext().execute_with(|| {
        seed_participants();

        assert_ok!(Proximity::attest_presence(
            RuntimeOrigin::signed(MERCHANT),
            SUBJECT,
            PresenceMethod::InPersonTap,
            BelizeDistrict::Belize,
            100,
        ));

        assert!(Proximity::has_presence(
            &SUBJECT,
            Some(PresenceMethod::InPersonTap)
        ));
        assert_eq!(Proximity::next_nonce(), 1);
        assert_eq!(Proximity::witnessed_count(MERCHANT), 1);
    });
}

#[test]
fn mesh_owner_can_attest_a_mesh_relay() {
    new_test_ext().execute_with(|| {
        seed_participants();

        assert_ok!(Proximity::attest_presence(
            RuntimeOrigin::signed(MESH_OWNER),
            SUBJECT,
            PresenceMethod::MeshNode,
            BelizeDistrict::Cayo,
            50,
        ));

        assert!(Proximity::has_presence(
            &SUBJECT,
            Some(PresenceMethod::MeshNode)
        ));
    });
}

// ============================================================================
// Who may witness
// ============================================================================

/// The central anti-abuse rule: a merchant cannot manufacture presence for
/// itself. Without this, every merchant is its own bypass of every gate.
#[test]
fn a_witness_cannot_attest_itself() {
    new_test_ext().execute_with(|| {
        seed_participants();
        set_kyc(MERCHANT, 3);

        assert_noop!(
            Proximity::attest_presence(
                RuntimeOrigin::signed(MERCHANT),
                MERCHANT,
                PresenceMethod::InPersonTap,
                BelizeDistrict::Belize,
                100,
            ),
            Error::<Test>::CannotWitnessSelf
        );
    });
}

#[test]
fn an_account_that_is_not_a_merchant_cannot_tap_witness() {
    new_test_ext().execute_with(|| {
        seed_participants();
        // KYC is sufficient, but the merchant registry does not know them.
        set_kyc(99, 3);

        assert_noop!(
            Proximity::attest_presence(
                RuntimeOrigin::signed(99),
                SUBJECT,
                PresenceMethod::InPersonTap,
                BelizeDistrict::Belize,
                100,
            ),
            Error::<Test>::NotAPermittedWitness
        );
    });
}

#[test]
fn a_merchant_cannot_witness_a_mesh_relay() {
    new_test_ext().execute_with(|| {
        seed_participants();

        // The method decides which registry is consulted, not the account.
        assert_noop!(
            Proximity::attest_presence(
                RuntimeOrigin::signed(MERCHANT),
                SUBJECT,
                PresenceMethod::MeshNode,
                BelizeDistrict::Belize,
                100,
            ),
            Error::<Test>::NotAPermittedWitness
        );
    });
}

#[test]
fn a_mesh_owner_cannot_witness_an_in_person_tap() {
    new_test_ext().execute_with(|| {
        seed_participants();

        assert_noop!(
            Proximity::attest_presence(
                RuntimeOrigin::signed(MESH_OWNER),
                SUBJECT,
                PresenceMethod::InPersonTap,
                BelizeDistrict::Belize,
                100,
            ),
            Error::<Test>::NotAPermittedWitness
        );
    });
}

/// An anonymous witness would make perjury free, which is the whole value of an
/// attestation.
#[test]
fn a_witness_below_the_kyc_floor_cannot_attest() {
    new_test_ext().execute_with(|| {
        seed_participants();
        set_merchant(99, true);
        set_kyc(99, 1); // floor for witnesses is 2

        assert_noop!(
            Proximity::attest_presence(
                RuntimeOrigin::signed(99),
                SUBJECT,
                PresenceMethod::InPersonTap,
                BelizeDistrict::Belize,
                100,
            ),
            Error::<Test>::WitnessKycTooLow
        );
    });
}

// ============================================================================
// Who may be attested
// ============================================================================

#[test]
fn an_under_kyc_subject_cannot_be_attested() {
    new_test_ext().execute_with(|| {
        seed_participants();
        set_kyc(99, 0);

        assert_noop!(
            Proximity::attest_presence(
                RuntimeOrigin::signed(MERCHANT),
                99,
                PresenceMethod::InPersonTap,
                BelizeDistrict::Belize,
                100,
            ),
            Error::<Test>::SubjectKycTooLow
        );
    });
}

#[test]
fn a_sanctioned_subject_cannot_be_attested() {
    new_test_ext().execute_with(|| {
        seed_participants();
        set_sanctioned(SUBJECT, true);

        assert_noop!(
            Proximity::attest_presence(
                RuntimeOrigin::signed(MERCHANT),
                SUBJECT,
                PresenceMethod::InPersonTap,
                BelizeDistrict::Belize,
                100,
            ),
            Error::<Test>::SubjectSanctioned
        );
    });
}

// ============================================================================
// Lifetime
// ============================================================================

/// The witness may choose a lifetime but not an unlimited one. Otherwise a single
/// tap could authorise a land transfer a decade later.
#[test]
fn ttl_above_the_runtime_cap_is_refused() {
    new_test_ext().execute_with(|| {
        seed_participants();

        assert_noop!(
            Proximity::attest_presence(
                RuntimeOrigin::signed(MERCHANT),
                SUBJECT,
                PresenceMethod::InPersonTap,
                BelizeDistrict::Belize,
                MaxAttestationTtl::get() + 1,
            ),
            Error::<Test>::TtlTooLong
        );
    });
}

#[test]
fn exactly_the_runtime_cap_is_accepted() {
    new_test_ext().execute_with(|| {
        seed_participants();

        assert_ok!(Proximity::attest_presence(
            RuntimeOrigin::signed(MERCHANT),
            SUBJECT,
            PresenceMethod::InPersonTap,
            BelizeDistrict::Belize,
            MaxAttestationTtl::get(),
        ));
    });
}

#[test]
fn a_zero_ttl_is_refused() {
    new_test_ext().execute_with(|| {
        seed_participants();

        assert_noop!(
            Proximity::attest_presence(
                RuntimeOrigin::signed(MERCHANT),
                SUBJECT,
                PresenceMethod::InPersonTap,
                BelizeDistrict::Belize,
                0,
            ),
            Error::<Test>::TtlZero
        );
    });
}

#[test]
fn an_expired_attestation_is_not_presence() {
    new_test_ext().execute_with(|| {
        seed_participants();

        assert_ok!(Proximity::attest_presence(
            RuntimeOrigin::signed(MERCHANT),
            SUBJECT,
            PresenceMethod::InPersonTap,
            BelizeDistrict::Belize,
            10,
        ));

        System::set_block_number(12); // 1 + 10 = 11, so this is past expiry

        assert!(!Proximity::has_presence(&SUBJECT, None));
        assert_eq!(
            Proximity::consume_presence(&SUBJECT, None, 1_000),
            Err(PresenceError::NoValidAttestation)
        );
    });
}

// ============================================================================
// Consumption: one tap, one action
// ============================================================================

#[test]
fn consuming_an_attestation_removes_it() {
    new_test_ext().execute_with(|| {
        seed_participants();

        assert_ok!(Proximity::attest_presence(
            RuntimeOrigin::signed(MERCHANT),
            SUBJECT,
            PresenceMethod::InPersonTap,
            BelizeDistrict::Belize,
            100,
        ));

        assert_eq!(
            Proximity::consume_presence(&SUBJECT, None, 1_000),
            Ok(PresenceMethod::InPersonTap)
        );

        // The invariant that stops one tap authorising two transfers.
        assert!(!Proximity::has_presence(&SUBJECT, None));
        assert_eq!(
            Proximity::consume_presence(&SUBJECT, None, 1_000),
            Err(PresenceError::NoValidAttestation)
        );
    });
}

#[test]
fn a_second_check_after_consumption_fails() {
    new_test_ext().execute_with(|| {
        seed_participants();
        assert_ok!(Proximity::attest_presence(
            RuntimeOrigin::signed(MERCHANT),
            SUBJECT,
            PresenceMethod::InPersonTap,
            BelizeDistrict::Belize,
            100,
        ));
        assert_ok!(Proximity::consume_presence(&SUBJECT, None, 1_000));

        // Simulates a consumer that checked presence, then acted twice.
        for _ in 0..3 {
            assert_eq!(
                Proximity::consume_presence(&SUBJECT, None, 1_000),
                Err(PresenceError::NoValidAttestation)
            );
        }
    });
}

/// A consumer may demand fresher presence than the witness granted.
#[test]
fn a_consumer_can_reject_an_attestation_that_is_too_old() {
    new_test_ext().execute_with(|| {
        seed_participants();

        assert_ok!(Proximity::attest_presence(
            RuntimeOrigin::signed(MERCHANT),
            SUBJECT,
            PresenceMethod::InPersonTap,
            BelizeDistrict::Belize,
            1_000, // witness granted a long life
        ));

        System::set_block_number(101); // 100 blocks old

        assert_eq!(
            Proximity::consume_presence(&SUBJECT, None, 50),
            Err(PresenceError::TooOld)
        );
        // Not consumed on failure, so the caller can retry with a fresh tap
        // rather than losing the old one silently.
        assert!(Proximity::has_presence(&SUBJECT, None));
    });
}

// ============================================================================
// Method selection
// ============================================================================

/// A consumer that needs the stronger signal must not accept a mesh relay. This
/// is the call a land transfer is expected to make.
#[test]
fn requiring_in_person_tap_rejects_a_mesh_attestation() {
    new_test_ext().execute_with(|| {
        seed_participants();

        assert_ok!(Proximity::attest_presence(
            RuntimeOrigin::signed(MESH_OWNER),
            SUBJECT,
            PresenceMethod::MeshNode,
            BelizeDistrict::Belize,
            100,
        ));

        assert_eq!(
            Proximity::consume_presence(&SUBJECT, Some(PresenceMethod::InPersonTap), 1_000),
            Err(PresenceError::NoValidAttestation)
        );
        // The mesh attestation survives, so a consumer that accepts it still can.
        assert!(Proximity::has_presence(
            &SUBJECT,
            Some(PresenceMethod::MeshNode)
        ));
    });
}

#[test]
fn the_newest_matching_attestation_is_consumed() {
    new_test_ext().execute_with(|| {
        seed_participants();

        // Older mesh attestation, newer tap.
        assert_ok!(Proximity::attest_presence(
            RuntimeOrigin::signed(MESH_OWNER),
            SUBJECT,
            PresenceMethod::MeshNode,
            BelizeDistrict::Belize,
            100,
        ));
        assert_ok!(Proximity::attest_presence(
            RuntimeOrigin::signed(MERCHANT),
            SUBJECT,
            PresenceMethod::InPersonTap,
            BelizeDistrict::Cayo,
            100,
        ));

        assert_eq!(
            Proximity::consume_presence(&SUBJECT, Some(PresenceMethod::InPersonTap), 1_000),
            Ok(PresenceMethod::InPersonTap)
        );
        // The mesh one is untouched.
        assert!(Proximity::has_presence(
            &SUBJECT,
            Some(PresenceMethod::MeshNode)
        ));
    });
}

// ============================================================================
// Sanctions are re-checked at consumption
// ============================================================================

/// An attestation issued while clean must not survive the subject being
/// sanctioned afterwards.
#[test]
fn a_subject_sanctioned_after_attestation_cannot_consume() {
    new_test_ext().execute_with(|| {
        seed_participants();

        assert_ok!(Proximity::attest_presence(
            RuntimeOrigin::signed(MERCHANT),
            SUBJECT,
            PresenceMethod::InPersonTap,
            BelizeDistrict::Belize,
            100,
        ));

        set_sanctioned(SUBJECT, true);

        assert_eq!(
            Proximity::consume_presence(&SUBJECT, None, 1_000),
            Err(PresenceError::Sanctioned)
        );
        assert!(!Proximity::has_presence(&SUBJECT, None));
    });
}

// ============================================================================
// Storage bounds
// ============================================================================

#[test]
fn pending_attestations_are_bounded() {
    new_test_ext().execute_with(|| {
        seed_participants();

        for _ in 0..MaxAttestationsPerSubject::get() {
            assert_ok!(Proximity::attest_presence(
                RuntimeOrigin::signed(MERCHANT),
                SUBJECT,
                PresenceMethod::InPersonTap,
                BelizeDistrict::Belize,
                100,
            ));
        }

        assert_noop!(
            Proximity::attest_presence(
                RuntimeOrigin::signed(MERCHANT),
                SUBJECT,
                PresenceMethod::InPersonTap,
                BelizeDistrict::Belize,
                100,
            ),
            Error::<Test>::TooManyPendingAttestations
        );
    });
}

/// The capacity limit must not be a permanent lockout: once old attestations
/// expire, they are pruned and new ones fit.
#[test]
fn expired_attestations_are_pruned_to_make_room() {
    new_test_ext().execute_with(|| {
        seed_participants();

        for _ in 0..MaxAttestationsPerSubject::get() {
            assert_ok!(Proximity::attest_presence(
                RuntimeOrigin::signed(MERCHANT),
                SUBJECT,
                PresenceMethod::InPersonTap,
                BelizeDistrict::Belize,
                5,
            ));
        }

        System::set_block_number(100); // all expired

        assert_ok!(Proximity::attest_presence(
            RuntimeOrigin::signed(MERCHANT),
            SUBJECT,
            PresenceMethod::InPersonTap,
            BelizeDistrict::Belize,
            100,
        ));
    });
}

// ============================================================================
// Revocation
// ============================================================================

#[test]
fn a_witness_can_revoke_its_own_attestation() {
    new_test_ext().execute_with(|| {
        seed_participants();

        assert_ok!(Proximity::attest_presence(
            RuntimeOrigin::signed(MERCHANT),
            SUBJECT,
            PresenceMethod::InPersonTap,
            BelizeDistrict::Belize,
            100,
        ));

        assert_ok!(Proximity::revoke_presence(
            RuntimeOrigin::signed(MERCHANT),
            SUBJECT,
            0,
        ));

        assert!(!Proximity::has_presence(&SUBJECT, None));
    });
}

/// A subject must not be able to clear its own presence record — the record is
/// the point.
#[test]
fn a_subject_cannot_revoke_its_own_attestation() {
    new_test_ext().execute_with(|| {
        seed_participants();

        assert_ok!(Proximity::attest_presence(
            RuntimeOrigin::signed(MERCHANT),
            SUBJECT,
            PresenceMethod::InPersonTap,
            BelizeDistrict::Belize,
            100,
        ));

        assert_noop!(
            Proximity::revoke_presence(RuntimeOrigin::signed(SUBJECT), SUBJECT, 0),
            Error::<Test>::AttestationNotFound
        );
    });
}

#[test]
fn a_different_merchant_cannot_revoke_someone_elses_attestation() {
    new_test_ext().execute_with(|| {
        seed_participants();
        set_merchant(99, true);
        set_kyc(99, 3);

        assert_ok!(Proximity::attest_presence(
            RuntimeOrigin::signed(MERCHANT),
            SUBJECT,
            PresenceMethod::InPersonTap,
            BelizeDistrict::Belize,
            100,
        ));

        assert_noop!(
            Proximity::revoke_presence(RuntimeOrigin::signed(99), SUBJECT, 0),
            Error::<Test>::AttestationNotFound
        );
    });
}

// ============================================================================
// Nonces are unique and monotonic
// ============================================================================

#[test]
fn nonces_are_unique_across_subjects() {
    new_test_ext().execute_with(|| {
        seed_participants();
        set_kyc(21, 1);

        assert_ok!(Proximity::attest_presence(
            RuntimeOrigin::signed(MERCHANT),
            SUBJECT,
            PresenceMethod::InPersonTap,
            BelizeDistrict::Belize,
            100,
        ));
        assert_ok!(Proximity::attest_presence(
            RuntimeOrigin::signed(MERCHANT),
            21,
            PresenceMethod::InPersonTap,
            BelizeDistrict::Belize,
            100,
        ));

        assert_eq!(Proximity::next_nonce(), 2);
        assert_eq!(
            Proximity::consume_presence(&SUBJECT, None, 1_000),
            Ok(PresenceMethod::InPersonTap)
        );
        assert_eq!(
            Proximity::consume_presence(&21, None, 1_000),
            Ok(PresenceMethod::InPersonTap)
        );
    });
}
