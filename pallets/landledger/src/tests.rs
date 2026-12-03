use super::*;
use crate::mock::*;
use frame_support::{assert_noop, assert_ok};

// ============================================================================
// P1-09: a completed transfer is now TWO calls
// ============================================================================

/// Initiate a transfer and then approve it, i.e. produce a *completed* transfer.
///
/// Before P1-09 `transfer_property` moved title on its own, so every test that cared
/// about the end state called it once. That is no longer true by design: ownership
/// moves only in `approve_transfer`, which requires `GovernmentOrigin`. This helper
/// keeps the two-phase rule defined in one place instead of restated in ~20 tests.
fn transfer_and_approve(
    origin: RuntimeOrigin,
    property_id: u32,
    new_owner: u64,
    price: u128,
    transfer_type: u8,
) {
    assert_ok!(LandLedger::transfer_property(
        origin,
        property_id,
        new_owner,
        price,
        transfer_type
    ));
    let transfer_id = LandLedger::next_transfer_id().saturating_sub(1);
    assert_ok!(LandLedger::approve_transfer(
        RuntimeOrigin::root(),
        transfer_id
    ));
}

// ============================================================================
// Property Registration Tests
// ============================================================================

#[test]
fn register_property_works() {
    new_test_ext().execute_with(|| {
        let initial_balance = Balances::free_balance(ALICE);

        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Beachfront residential lot"),
            test_coordinates(0, 0),
            1000,    // 1000 sqm
            0,       // Residential
            500_000, // 500K bBZD assessed value
        ));

        // Verify property was created
        let property = LandLedger::properties(0).unwrap();
        assert_eq!(property.property_id, 0);
        assert_eq!(property.owner, ALICE);
        assert_eq!(property.area_sqm, 1000);
        assert_eq!(property.assessed_value, 500_000);
        assert!(!property.government_verified);
        assert!(!property.surveyed);

        // Verify deposit was reserved
        assert_eq!(
            Balances::free_balance(ALICE),
            initial_balance - RegistrationDeposit::get()
        );

        // Verify property ownership tracking
        let owned = LandLedger::get_owned_properties(&ALICE);
        assert_eq!(owned, vec![0]);

        // Verify NextPropertyId incremented
        assert_eq!(LandLedger::next_property_id(), 1);
    });
}

#[test]
fn register_property_requires_sufficient_balance() {
    new_test_ext().execute_with(|| {
        // Use KYC-verified account (EVE = L2) with insufficient balance
        Balances::make_free_balance_be(&EVE, 1000); // Less than RegistrationDeposit

        assert_noop!(
            LandLedger::register_property(
                RuntimeOrigin::signed(EVE),
                test_title(1),
                test_description("Property"),
                test_coordinates(0, 0),
                100,
                0,
                100_000,
            ),
            pallet_balances::Error::<Test>::InsufficientBalance
        );
    });
}

#[test]
fn register_property_validates_coordinates() {
    new_test_ext().execute_with(|| {
        // Invalid latitude (too far north - outside Belize)
        assert_noop!(
            LandLedger::register_property(
                RuntimeOrigin::signed(ALICE),
                test_title(1),
                test_description("Property"),
                (20_000_000, -88_000_000), // Latitude too high
                100,
                0,
                100_000,
            ),
            Error::<Test>::InvalidCoordinates
        );

        // Invalid longitude (too far east - outside Belize)
        assert_noop!(
            LandLedger::register_property(
                RuntimeOrigin::signed(ALICE),
                test_title(2),
                test_description("Property"),
                (17_000_000, -85_000_000), // Longitude out of range
                100,
                0,
                100_000,
            ),
            Error::<Test>::InvalidCoordinates
        );
    });
}

#[test]
fn register_property_prevents_duplicate_titles() {
    new_test_ext().execute_with(|| {
        // Register first property
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("First property"),
            test_coordinates(0, 0),
            100,
            0,
            100_000,
        ));

        // Try to register with same title number
        assert_noop!(
            LandLedger::register_property(
                RuntimeOrigin::signed(BOB),
                test_title(1), // Same title
                test_description("Second property"),
                test_coordinates(100, 100),
                200,
                0,
                200_000,
            ),
            Error::<Test>::PropertyAlreadyExists
        );
    });
}

#[test]
fn register_property_validates_description_length() {
    new_test_ext().execute_with(|| {
        // Description too long (> 256 characters)
        let long_description = "x".repeat(300);

        assert_noop!(
            LandLedger::register_property(
                RuntimeOrigin::signed(ALICE),
                test_title(1),
                long_description.into_bytes(),
                test_coordinates(0, 0),
                100,
                0,
                100_000,
            ),
            Error::<Test>::DescriptionTooLong
        );
    });
}

#[test]
fn register_property_handles_different_types() {
    new_test_ext().execute_with(|| {
        // Residential
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Residential"),
            test_coordinates(0, 0),
            100,
            0, // Residential
            100_000,
        ));

        // Tourism
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(2),
            test_description("Tourism resort"),
            test_coordinates(100, 100),
            5000,
            4, // Tourism
            2_000_000,
        ));

        let residential = LandLedger::properties(0).unwrap();
        assert_eq!(residential.property_type, PropertyType::Residential);
        assert!(!residential.is_tourism_property);

        let tourism = LandLedger::properties(1).unwrap();
        assert_eq!(tourism.property_type, PropertyType::Tourism);
        assert!(tourism.is_tourism_property);
    });
}

// ============================================================================
// Property Transfer Tests
// ============================================================================

#[test]
fn transfer_property_works() {
    new_test_ext().execute_with(|| {
        // Setup: Create property ID 1 owned by ALICE (oracle verified for ALICE)
        let property = PropertyRecord {
            property_id: 1,
            owner: ALICE,
            title_number: test_title(1).try_into().unwrap(),
            description: test_description("Property for sale").try_into().unwrap(),
            coordinates: test_coordinates(0, 0),
            area_sqm: 1000,
            property_type: PropertyType::Residential,
            assessed_value: 500_000,
            registered_at: 1,
            last_transferred: None,
            government_verified: true, // Pre-verified
            surveyed: true,
            environmental_clearance: false,
            is_tourism_property: false,
            zoning: ZoningType::UrbanResidential,
            encumbrances: BoundedVec::default(),
        };
        Properties::<Test>::insert(1, property);

        // Transfer to EVE (who has Level 2 KYC)
        transfer_and_approve(
            RuntimeOrigin::signed(ALICE),
            1, // Property ID
            EVE,
            500_000, // Transfer price
            0,       // Sale
        );

        // Verify ownership changed
        let property = LandLedger::properties(1).unwrap();
        assert_eq!(property.owner, EVE);
        assert!(property.last_transferred.is_some());

        // Verify transfer tax was collected (2.5% of 500_000 = 12_500)
        let expected_tax = 500_000 * 250 / 10000;
        let land_registry_balance = Balances::free_balance(LandLedger::account_id());
        assert_eq!(land_registry_balance, expected_tax);

        // Verify transfer record created
        let transfer = LandLedger::transfer_records(0).unwrap();
        assert_eq!(transfer.from_owner, ALICE);
        assert_eq!(transfer.to_owner, EVE);
        assert_eq!(transfer.transfer_price, 500_000);
        assert_eq!(transfer.tax_paid, expected_tax);

        // Verify NextTransferId incremented
        assert_eq!(LandLedger::next_transfer_id(), 1);
    });
}

#[test]
fn transfer_property_requires_ownership() {
    new_test_ext().execute_with(|| {
        // Setup: Create property ID 1 owned by ALICE (oracle verified)
        let property = PropertyRecord {
            property_id: 1,
            owner: ALICE,
            title_number: test_title(1).try_into().unwrap(),
            description: test_description("Property").try_into().unwrap(),
            coordinates: test_coordinates(0, 0),
            area_sqm: 100,
            property_type: PropertyType::Residential,
            assessed_value: 100_000,
            registered_at: 1,
            last_transferred: None,
            government_verified: true,
            surveyed: true,
            environmental_clearance: false,
            is_tourism_property: false,
            zoning: ZoningType::UrbanResidential,
            encumbrances: BoundedVec::default(),
        };
        Properties::<Test>::insert(1, property);

        // BOB tries to transfer ALICE's property
        assert_noop!(
            LandLedger::transfer_property(RuntimeOrigin::signed(BOB), 1, EVE, 100_000, 0,),
            Error::<Test>::NotOwner
        );
    });
}

#[test]
fn transfer_property_requires_oracle_verification() {
    new_test_ext().execute_with(|| {
        // Setup: Create property ID 200 owned by ALICE
        // Oracle only verifies properties 1-100 for ALICE, so 200 will fail verification
        let property = PropertyRecord {
            property_id: 200,
            owner: ALICE,
            title_number: test_title(200).try_into().unwrap(),
            description: test_description("Property").try_into().unwrap(),
            coordinates: test_coordinates(0, 0),
            area_sqm: 100,
            property_type: PropertyType::Residential,
            assessed_value: 100_000,
            registered_at: 1,
            last_transferred: None,
            government_verified: true,
            surveyed: true,
            environmental_clearance: false,
            is_tourism_property: false,
            zoning: ZoningType::UrbanResidential,
            encumbrances: BoundedVec::default(),
        };
        Properties::<Test>::insert(200, property);

        // Transfer should fail because Oracle doesn't verify property 200 for ALICE
        assert_noop!(
            LandLedger::transfer_property(RuntimeOrigin::signed(ALICE), 200, EVE, 100_000, 0,),
            Error::<Test>::OwnershipVerificationFailed
        );
    });
}

#[test]
fn transfer_property_checks_sanctions() {
    new_test_ext().execute_with(|| {
        // Register property ID 101 which oracle verifies for SANCTIONED account
        // We need to manipulate storage directly to test this scenario
        let property = PropertyRecord {
            property_id: 101,
            owner: SANCTIONED,
            title_number: test_title(101).try_into().unwrap(),
            description: test_description("Sanctioned property").try_into().unwrap(),
            coordinates: test_coordinates(0, 0),
            area_sqm: 100,
            property_type: PropertyType::Residential,
            assessed_value: 100_000,
            registered_at: 1,
            last_transferred: None,
            government_verified: true, // Pre-verified
            surveyed: true,
            environmental_clearance: false,
            is_tourism_property: false,
            zoning: ZoningType::UrbanResidential,
            encumbrances: BoundedVec::default(),
        };
        Properties::<Test>::insert(101, property);

        // SANCTIONED tries to transfer
        assert_noop!(
            LandLedger::transfer_property(RuntimeOrigin::signed(SANCTIONED), 101, EVE, 100_000, 0,),
            Error::<Test>::AccountSanctioned
        );
    });
}

#[test]
fn transfer_property_requires_buyer_kyc() {
    new_test_ext().execute_with(|| {
        // Setup: Create property ID 1 owned by ALICE (oracle verified)
        let property = PropertyRecord {
            property_id: 1,
            owner: ALICE,
            title_number: test_title(1).try_into().unwrap(),
            description: test_description("Property").try_into().unwrap(),
            coordinates: test_coordinates(0, 0),
            area_sqm: 100,
            property_type: PropertyType::Residential,
            assessed_value: 100_000,
            registered_at: 1,
            last_transferred: None,
            government_verified: true,
            surveyed: true,
            environmental_clearance: false,
            is_tourism_property: false,
            zoning: ZoningType::UrbanResidential,
            encumbrances: BoundedVec::default(),
        };
        Properties::<Test>::insert(1, property);

        // Transfer to LOW_KYC (Level 1 - insufficient)
        assert_noop!(
            LandLedger::transfer_property(RuntimeOrigin::signed(ALICE), 1, LOW_KYC, 100_000, 0,),
            Error::<Test>::BuyerKycInsufficient
        );

        // Transfer to NO_KYC (no KYC data)
        assert_noop!(
            LandLedger::transfer_property(RuntimeOrigin::signed(ALICE), 1, NO_KYC, 100_000, 0,),
            Error::<Test>::BuyerKycInsufficient
        );
    });
}

#[test]
fn transfer_property_requires_government_verification() {
    new_test_ext().execute_with(|| {
        // Setup: Create property ID 1 owned by ALICE (oracle verified but not government verified)
        let property = PropertyRecord {
            property_id: 1,
            owner: ALICE,
            title_number: test_title(1).try_into().unwrap(),
            description: test_description("Property").try_into().unwrap(),
            coordinates: test_coordinates(0, 0),
            area_sqm: 100,
            property_type: PropertyType::Residential,
            assessed_value: 100_000,
            registered_at: 1,
            last_transferred: None,
            government_verified: false, // NOT verified
            surveyed: true,
            environmental_clearance: false,
            is_tourism_property: false,
            zoning: ZoningType::UrbanResidential,
            encumbrances: BoundedVec::default(),
        };
        Properties::<Test>::insert(1, property);

        assert_noop!(
            LandLedger::transfer_property(RuntimeOrigin::signed(ALICE), 1, EVE, 100_000, 0,),
            Error::<Test>::PropertyNotVerified
        );
    });
}

// ============================================================================
// Government Verification Tests
// ============================================================================

#[test]
fn verify_property_works() {
    new_test_ext().execute_with(|| {
        // Register property
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Property"),
            test_coordinates(0, 0),
            100,
            0,
            100_000,
        ));

        // Initially not verified
        let property = LandLedger::properties(0).unwrap();
        assert!(!property.government_verified);

        // Government verifies
        assert_ok!(LandLedger::verify_property(RuntimeOrigin::root(), 0,));

        // Now verified
        let property = LandLedger::properties(0).unwrap();
        assert!(property.government_verified);
    });
}

#[test]
fn verify_property_requires_government_origin() {
    new_test_ext().execute_with(|| {
        // Register property
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Property"),
            test_coordinates(0, 0),
            100,
            0,
            100_000,
        ));

        // Regular user cannot verify
        assert_noop!(
            LandLedger::verify_property(RuntimeOrigin::signed(ALICE), 0,),
            sp_runtime::DispatchError::BadOrigin
        );
    });
}

#[test]
fn verify_property_fails_for_nonexistent() {
    new_test_ext().execute_with(|| {
        assert_noop!(
            LandLedger::verify_property(
                RuntimeOrigin::root(),
                999, // Doesn't exist
            ),
            Error::<Test>::PropertyNotFound
        );
    });
}

// ============================================================================
// Survey Tests
// ============================================================================

#[test]
fn survey_property_works() {
    new_test_ext().execute_with(|| {
        // Register surveyor
        assert_ok!(LandLedger::register_surveyor(RuntimeOrigin::root(), BOB,));

        // Register property
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Property"),
            test_coordinates(0, 0),
            100, // Initial area estimate
            0,
            100_000,
        ));

        // Initially not surveyed
        let property = LandLedger::properties(0).unwrap();
        assert!(!property.surveyed);
        assert_eq!(property.area_sqm, 100);

        // BOB surveys the property
        assert_ok!(LandLedger::survey_property(
            RuntimeOrigin::signed(BOB),
            0,
            150,                            // Actual measured area
            Some(test_coordinates(10, 10)), // Updated coordinates
        ));

        // Now surveyed with updated area
        let property = LandLedger::properties(0).unwrap();
        assert!(property.surveyed);
        assert_eq!(property.area_sqm, 150);
        assert_eq!(property.coordinates, test_coordinates(10, 10));
    });
}

#[test]
fn survey_property_requires_authorized_surveyor() {
    new_test_ext().execute_with(|| {
        // Register property
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Property"),
            test_coordinates(0, 0),
            100,
            0,
            100_000,
        ));

        // ALICE (not a surveyor) tries to survey
        assert_noop!(
            LandLedger::survey_property(RuntimeOrigin::signed(ALICE), 0, 150, None,),
            Error::<Test>::NotAuthorizedSurveyor
        );
    });
}

// ============================================================================
// Surveyor Registration Tests
// ============================================================================

#[test]
fn register_surveyor_works() {
    new_test_ext().execute_with(|| {
        // Initially not a surveyor
        assert!(!LandLedger::government_surveyors(BOB));

        // Government registers BOB as surveyor
        assert_ok!(LandLedger::register_surveyor(RuntimeOrigin::root(), BOB,));

        // Now registered
        assert!(LandLedger::government_surveyors(BOB));
    });
}

#[test]
fn register_surveyor_requires_government_origin() {
    new_test_ext().execute_with(|| {
        // Regular user cannot register surveyor
        assert_noop!(
            LandLedger::register_surveyor(RuntimeOrigin::signed(ALICE), BOB,),
            sp_runtime::DispatchError::BadOrigin
        );
    });
}

// ============================================================================
// Helper Function Tests
// ============================================================================

#[test]
fn get_owned_properties_works() {
    new_test_ext().execute_with(|| {
        // ALICE registers multiple properties
        for i in 1..=3 {
            assert_ok!(LandLedger::register_property(
                RuntimeOrigin::signed(ALICE),
                test_title(i),
                test_description("Property"),
                test_coordinates(i as i64 * 100, i as i64 * 100),
                100 * i,
                0,
                100_000 * i as u128,
            ));
        }

        let owned = LandLedger::get_owned_properties(&ALICE);
        assert_eq!(owned.len(), 3);
        assert_eq!(owned, vec![0, 1, 2]);

        // BOB has no properties
        assert_eq!(LandLedger::get_owned_properties(&BOB), Vec::<u32>::new());
    });
}

#[test]
fn account_id_generation_works() {
    new_test_ext().execute_with(|| {
        let account_id = LandLedger::account_id();
        // Should be deterministic based on PalletId
        assert!(account_id != 0);
    });
}

#[test]
fn remove_surveyor_works() {
    new_test_ext().execute_with(|| {
        // Register BOB as surveyor first
        assert_ok!(LandLedger::register_surveyor(RuntimeOrigin::root(), BOB,));
        assert!(LandLedger::government_surveyors(BOB));

        // Government removes surveyor
        assert_ok!(LandLedger::remove_surveyor(RuntimeOrigin::root(), BOB,));

        // BOB is no longer a surveyor
        assert!(!LandLedger::government_surveyors(BOB));
    });
}

#[test]
fn remove_surveyor_not_found_fails() {
    new_test_ext().execute_with(|| {
        // BOB was never registered
        assert_noop!(
            LandLedger::remove_surveyor(RuntimeOrigin::root(), BOB),
            Error::<Test>::SurveyorNotFound
        );
    });
}

#[test]
fn remove_surveyor_requires_government_origin() {
    new_test_ext().execute_with(|| {
        assert_ok!(LandLedger::register_surveyor(RuntimeOrigin::root(), BOB));

        assert_noop!(
            LandLedger::remove_surveyor(RuntimeOrigin::signed(ALICE), BOB),
            sp_runtime::DispatchError::BadOrigin
        );
    });
}

// ============================================================================
// Extended Property Type Tests
// ============================================================================

#[test]
fn register_commercial_property() {
    new_test_ext().execute_with(|| {
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Commercial building"),
            test_coordinates(0, 0),
            500,
            1, // Commercial
            1_000_000,
        ));
        let prop = LandLedger::properties(0).unwrap();
        assert_eq!(prop.property_type, PropertyType::Commercial);
        assert!(!prop.is_tourism_property);
        assert!(!prop.environmental_clearance);
    });
}

#[test]
fn register_agricultural_property() {
    new_test_ext().execute_with(|| {
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Farm land"),
            test_coordinates(0, 0),
            10000,
            2, // Agricultural
            300_000,
        ));
        let prop = LandLedger::properties(0).unwrap();
        assert_eq!(prop.property_type, PropertyType::Agricultural);
        assert!(!prop.is_tourism_property);
        assert!(!prop.environmental_clearance);
    });
}

#[test]
fn register_industrial_property() {
    new_test_ext().execute_with(|| {
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Factory zone"),
            test_coordinates(0, 0),
            2000,
            3, // Industrial
            800_000,
        ));
        let prop = LandLedger::properties(0).unwrap();
        assert_eq!(prop.property_type, PropertyType::Industrial);
    });
}

#[test]
fn register_government_property() {
    new_test_ext().execute_with(|| {
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Government office"),
            test_coordinates(0, 0),
            300,
            5, // Government
            2_000_000,
        ));
        let prop = LandLedger::properties(0).unwrap();
        assert_eq!(prop.property_type, PropertyType::Government);
        assert!(!prop.environmental_clearance);
    });
}

#[test]
fn register_protected_property_sets_environmental_clearance() {
    new_test_ext().execute_with(|| {
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Conservation area"),
            test_coordinates(0, 0),
            50000,
            6, // Protected
            100_000,
        ));
        let prop = LandLedger::properties(0).unwrap();
        assert_eq!(prop.property_type, PropertyType::Protected);
        // Protected type auto-sets environmental_clearance = true
        assert!(prop.environmental_clearance);
        assert!(!prop.is_tourism_property);
    });
}

#[test]
fn register_undeveloped_property() {
    new_test_ext().execute_with(|| {
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Raw land"),
            test_coordinates(0, 0),
            8000,
            7, // Undeveloped
            50_000,
        ));
        let prop = LandLedger::properties(0).unwrap();
        assert_eq!(prop.property_type, PropertyType::Undeveloped);
        assert!(!prop.environmental_clearance);
    });
}

#[test]
fn invalid_property_type_defaults_to_residential() {
    new_test_ext().execute_with(|| {
        // property_type_index >= 8 defaults to Residential
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Unknown type"),
            test_coordinates(0, 0),
            100,
            99, // Invalid index
            100_000,
        ));
        let prop = LandLedger::properties(0).unwrap();
        assert_eq!(prop.property_type, PropertyType::Residential);
    });
}

// ============================================================================
// Extended Transfer Type Tests
// ============================================================================

/// Helper to create a pre-verified property for transfer tests
fn setup_verified_property(owner: u64, property_id: u32) {
    let property = PropertyRecord {
        property_id,
        owner,
        title_number: test_title(property_id).try_into().unwrap(),
        description: test_description("Transfer test").try_into().unwrap(),
        coordinates: test_coordinates(0, 0),
        area_sqm: 100,
        property_type: PropertyType::Residential,
        assessed_value: 100_000,
        registered_at: 1,
        last_transferred: None,
        government_verified: true,
        surveyed: true,
        environmental_clearance: false,
        is_tourism_property: false,
        zoning: ZoningType::UrbanResidential,
        encumbrances: BoundedVec::default(),
    };
    Properties::<Test>::insert(property_id, property);
    PropertyOwners::<Test>::mutate(owner, |props| {
        let _ = props.try_push(property_id);
    });
}

#[test]
fn transfer_property_gift_type() {
    new_test_ext().execute_with(|| {
        setup_verified_property(ALICE, 1);
        transfer_and_approve(
            RuntimeOrigin::signed(ALICE),
            1,
            EVE,
            0, // Gift - zero price
            1, // Gift type
        );
        let prop = LandLedger::properties(1).unwrap();
        assert_eq!(prop.owner, EVE);
        let transfer = LandLedger::transfer_records(0).unwrap();
        assert_eq!(transfer.transfer_type, TransferType::Gift);
        assert_eq!(transfer.transfer_price, 0);
        assert_eq!(transfer.tax_paid, 0);
    });
}

#[test]
fn transfer_property_inheritance_type() {
    new_test_ext().execute_with(|| {
        setup_verified_property(ALICE, 1);
        transfer_and_approve(
            RuntimeOrigin::signed(ALICE),
            1,
            EVE,
            200_000,
            2, // Inheritance
        );
        let transfer = LandLedger::transfer_records(0).unwrap();
        assert_eq!(transfer.transfer_type, TransferType::Inheritance);
    });
}

#[test]
fn transfer_property_government_acquisition_type() {
    new_test_ext().execute_with(|| {
        setup_verified_property(ALICE, 1);
        transfer_and_approve(
            RuntimeOrigin::signed(ALICE),
            1,
            EVE,
            1_000_000,
            3, // GovernmentAcquisition
        );
        let transfer = LandLedger::transfer_records(0).unwrap();
        assert_eq!(transfer.transfer_type, TransferType::GovernmentAcquisition);
    });
}

#[test]
fn transfer_property_foreclosure_type() {
    new_test_ext().execute_with(|| {
        setup_verified_property(ALICE, 1);
        transfer_and_approve(
            RuntimeOrigin::signed(ALICE),
            1,
            EVE,
            300_000,
            4, // Foreclosure
        );
        let transfer = LandLedger::transfer_records(0).unwrap();
        assert_eq!(transfer.transfer_type, TransferType::Foreclosure);
    });
}

#[test]
fn transfer_property_court_order_type() {
    new_test_ext().execute_with(|| {
        setup_verified_property(ALICE, 1);
        transfer_and_approve(
            RuntimeOrigin::signed(ALICE),
            1,
            EVE,
            0,
            5, // CourtOrder
        );
        let transfer = LandLedger::transfer_records(0).unwrap();
        assert_eq!(transfer.transfer_type, TransferType::CourtOrder);
    });
}

#[test]
fn invalid_transfer_type_defaults_to_sale() {
    new_test_ext().execute_with(|| {
        setup_verified_property(ALICE, 1);
        transfer_and_approve(
            RuntimeOrigin::signed(ALICE),
            1,
            EVE,
            100_000,
            99, // Invalid - defaults to Sale
        );
        let transfer = LandLedger::transfer_records(0).unwrap();
        assert_eq!(transfer.transfer_type, TransferType::Sale);
    });
}

// ============================================================================
// Transfer Edge Case Tests
// ============================================================================

#[test]
fn transfer_property_not_found() {
    new_test_ext().execute_with(|| {
        assert_noop!(
            LandLedger::transfer_property(
                RuntimeOrigin::signed(ALICE),
                999, // Nonexistent
                EVE,
                100_000,
                0,
            ),
            Error::<Test>::PropertyNotFound
        );
    });
}

#[test]
fn transfer_property_buyer_sanctioned() {
    new_test_ext().execute_with(|| {
        // Property 1, owner ALICE (oracle verifies props 1-100 for accounts 1-3)
        setup_verified_property(ALICE, 1);
        // Transfer to SANCTIONED (account 666) - buyer is sanctioned
        assert_noop!(
            LandLedger::transfer_property(RuntimeOrigin::signed(ALICE), 1, SANCTIONED, 100_000, 0,),
            Error::<Test>::AccountSanctioned
        );
    });
}

#[test]
fn transfer_property_zero_price_no_tax() {
    new_test_ext().execute_with(|| {
        setup_verified_property(ALICE, 1);
        let alice_before = Balances::free_balance(ALICE);
        transfer_and_approve(
            RuntimeOrigin::signed(ALICE),
            1,
            EVE,
            0, // Zero price
            0,
        );
        // No tax should be deducted
        assert_eq!(Balances::free_balance(ALICE), alice_before);
        let transfer = LandLedger::transfer_records(0).unwrap();
        assert_eq!(transfer.tax_paid, 0);
    });
}

#[test]
fn transfer_property_updates_ownership_lists() {
    new_test_ext().execute_with(|| {
        setup_verified_property(ALICE, 1);
        // Verify ownership before
        assert_eq!(LandLedger::get_owned_properties(&ALICE), vec![1]);
        assert_eq!(LandLedger::get_owned_properties(&EVE), Vec::<u32>::new());

        transfer_and_approve(RuntimeOrigin::signed(ALICE), 1, EVE, 100_000, 0);

        // Verify ownership after: ALICE loses property, EVE gains it
        assert_eq!(LandLedger::get_owned_properties(&ALICE), Vec::<u32>::new());
        assert_eq!(LandLedger::get_owned_properties(&EVE), vec![1]);
    });
}

#[test]
fn sequential_transfers_chain() {
    new_test_ext().execute_with(|| {
        // Property 1 owned by ALICE, transferred A→B→C
        // We need oracle-verified properties. Oracle verifies 1-100 for accounts 1-3.
        // ALICE=1, BOB=2, CHARLIE=3 all have KYC L3.
        // But we need EVE(10) to have verified property too. Let's use direct setup.
        setup_verified_property(ALICE, 1);

        // A → B (BOB has KYC L3, account 2)
        transfer_and_approve(RuntimeOrigin::signed(ALICE), 1, BOB, 500_000, 0);
        assert_eq!(LandLedger::properties(1).unwrap().owner, BOB);
        assert_eq!(LandLedger::next_transfer_id(), 1);

        // B → C (CHARLIE has KYC L3, account 3)
        // Oracle verifies property 1 for account 2 (BOB)
        transfer_and_approve(RuntimeOrigin::signed(BOB), 1, CHARLIE, 600_000, 0);
        assert_eq!(LandLedger::properties(1).unwrap().owner, CHARLIE);
        assert_eq!(LandLedger::next_transfer_id(), 2);

        // Verify full chain
        assert_eq!(LandLedger::get_owned_properties(&ALICE), Vec::<u32>::new());
        assert_eq!(LandLedger::get_owned_properties(&BOB), Vec::<u32>::new());
        assert_eq!(LandLedger::get_owned_properties(&CHARLIE), vec![1]);

        // Both transfer records exist
        let t0 = LandLedger::transfer_records(0).unwrap();
        assert_eq!(t0.from_owner, ALICE);
        assert_eq!(t0.to_owner, BOB);
        let t1 = LandLedger::transfer_records(1).unwrap();
        assert_eq!(t1.from_owner, BOB);
        assert_eq!(t1.to_owner, CHARLIE);
    });
}

#[test]
fn transfer_tax_computed_correctly_for_large_price() {
    new_test_ext().execute_with(|| {
        setup_verified_property(ALICE, 1);
        let price: u128 = 10_000_000; // 10M
        let expected_tax = price * 250 / 10000; // 2.5% = 250,000

        transfer_and_approve(RuntimeOrigin::signed(ALICE), 1, EVE, price, 0);

        let transfer = LandLedger::transfer_records(0).unwrap();
        assert_eq!(transfer.tax_paid, expected_tax);

        let registry_balance = Balances::free_balance(LandLedger::account_id());
        assert_eq!(registry_balance, expected_tax);
    });
}

// ============================================================================
// Coordinate Boundary Tests
// ============================================================================

#[test]
fn register_property_at_min_latitude_boundary() {
    new_test_ext().execute_with(|| {
        // Exactly at min latitude (15_000_000)
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("South boundary"),
            (15_000_000, -88_000_000),
            100,
            0,
            100_000,
        ));
        assert!(LandLedger::properties(0).is_some());
    });
}

#[test]
fn register_property_at_max_latitude_boundary() {
    new_test_ext().execute_with(|| {
        // Exactly at max latitude (19_000_000)
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("North boundary"),
            (19_000_000, -88_000_000),
            100,
            0,
            100_000,
        ));
        assert!(LandLedger::properties(0).is_some());
    });
}

#[test]
fn register_property_at_min_longitude_boundary() {
    new_test_ext().execute_with(|| {
        // Exactly at min longitude (-90_000_000)
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("West boundary"),
            (17_000_000, -90_000_000),
            100,
            0,
            100_000,
        ));
        assert!(LandLedger::properties(0).is_some());
    });
}

#[test]
fn register_property_at_max_longitude_boundary() {
    new_test_ext().execute_with(|| {
        // Exactly at max longitude (-87_000_000)
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("East boundary"),
            (17_000_000, -87_000_000),
            100,
            0,
            100_000,
        ));
        assert!(LandLedger::properties(0).is_some());
    });
}

#[test]
fn register_property_just_outside_latitude_boundaries() {
    new_test_ext().execute_with(|| {
        // One below min latitude
        assert_noop!(
            LandLedger::register_property(
                RuntimeOrigin::signed(ALICE),
                test_title(1),
                test_description("Too far south"),
                (14_999_999, -88_000_000),
                100,
                0,
                100_000,
            ),
            Error::<Test>::InvalidCoordinates
        );
        // One above max latitude
        assert_noop!(
            LandLedger::register_property(
                RuntimeOrigin::signed(ALICE),
                test_title(2),
                test_description("Too far north"),
                (19_000_001, -88_000_000),
                100,
                0,
                100_000,
            ),
            Error::<Test>::InvalidCoordinates
        );
    });
}

#[test]
fn register_property_just_outside_longitude_boundaries() {
    new_test_ext().execute_with(|| {
        // One below min longitude
        assert_noop!(
            LandLedger::register_property(
                RuntimeOrigin::signed(ALICE),
                test_title(1),
                test_description("Too far west"),
                (17_000_000, -90_000_001),
                100,
                0,
                100_000,
            ),
            Error::<Test>::InvalidCoordinates
        );
        // One above max longitude
        assert_noop!(
            LandLedger::register_property(
                RuntimeOrigin::signed(ALICE),
                test_title(2),
                test_description("Too far east"),
                (17_000_000, -86_999_999),
                100,
                0,
                100_000,
            ),
            Error::<Test>::InvalidCoordinates
        );
    });
}

// ============================================================================
// Title & Description Edge Cases
// ============================================================================

#[test]
fn register_property_title_too_long_fails() {
    new_test_ext().execute_with(|| {
        // Title bounded to 64 bytes — exceeding that triggers DescriptionTooLong (reused error)
        let long_title = "X".repeat(65).into_bytes();
        assert_noop!(
            LandLedger::register_property(
                RuntimeOrigin::signed(ALICE),
                long_title,
                test_description("Property"),
                test_coordinates(0, 0),
                100,
                0,
                100_000,
            ),
            Error::<Test>::DescriptionTooLong
        );
    });
}

#[test]
fn register_property_title_at_max_length_succeeds() {
    new_test_ext().execute_with(|| {
        // Exactly 64 bytes should work
        let title_64 = "A".repeat(64).into_bytes();
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            title_64,
            test_description("Prop"),
            test_coordinates(0, 0),
            100,
            0,
            100_000,
        ));
        assert!(LandLedger::properties(0).is_some());
    });
}

#[test]
fn register_property_description_at_max_length_succeeds() {
    new_test_ext().execute_with(|| {
        // Exactly 256 bytes should work
        let desc_256 = "B".repeat(256).into_bytes();
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            desc_256,
            test_coordinates(0, 0),
            100,
            0,
            100_000,
        ));
        assert!(LandLedger::properties(0).is_some());
    });
}

#[test]
fn register_property_empty_title_and_description() {
    new_test_ext().execute_with(|| {
        // Empty title and description should be valid (no minimum enforced)
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            Vec::new(),
            Vec::new(),
            test_coordinates(0, 0),
            100,
            0,
            100_000,
        ));
        let prop = LandLedger::properties(0).unwrap();
        assert!(prop.title_number.is_empty());
        assert!(prop.description.is_empty());
    });
}

// ============================================================================
// Verification Edge Cases
// ============================================================================

#[test]
fn double_verification_is_idempotent() {
    new_test_ext().execute_with(|| {
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Property"),
            test_coordinates(0, 0),
            100,
            0,
            100_000,
        ));
        // Verify once
        assert_ok!(LandLedger::verify_property(RuntimeOrigin::root(), 0));
        assert!(LandLedger::properties(0).unwrap().government_verified);
        // Verify again — no error
        assert_ok!(LandLedger::verify_property(RuntimeOrigin::root(), 0));
        assert!(LandLedger::properties(0).unwrap().government_verified);
    });
}

// ============================================================================
// Survey Edge Cases
// ============================================================================

#[test]
fn survey_property_without_coordinate_update() {
    new_test_ext().execute_with(|| {
        assert_ok!(LandLedger::register_surveyor(RuntimeOrigin::root(), BOB));
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Property"),
            test_coordinates(0, 0),
            100,
            0,
            100_000,
        ));
        let original_coords = LandLedger::properties(0).unwrap().coordinates;

        // Survey with None coordinates — should keep original
        assert_ok!(LandLedger::survey_property(
            RuntimeOrigin::signed(BOB),
            0,
            200,
            None,
        ));
        let prop = LandLedger::properties(0).unwrap();
        assert!(prop.surveyed);
        assert_eq!(prop.area_sqm, 200);
        assert_eq!(prop.coordinates, original_coords);
    });
}

#[test]
fn survey_property_not_found() {
    new_test_ext().execute_with(|| {
        assert_ok!(LandLedger::register_surveyor(RuntimeOrigin::root(), BOB));
        assert_noop!(
            LandLedger::survey_property(
                RuntimeOrigin::signed(BOB),
                999, // Nonexistent
                200,
                None,
            ),
            Error::<Test>::PropertyNotFound
        );
    });
}

#[test]
fn double_survey_updates_values() {
    new_test_ext().execute_with(|| {
        assert_ok!(LandLedger::register_surveyor(RuntimeOrigin::root(), BOB));
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Property"),
            test_coordinates(0, 0),
            100,
            0,
            100_000,
        ));

        // First survey
        assert_ok!(LandLedger::survey_property(
            RuntimeOrigin::signed(BOB),
            0,
            200,
            Some(test_coordinates(10, 10)),
        ));
        assert_eq!(LandLedger::properties(0).unwrap().area_sqm, 200);

        // Second survey — updates again
        assert_ok!(LandLedger::survey_property(
            RuntimeOrigin::signed(BOB),
            0,
            250,
            Some(test_coordinates(20, 20)),
        ));
        let prop = LandLedger::properties(0).unwrap();
        assert!(prop.surveyed);
        assert_eq!(prop.area_sqm, 250);
        assert_eq!(prop.coordinates, test_coordinates(20, 20));
    });
}

#[test]
fn removed_surveyor_cannot_survey() {
    new_test_ext().execute_with(|| {
        assert_ok!(LandLedger::register_surveyor(RuntimeOrigin::root(), BOB));
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Property"),
            test_coordinates(0, 0),
            100,
            0,
            100_000,
        ));

        // Remove BOB as surveyor
        assert_ok!(LandLedger::remove_surveyor(RuntimeOrigin::root(), BOB));

        // BOB can no longer survey
        assert_noop!(
            LandLedger::survey_property(RuntimeOrigin::signed(BOB), 0, 200, None,),
            Error::<Test>::NotAuthorizedSurveyor
        );
    });
}

// ============================================================================
// Surveyor Registration Edge Cases
// ============================================================================

#[test]
fn re_register_surveyor_is_idempotent() {
    new_test_ext().execute_with(|| {
        assert_ok!(LandLedger::register_surveyor(RuntimeOrigin::root(), BOB));
        assert!(LandLedger::government_surveyors(BOB));
        // Register again — no error
        assert_ok!(LandLedger::register_surveyor(RuntimeOrigin::root(), BOB));
        assert!(LandLedger::government_surveyors(BOB));
    });
}

// ============================================================================
// PropertyByTitle Storage Tests
// ============================================================================

#[test]
fn property_by_title_lookup_works() {
    new_test_ext().execute_with(|| {
        let title = test_title(42);
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            title.clone(),
            test_description("Titled property"),
            test_coordinates(0, 0),
            100,
            0,
            100_000,
        ));

        // Compute hash the same way pallet does
        let title_bounded: BoundedVec<u8, ConstU32<64>> = title.try_into().unwrap();
        let title_hash = sp_io::hashing::blake2_256(&title_bounded);
        assert_eq!(LandLedger::property_by_title(title_hash), Some(0));
    });
}

#[test]
fn multiple_properties_have_distinct_title_hashes() {
    new_test_ext().execute_with(|| {
        for i in 1..=5 {
            assert_ok!(LandLedger::register_property(
                RuntimeOrigin::signed(ALICE),
                test_title(i),
                test_description("Prop"),
                test_coordinates(i as i64 * 100, i as i64 * 100),
                100,
                0,
                100_000,
            ));
        }
        assert_eq!(LandLedger::next_property_id(), 5);

        // Each title maps to a different property ID
        for i in 1..=5u32 {
            let title_bounded: BoundedVec<u8, ConstU32<64>> = test_title(i).try_into().unwrap();
            let hash = sp_io::hashing::blake2_256(&title_bounded);
            assert_eq!(LandLedger::property_by_title(hash), Some(i - 1));
        }
    });
}

// ============================================================================
// Event Emission Tests
// ============================================================================

#[test]
fn register_property_emits_event() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);
        let title = test_title(1);
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            title.clone(),
            test_description("Event test"),
            test_coordinates(0, 0),
            100,
            0,
            100_000,
        ));
        System::assert_has_event(
            Event::PropertyRegistered {
                property_id: 0,
                owner: ALICE,
                title_number: title,
            }
            .into(),
        );
    });
}

#[test]
fn transfer_property_emits_event() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);
        setup_verified_property(ALICE, 1);
        transfer_and_approve(RuntimeOrigin::signed(ALICE), 1, EVE, 200_000, 0);
        System::assert_has_event(
            Event::PropertyTransferred {
                property_id: 1,
                from_owner: ALICE,
                to_owner: EVE,
                transfer_price: 200_000,
                transfer_id: 0,
            }
            .into(),
        );
    });
}

#[test]
fn verify_property_emits_event() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Property"),
            test_coordinates(0, 0),
            100,
            0,
            100_000,
        ));
        assert_ok!(LandLedger::verify_property(RuntimeOrigin::root(), 0));
        System::assert_has_event(
            Event::PropertyVerified {
                property_id: 0,
                verifier: LandLedger::account_id(),
            }
            .into(),
        );
    });
}

#[test]
fn survey_property_emits_event() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);
        assert_ok!(LandLedger::register_surveyor(RuntimeOrigin::root(), BOB));
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Property"),
            test_coordinates(0, 0),
            100,
            0,
            100_000,
        ));
        assert_ok!(LandLedger::survey_property(
            RuntimeOrigin::signed(BOB),
            0,
            300,
            None,
        ));
        System::assert_has_event(
            Event::PropertySurveyed {
                property_id: 0,
                surveyor: BOB,
                area_sqm: 300,
            }
            .into(),
        );
    });
}

#[test]
fn register_surveyor_emits_event() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);
        assert_ok!(LandLedger::register_surveyor(RuntimeOrigin::root(), BOB));
        System::assert_has_event(Event::SurveyorRegistered { surveyor: BOB }.into());
    });
}

#[test]
fn remove_surveyor_emits_event() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);
        assert_ok!(LandLedger::register_surveyor(RuntimeOrigin::root(), BOB));
        assert_ok!(LandLedger::remove_surveyor(RuntimeOrigin::root(), BOB));
        System::assert_has_event(Event::SurveyorRemoved { surveyor: BOB }.into());
    });
}

// ============================================================================
// Temporal Anchoring Tests
// ============================================================================

#[test]
fn registration_creates_temporal_anchor() {
    new_test_ext().execute_with(|| {
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Anchored property"),
            test_coordinates(0, 0),
            100,
            0,
            100_000,
        ));
        // PropertyAnchorChain should have an entry for property 0
        let anchor_hash = PropertyAnchorChain::<Test>::get(0);
        assert!(
            anchor_hash.is_some(),
            "Anchor hash should exist after registration"
        );

        // The anchor itself should exist in LandAnchors
        let anchor = LandAnchors::<Test>::get(anchor_hash.unwrap());
        assert!(anchor.is_some(), "Temporal anchor record should exist");
        let anchor = anchor.unwrap();
        assert_eq!(anchor.version, 0); // Genesis anchor
        assert!(anchor.previous_hash.is_none()); // No predecessor
        assert_eq!(anchor.anchor_type, AnchorType::LandTitle);
    });
}

#[test]
fn transfer_updates_temporal_anchor_chain() {
    new_test_ext().execute_with(|| {
        // Start from ID=1 so oracle verifies (verifies 1-100 for accounts 1-3)
        NextPropertyId::<Test>::put(1);
        // Register property (creates genesis anchor)
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Property"),
            test_coordinates(0, 0),
            100,
            0,
            100_000,
        ));
        let genesis_hash = PropertyAnchorChain::<Test>::get(1).unwrap();

        // Verify and survey and transfer
        assert_ok!(LandLedger::verify_property(RuntimeOrigin::root(), 1));
        assert_ok!(LandLedger::register_surveyor(RuntimeOrigin::root(), ALICE));
        assert_ok!(LandLedger::survey_property(
            RuntimeOrigin::signed(ALICE),
            1,
            100,
            None
        ));
        transfer_and_approve(RuntimeOrigin::signed(ALICE), 1, EVE, 100_000, 0);

        // Anchor chain should be updated
        let new_hash = PropertyAnchorChain::<Test>::get(1).unwrap();
        assert_ne!(
            new_hash, genesis_hash,
            "Anchor hash should change after transfer"
        );

        // New anchor links back to genesis
        let new_anchor = LandAnchors::<Test>::get(new_hash).unwrap();
        assert_eq!(new_anchor.version, 1);
        assert_eq!(new_anchor.previous_hash, Some(genesis_hash));
    });
}

#[test]
fn anchor_chain_structure_is_consistent() {
    new_test_ext().execute_with(|| {
        // Start from ID=1 so oracle verifies
        NextPropertyId::<Test>::put(1);
        // Register property
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Chain test"),
            test_coordinates(0, 0),
            100,
            0,
            100_000,
        ));
        assert_ok!(LandLedger::verify_property(RuntimeOrigin::root(), 1));
        assert_ok!(LandLedger::register_surveyor(RuntimeOrigin::root(), ALICE));
        assert_ok!(LandLedger::survey_property(
            RuntimeOrigin::signed(ALICE),
            1,
            100,
            None
        ));

        // Transfer creates second anchor in chain
        transfer_and_approve(RuntimeOrigin::signed(ALICE), 1, EVE, 50_000, 0);

        let latest_hash = PropertyAnchorChain::<Test>::get(1).unwrap();
        let latest = LandAnchors::<Test>::get(latest_hash).unwrap();

        // Verify structural integrity: version incremented, links back
        assert_eq!(latest.version, 1);
        assert!(latest.previous_hash.is_some());

        // Follow previous link to genesis
        let genesis = LandAnchors::<Test>::get(latest.previous_hash.unwrap()).unwrap();
        assert_eq!(genesis.version, 0);
        assert!(genesis.previous_hash.is_none());
        assert_eq!(genesis.anchor_type, AnchorType::LandTitle);
    });
}

#[test]
fn anchor_chain_grows_with_multiple_transfers() {
    new_test_ext().execute_with(|| {
        // Start from ID=1 so oracle verifies (1-100 for accounts 1-3)
        NextPropertyId::<Test>::put(1);
        // Register and verify
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Multi-transfer"),
            test_coordinates(0, 0),
            100,
            0,
            100_000,
        ));
        assert_ok!(LandLedger::verify_property(RuntimeOrigin::root(), 1));
        assert_ok!(LandLedger::register_surveyor(RuntimeOrigin::root(), ALICE));
        assert_ok!(LandLedger::survey_property(
            RuntimeOrigin::signed(ALICE),
            1,
            100,
            None
        ));

        let hash0 = PropertyAnchorChain::<Test>::get(1).unwrap();

        // Transfer A → B
        transfer_and_approve(RuntimeOrigin::signed(ALICE), 1, BOB, 100_000, 0);
        let hash1 = PropertyAnchorChain::<Test>::get(1).unwrap();
        assert_ne!(hash0, hash1);

        // Transfer B → C
        transfer_and_approve(RuntimeOrigin::signed(BOB), 1, CHARLIE, 200_000, 0);
        let hash2 = PropertyAnchorChain::<Test>::get(1).unwrap();
        assert_ne!(hash1, hash2);

        // Verify chain: version should be 2 at head
        let anchor2 = LandAnchors::<Test>::get(hash2).unwrap();
        assert_eq!(anchor2.version, 2);
        assert_eq!(anchor2.previous_hash, Some(hash1));
    });
}

#[test]
fn get_latest_anchor_resolves_any_content_hash_to_the_chain_tip() {
    new_test_ext().execute_with(|| {
        // Start from ID=1 so oracle verifies (1-100 for accounts 1-3)
        NextPropertyId::<Test>::put(1);
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Content hash index"),
            test_coordinates(0, 0),
            100,
            0,
            100_000,
        ));
        assert_ok!(LandLedger::verify_property(RuntimeOrigin::root(), 1));
        assert_ok!(LandLedger::register_surveyor(RuntimeOrigin::root(), ALICE));
        assert_ok!(LandLedger::survey_property(
            RuntimeOrigin::signed(ALICE),
            1,
            100,
            None
        ));

        let genesis_anchor = PropertyAnchorChain::<Test>::get(1).unwrap();
        let genesis_content = LandAnchors::<Test>::get(genesis_anchor)
            .unwrap()
            .content_hash;

        // A lone anchor is its own chain tip.
        assert_eq!(
            <LandLedger as TemporalAnchoring<_>>::get_latest_anchor(genesis_content),
            Some(genesis_anchor),
        );

        transfer_and_approve(RuntimeOrigin::signed(ALICE), 1, EVE, 100_000, 0);

        let head_anchor = PropertyAnchorChain::<Test>::get(1).unwrap();
        let head_content = LandAnchors::<Test>::get(head_anchor).unwrap().content_hash;
        assert_ne!(head_anchor, genesis_anchor);

        // The genesis content hash now resolves forward to the new tip...
        assert_eq!(
            <LandLedger as TemporalAnchoring<_>>::get_latest_anchor(genesis_content),
            Some(head_anchor),
        );
        // ...and so does the newest content hash.
        assert_eq!(
            <LandLedger as TemporalAnchoring<_>>::get_latest_anchor(head_content),
            Some(head_anchor),
        );
    });
}

#[test]
fn get_latest_anchor_returns_none_for_unanchored_content() {
    new_test_ext().execute_with(|| {
        assert_eq!(
            <LandLedger as TemporalAnchoring<_>>::get_latest_anchor([0xAB; 32]),
            None,
        );
    });
}

// ============================================================================
// Zoning Tests
// ============================================================================

#[test]
fn property_defaults_to_mixed_use_zoning() {
    new_test_ext().execute_with(|| {
        // ZoningMap is empty in tests, so default should be MixedUse
        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Property"),
            test_coordinates(0, 0),
            100,
            0,
            100_000,
        ));
        assert_eq!(
            LandLedger::properties(0).unwrap().zoning,
            ZoningType::MixedUse
        );
    });
}

#[test]
fn zoning_map_overrides_default() {
    new_test_ext().execute_with(|| {
        // Set up zoning for specific coordinates
        let coords = test_coordinates(500, 500);
        ZoningMap::<Test>::insert(coords.0, coords.1, ZoningType::TourismDevelopment);

        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Tourism zone"),
            coords,
            100,
            4, // Tourism
            100_000,
        ));
        assert_eq!(
            LandLedger::properties(0).unwrap().zoning,
            ZoningType::TourismDevelopment
        );
    });
}

// ============================================================================
// Multiple Properties Per Account Tests
// ============================================================================

#[test]
fn account_can_own_many_properties() {
    new_test_ext().execute_with(|| {
        for i in 1..=10u32 {
            assert_ok!(LandLedger::register_property(
                RuntimeOrigin::signed(ALICE),
                test_title(i),
                test_description("Multi"),
                test_coordinates(i as i64 * 100, i as i64 * 100),
                100,
                0,
                100_000,
            ));
        }
        let owned = LandLedger::get_owned_properties(&ALICE);
        assert_eq!(owned.len(), 10);
        for i in 0..10u32 {
            assert!(owned.contains(&i));
        }
    });
}

#[test]
fn transfer_one_of_many_leaves_rest() {
    new_test_ext().execute_with(|| {
        // Register 3 properties
        for i in 1..=3u32 {
            assert_ok!(LandLedger::register_property(
                RuntimeOrigin::signed(ALICE),
                test_title(i),
                test_description("Prop"),
                test_coordinates(i as i64 * 100, i as i64 * 100),
                100,
                0,
                100_000,
            ));
        }

        // Verify all via gov and manually set verified on the storage-inserted one
        // Register via extrinsic so we use the proper PropertyOwners path.
        // Verify property 1 (id=1)
        assert_ok!(LandLedger::verify_property(RuntimeOrigin::root(), 1));

        // Set oracle-compatible property_id to 1 so oracle verifies
        // Properties 0,1,2 were created. Transfer prop 1 which has oracle-verified id 1.
        // Oracle verifies property_id 1-100 for accounts 1-3 (ALICE=1).

        // Mark property 1 as government_verified
        Properties::<Test>::mutate(1, |p| {
            if let Some(ref mut prop) = p {
                prop.government_verified = true;
                prop.surveyed = true;
            }
        });

        transfer_and_approve(RuntimeOrigin::signed(ALICE), 1, EVE, 100_000, 0);

        // ALICE still owns 0 and 2
        let alice_owned = LandLedger::get_owned_properties(&ALICE);
        assert_eq!(alice_owned.len(), 2);
        assert!(alice_owned.contains(&0));
        assert!(alice_owned.contains(&2));
        assert!(!alice_owned.contains(&1));

        // EVE now owns just 1
        assert_eq!(LandLedger::get_owned_properties(&EVE), vec![1]);
    });
}

// ============================================================================
// NextPropertyId / NextTransferId Counter Tests
// ============================================================================

#[test]
fn next_property_id_increments_correctly() {
    new_test_ext().execute_with(|| {
        assert_eq!(LandLedger::next_property_id(), 0);
        for i in 1..=5u32 {
            assert_ok!(LandLedger::register_property(
                RuntimeOrigin::signed(ALICE),
                test_title(i),
                test_description("Prop"),
                test_coordinates(i as i64 * 100, i as i64 * 100),
                100,
                0,
                100_000,
            ));
            assert_eq!(LandLedger::next_property_id(), i);
        }
    });
}

#[test]
fn next_transfer_id_increments_correctly() {
    new_test_ext().execute_with(|| {
        assert_eq!(LandLedger::next_transfer_id(), 0);
        // Set up 3 properties and transfer them sequentially
        for i in 1..=3u32 {
            setup_verified_property(ALICE, i);
        }

        for i in 1..=3u32 {
            transfer_and_approve(RuntimeOrigin::signed(ALICE), i, EVE, 100_000, 0);
            assert_eq!(LandLedger::next_transfer_id(), i);
        }
    });
}

// ============================================================================
// Registration Deposit Tests
// ============================================================================

#[test]
fn registration_reserves_exact_deposit() {
    new_test_ext().execute_with(|| {
        let before = Balances::free_balance(ALICE);
        let reserved_before = Balances::reserved_balance(ALICE);

        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Prop"),
            test_coordinates(0, 0),
            100,
            0,
            100_000,
        ));

        assert_eq!(Balances::free_balance(ALICE), before - 10_000); // RegistrationDeposit
        assert_eq!(Balances::reserved_balance(ALICE), reserved_before + 10_000);
    });
}

#[test]
fn multiple_registrations_reserve_deposits_cumulatively() {
    new_test_ext().execute_with(|| {
        let before = Balances::free_balance(ALICE);
        for i in 1..=3u32 {
            assert_ok!(LandLedger::register_property(
                RuntimeOrigin::signed(ALICE),
                test_title(i),
                test_description("Prop"),
                test_coordinates(i as i64 * 100, i as i64 * 100),
                100,
                0,
                100_000,
            ));
        }
        assert_eq!(Balances::free_balance(ALICE), before - 3 * 10_000);
        assert_eq!(Balances::reserved_balance(ALICE), 3 * 10_000);
    });
}

// ================================
// Regression Tests — Audit Fix Verification
// ================================

/// REGRESSION (LL-CRIT-02): Transfer of property with an active encumbrance must be blocked.
#[test]
fn transfer_encumbered_property_rejected() {
    new_test_ext().execute_with(|| {
        // Create a verified, surveyed property owned by ALICE
        let property = PropertyRecord {
            property_id: 99,
            owner: ALICE,
            title_number: test_title(99).try_into().unwrap(),
            description: test_description("Encumbered lot").try_into().unwrap(),
            coordinates: test_coordinates(500, 500),
            area_sqm: 200,
            property_type: PropertyType::Residential,
            assessed_value: 300_000,
            registered_at: 1,
            last_transferred: None,
            government_verified: true,
            surveyed: true,
            environmental_clearance: false,
            is_tourism_property: false,
            zoning: ZoningType::UrbanResidential,
            encumbrances: BoundedVec::default(),
        };
        Properties::<Test>::insert(99, property);

        // Add an active mortgage encumbrance via government origin
        assert_ok!(LandLedger::add_encumbrance(
            RuntimeOrigin::root(),
            99,
            EncumbranceType::Mortgage,
            BOB,
            Some(150_000),
            b"Mortgage lien".to_vec(),
        ));

        // Transfer must be rejected while encumbrance is active
        assert_noop!(
            LandLedger::transfer_property(
                RuntimeOrigin::signed(ALICE),
                99,
                EVE,
                300_000,
                0, // Sale
            ),
            Error::<Test>::EncumbranceExists
        );
    });
}

// ============================================================================
// Zoning Tests
//
// `ZoningMap` was read by `register_property` and `survey_property` but had no
// writer, so every property was permanently `MixedUse`. These tests pin the
// writer and the authoritative read path.
// ============================================================================

#[test]
fn set_zoning_works() {
    new_test_ext().execute_with(|| {
        let coords = test_coordinates(0, 0);

        assert_ok!(LandLedger::set_zoning(
            RuntimeOrigin::root(),
            coords,
            ZoningType::Agricultural,
        ));

        assert_eq!(
            LandLedger::zoning_map(coords.0, coords.1),
            Some(ZoningType::Agricultural)
        );
    });
}

#[test]
fn set_zoning_overwrites_a_previous_classification() {
    new_test_ext().execute_with(|| {
        let coords = test_coordinates(0, 0);

        assert_ok!(LandLedger::set_zoning(
            RuntimeOrigin::root(),
            coords,
            ZoningType::Agricultural,
        ));
        assert_ok!(LandLedger::set_zoning(
            RuntimeOrigin::root(),
            coords,
            ZoningType::Commercial,
        ));

        assert_eq!(
            LandLedger::zoning_map(coords.0, coords.1),
            Some(ZoningType::Commercial)
        );
    });
}

#[test]
fn set_zoning_requires_government_origin() {
    new_test_ext().execute_with(|| {
        assert_noop!(
            LandLedger::set_zoning(
                RuntimeOrigin::signed(ALICE),
                test_coordinates(0, 0),
                ZoningType::Agricultural,
            ),
            sp_runtime::DispatchError::BadOrigin
        );
        assert_eq!(LandLedger::zoning_map(17_000_000, -88_000_000), None);
    });
}

#[test]
fn set_zoning_rejects_coordinates_outside_belize() {
    new_test_ext().execute_with(|| {
        // Miami. No property in this ledger can occupy it, so the entry would be
        // unreadable state.
        assert_noop!(
            LandLedger::set_zoning(
                RuntimeOrigin::root(),
                (25_761_000, -80_191_000),
                ZoningType::Commercial,
            ),
            Error::<Test>::InvalidCoordinates
        );
        assert_eq!(LandLedger::zoning_map(25_761_000, -80_191_000), None);
    });
}

/// The point of the whole change: a property registered before its area was
/// zoned must report the new classification through the authoritative reader.
#[test]
fn effective_zoning_prefers_the_map_over_the_registration_snapshot() {
    new_test_ext().execute_with(|| {
        let coords = test_coordinates(0, 0);

        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Undeclared parcel"),
            coords,
            1000,
            0, // Residential
            500_000,
        ));
        // No zoning entry yet, so the snapshot stands.
        assert_eq!(
            LandLedger::effective_zoning(0),
            Some(ZoningType::MixedUse),
            "an unzoned area falls back to the recorded snapshot"
        );

        assert_ok!(LandLedger::set_zoning(
            RuntimeOrigin::root(),
            coords,
            ZoningType::EnvironmentalProtected,
        ));

        assert_eq!(
            LandLedger::effective_zoning(0),
            Some(ZoningType::EnvironmentalProtected),
            "the map is authoritative once it has an entry"
        );
    });
}

/// Documents the deliberate limit: changing zoning does not rewrite every
/// property in the area, because properties are not indexed by coordinates and
/// the scan would be unbounded. The snapshot stays as it was.
#[test]
fn set_zoning_does_not_rewrite_existing_property_snapshots() {
    new_test_ext().execute_with(|| {
        let coords = test_coordinates(0, 0);

        assert_ok!(LandLedger::register_property(
            RuntimeOrigin::signed(ALICE),
            test_title(1),
            test_description("Parcel"),
            coords,
            1000,
            0,
            500_000,
        ));
        let before = LandLedger::properties(0).expect("just registered").zoning;

        assert_ok!(LandLedger::set_zoning(
            RuntimeOrigin::root(),
            coords,
            ZoningType::HeavyIndustrial,
        ));

        assert_eq!(
            LandLedger::properties(0).expect("still present").zoning,
            before,
            "the snapshot is point-in-time; `effective_zoning` is the live read"
        );
    });
}

#[test]
fn effective_zoning_is_none_for_an_unknown_property() {
    new_test_ext().execute_with(|| {
        assert_eq!(LandLedger::effective_zoning(9_999), None);
    });
}

// ============================================================================
// P1-09 regression tests — land title must not move without approval
//
// These are the tests that must FAIL on the pre-fix code. Before P1-09
// `transfer_property` rewrote `Properties::owner` in the same call, so
// `transfer_property_does_not_move_title_until_approved` would have seen
// EVE as the owner and failed.
// ============================================================================

/// Build property 1 owned by ALICE, pre-verified and surveyed so every transfer
/// precondition passes.
fn seed_transferable_property() {
    let property = PropertyRecord {
        property_id: 1,
        owner: ALICE,
        title_number: test_title(1).try_into().unwrap(),
        description: test_description("Property for sale").try_into().unwrap(),
        coordinates: test_coordinates(0, 0),
        area_sqm: 1000,
        property_type: PropertyType::Residential,
        assessed_value: 500_000,
        registered_at: 1,
        last_transferred: None,
        government_verified: true,
        surveyed: true,
        environmental_clearance: false,
        is_tourism_property: false,
        zoning: ZoningType::UrbanResidential,
        encumbrances: BoundedVec::default(),
    };
    Properties::<Test>::insert(1, property);
}

#[test]
fn transfer_property_does_not_move_title_until_approved() {
    new_test_ext().execute_with(|| {
        seed_transferable_property();

        assert_ok!(LandLedger::transfer_property(
            RuntimeOrigin::signed(ALICE),
            1,
            EVE,
            500_000,
            0,
        ));

        // THE REGRESSION: title must still be ALICE's...
        assert_eq!(
            LandLedger::properties(1).unwrap().owner,
            ALICE,
            "P1-09: ownership must not change on the initiating call"
        );
        // ...and the transfer must exist as *pending*, not as history.
        assert_eq!(LandLedger::pending_transfers(0).unwrap().to_owner, EVE);
        assert!(
            LandLedger::transfer_records(0).is_none(),
            "P1-09: an unapproved transfer must not enter the completed-transfer history"
        );
        // The buyer must not be credited with the property yet.
        assert!(!LandLedger::get_owned_properties(&EVE).contains(&1));

        // Only approval moves it.
        assert_ok!(LandLedger::approve_transfer(RuntimeOrigin::root(), 0));
        assert_eq!(LandLedger::properties(1).unwrap().owner, EVE);
        assert!(LandLedger::get_owned_properties(&EVE).contains(&1));
        assert!(!LandLedger::get_owned_properties(&ALICE).contains(&1));
        assert!(LandLedger::pending_transfers(0).is_none());
    });
}

#[test]
fn approve_transfer_requires_government_origin() {
    new_test_ext().execute_with(|| {
        seed_transferable_property();
        assert_ok!(LandLedger::transfer_property(
            RuntimeOrigin::signed(ALICE),
            1,
            EVE,
            500_000,
            0,
        ));

        // The seller must not be able to approve their own transfer.
        assert_noop!(
            LandLedger::approve_transfer(RuntimeOrigin::signed(ALICE), 0),
            sp_runtime::DispatchError::BadOrigin
        );
        assert_noop!(
            LandLedger::approve_transfer(RuntimeOrigin::signed(EVE), 0),
            sp_runtime::DispatchError::BadOrigin
        );
        assert_eq!(LandLedger::properties(1).unwrap().owner, ALICE);
    });
}

#[test]
fn approve_transfer_rejects_unknown_id() {
    new_test_ext().execute_with(|| {
        assert_noop!(
            LandLedger::approve_transfer(RuntimeOrigin::root(), 42),
            Error::<Test>::TransferNotFound
        );
    });
}

#[test]
fn approve_transfer_refuses_when_encumbrance_added_after_initiation() {
    new_test_ext().execute_with(|| {
        seed_transferable_property();
        assert_ok!(LandLedger::transfer_property(
            RuntimeOrigin::signed(ALICE),
            1,
            EVE,
            500_000,
            0,
        ));

        // An encumbrance registered while the transfer sat in the queue must block it.
        Properties::<Test>::mutate(1, |maybe| {
            if let Some(p) = maybe {
                p.encumbrances
                    .try_push(Encumbrance {
                        encumbrance_type: EncumbranceType::Mortgage,
                        holder: BOB,
                        amount: Some(1_000),
                        description: test_description("mortgage").try_into().unwrap(),
                        active: true,
                    })
                    .unwrap();
            }
        });

        assert_noop!(
            LandLedger::approve_transfer(RuntimeOrigin::root(), 0),
            Error::<Test>::EncumbranceExists
        );
        assert_eq!(LandLedger::properties(1).unwrap().owner, ALICE);
    });
}

#[test]
fn reject_transfer_keeps_owner_and_refunds_tax() {
    new_test_ext().execute_with(|| {
        seed_transferable_property();

        let before = Balances::free_balance(ALICE);
        assert_ok!(LandLedger::transfer_property(
            RuntimeOrigin::signed(ALICE),
            1,
            EVE,
            500_000,
            0,
        ));
        // 2.5% tax was taken at initiation.
        let tax = 500_000u128 * 250 / 10_000;
        assert_eq!(Balances::free_balance(ALICE), before - tax);

        assert_ok!(LandLedger::reject_transfer(RuntimeOrigin::root(), 0));

        // Ownership unchanged, tax returned, pending gone, no history entry.
        assert_eq!(LandLedger::properties(1).unwrap().owner, ALICE);
        assert_eq!(Balances::free_balance(ALICE), before);
        assert!(LandLedger::pending_transfers(0).is_none());
        assert!(LandLedger::transfer_records(0).is_none());
    });
}

#[test]
fn reject_transfer_requires_government_origin() {
    new_test_ext().execute_with(|| {
        seed_transferable_property();
        assert_ok!(LandLedger::transfer_property(
            RuntimeOrigin::signed(ALICE),
            1,
            EVE,
            500_000,
            0,
        ));

        assert_noop!(
            LandLedger::reject_transfer(RuntimeOrigin::signed(ALICE), 0),
            sp_runtime::DispatchError::BadOrigin
        );
        assert!(LandLedger::pending_transfers(0).is_some());
    });
}

// ============================================================================
// Residency + presence: land is for Belizeans, transferred in Belize
// ============================================================================

/// A buyer with the highest possible KYC is still refused if they are not a
/// Belizean citizen or permanent resident. This is the case the residency gate
/// exists for: KYC proves identity, never entitlement.
#[test]
fn a_fully_kyc_verified_non_resident_cannot_take_title() {
    new_test_ext().execute_with(|| {
        seed_transferable_property();

        assert_noop!(
            LandLedger::transfer_property(RuntimeOrigin::signed(ALICE), 1, FOREIGNER, 500_000, 0),
            Error::<Test>::BuyerNotBelizean
        );
    });
}

/// `Unknown` is not permission — an account whose residency was never
/// determined is refused exactly like a known non-resident.
#[test]
fn an_undetermined_residency_is_refused() {
    new_test_ext().execute_with(|| {
        seed_transferable_property();
        set_residency(&EVE, pallet_belize_identity::Residency::Unknown);

        assert_noop!(
            LandLedger::transfer_property(RuntimeOrigin::signed(ALICE), 1, EVE, 500_000, 0),
            Error::<Test>::BuyerNotBelizean
        );
    });
}

/// A permanent resident may hold land — the gate admits Citizens *and*
/// Residents, not only Citizens.
#[test]
fn a_permanent_resident_can_take_title() {
    new_test_ext().execute_with(|| {
        seed_transferable_property();
        set_residency(&EVE, pallet_belize_identity::Residency::Resident);

        transfer_and_approve(RuntimeOrigin::signed(ALICE), 1, EVE, 500_000, 0);

        assert_eq!(LandLedger::properties(1).unwrap().owner, EVE);
    });
}

/// The initiating party must be physically in Belize. A key held abroad can
/// move money, but it cannot file a land transfer.
#[test]
fn a_transfer_needs_in_person_presence() {
    new_test_ext().execute_with(|| {
        seed_transferable_property();
        clear_taps(&ALICE);

        assert_noop!(
            LandLedger::transfer_property(RuntimeOrigin::signed(ALICE), 1, EVE, 500_000, 0),
            Error::<Test>::TransferRequiresPresence
        );
    });
}

/// Presence is a token, not a subscription: one tap authorises one transfer.
#[test]
fn one_tap_authorises_exactly_one_transfer() {
    new_test_ext().execute_with(|| {
        seed_transferable_property();
        clear_taps(&ALICE);
        grant_taps(&ALICE, 1);

        assert_ok!(LandLedger::transfer_property(
            RuntimeOrigin::signed(ALICE),
            1,
            EVE,
            500_000,
            0
        ));

        assert_noop!(
            LandLedger::transfer_property(RuntimeOrigin::signed(ALICE), 1, FERDIE, 500_000, 0),
            Error::<Test>::TransferRequiresPresence
        );
    });
}

/// Residency is re-checked when title actually moves. A determination revoked
/// while the transfer sat in the approval queue must stop it: approving would
/// otherwise hand land to someone already found ineligible.
#[test]
fn approval_rechecks_residency() {
    new_test_ext().execute_with(|| {
        seed_transferable_property();

        assert_ok!(LandLedger::transfer_property(
            RuntimeOrigin::signed(ALICE),
            1,
            EVE,
            500_000,
            0
        ));

        set_residency(&EVE, pallet_belize_identity::Residency::NonResident);

        let transfer_id = LandLedger::next_transfer_id().saturating_sub(1);
        assert_noop!(
            LandLedger::approve_transfer(RuntimeOrigin::root(), transfer_id),
            Error::<Test>::BuyerNotBelizean
        );
        assert_eq!(LandLedger::properties(1).unwrap().owner, ALICE);
    });
}

/// Registration creates a holder, so the registry refuses a non-resident even
/// if their KYC is flawless — otherwise land could be acquired simply by
/// registering it.
#[test]
fn a_fully_kyc_verified_non_resident_cannot_register_a_title() {
    new_test_ext().execute_with(|| {
        assert_noop!(
            LandLedger::register_property(
                RuntimeOrigin::signed(FOREIGNER),
                test_title(42),
                test_description("Non-resident registration attempt"),
                test_coordinates(0, 0),
                1000,
                0,
                500_000,
            ),
            Error::<Test>::OwnerNotBelizean
        );
    });
}
