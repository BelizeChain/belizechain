use crate as pallet_belize_landledger;
use crate::LandLedgerOracleProvider;
use frame_support::{
    parameter_types,
    traits::{ConstU128, ConstU32, ConstU64, Everything},
};
use sp_core::H256;
use sp_runtime::{
    traits::{BlakeTwo256, IdentityLookup},
    BuildStorage,
};

type Block = frame_system::mocking::MockBlock<Test>;

// Configure a mock runtime to test the pallet
frame_support::construct_runtime!(
    pub enum Test
    {
        System: frame_system,
        Balances: pallet_balances,
        LandLedger: pallet_belize_landledger,
    }
);

impl frame_system::Config for Test {
    type BaseCallFilter = Everything;
    type BlockWeights = ();
    type BlockLength = ();
    type DbWeight = ();
    type RuntimeOrigin = RuntimeOrigin;
    type RuntimeCall = RuntimeCall;
    type Nonce = u64;
    type Hash = H256;
    type Hashing = BlakeTwo256;
    type AccountId = u64;
    type Lookup = IdentityLookup<Self::AccountId>;
    type Block = Block;
    type RuntimeEvent = RuntimeEvent;
    type BlockHashCount = ConstU64<250>;
    type Version = ();
    type PalletInfo = PalletInfo;
    type AccountData = pallet_balances::AccountData<u128>;
    type OnNewAccount = ();
    type OnKilledAccount = ();
    type SystemWeightInfo = ();
    type SS58Prefix = ();
    type OnSetCode = ();
    type MaxConsumers = ConstU32<16>;
    type RuntimeTask = ();
    type ExtensionsWeightInfo = ();
    type SingleBlockMigrations = ();
    type MultiBlockMigrator = ();
    type PreInherents = ();
    type PostInherents = ();
    type PostTransactions = ();
}

impl pallet_balances::Config for Test {
    type MaxLocks = ConstU32<50>;
    type MaxReserves = ConstU32<50>;
    type ReserveIdentifier = [u8; 8];
    type Balance = u128;
    type RuntimeEvent = RuntimeEvent;
    type DustRemoval = ();
    type ExistentialDeposit = ConstU128<1>;
    type AccountStore = System;
    type WeightInfo = ();
    type FreezeIdentifier = ();
    type MaxFreezes = ();
    type RuntimeHoldReason = ();
    type RuntimeFreezeReason = ();
    type DoneSlashHandler = ();
}

parameter_types! {
    pub const RegistrationDeposit: u128 = 10_000; // 10K deposit to register property
    pub const TransferTaxRate: u32 = 250; // 2.5% transfer tax (250 basis points)
    pub const MaxDescriptionLength: u32 = 256;
}

// Mock Oracle provider for land ownership verification
pub struct MockOracle;
impl pallet_belize_landledger::LandLedgerOracleProvider<u64> for MockOracle {
    fn verify_land_owner(property_id: u32, account: &u64) -> bool {
        // The runtime provider delegates to `LandLedger::property_owners`, so a
        // caller that just registered the property is genuinely verified. This
        // mock uses a fixed account list instead, which cannot see that, so
        // benchmark accounts — which do own what they registered — opt in via
        // `grant_benchmark_kyc`.
        if is_benchmark_granted(account) {
            return true;
        }
        // Properties 1-100: Verified for accounts 1-3 (ALICE, BOB, CHARLIE)
        // Property 101: Verified for account 666 (SANCTIONED - to test oracle verification)
        // Others: Not verified
        match property_id {
            1..=100 => matches!(account, 1..=3),
            101 => *account == 666,
            _ => false,
        }
    }

    fn get_kyc_level(account: &u64) -> Option<u8> {
        // Benchmark accounts are hash-derived and so never in the ranges below;
        // they hold full KYC for the run.
        if is_benchmark_granted(account) {
            return Some(3);
        }
        match account {
            // ALICE, BOB, CHARLIE: Level 3 (Full KYC)
            1..=3 => Some(3),
            // Test accounts 10-50: Level 2 (Enhanced KYC - can buy property)
            10..=50 => Some(2),
            // Account 100: Level 1 (Basic KYC - insufficient for property)
            100 => Some(1),
            // Account 666: Sanctioned but has Level 2 (to test sanction check)
            666 => Some(2),
            // Account 300: full KYC but explicitly a non-resident, so the
            // residency gate can be shown to be independent of KYC.
            300 => Some(3),
            // Others: No KYC
            _ => None,
        }
    }

    fn is_sanctioned(account: &u64) -> bool {
        // Account 666 is sanctioned
        *account == 666
    }
}

std::thread_local! {
    /// Accounts granted full KYC by the benchmark running on this thread.
    ///
    /// Thread-local so a grant cannot leak into another test, and keyed by
    /// SCALE-encoded account so the benchmark module can stay generic over
    /// `T::AccountId`.
    static BENCHMARK_KYC: std::cell::RefCell<std::collections::BTreeSet<std::vec::Vec<u8>>> =
        const { std::cell::RefCell::new(std::collections::BTreeSet::new()) };

    /// Residency determinations for this test thread, keyed by SCALE-encoded
    /// account so the same helper serves pallet tests (`u64`) and benchmarks
    /// (`T::AccountId`). Absent = `Unknown`, which denies — the same
    /// fail-closed default the pallet uses.
    static RESIDENCY: std::cell::RefCell<std::collections::BTreeMap<std::vec::Vec<u8>, pallet_belize_identity::Residency>> =
        const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };

    /// Remaining in-person taps per account. A count, not a flag, because
    /// presence is consumed: two transfers need two taps.
    static TAPS: std::cell::RefCell<std::collections::BTreeMap<std::vec::Vec<u8>, u32>> =
        const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };
}

/// Whether `account` was granted benchmark KYC on this thread.
fn is_benchmark_granted<A: sp_runtime::codec::Encode>(account: &A) -> bool {
    BENCHMARK_KYC.with(|granted| {
        granted
            .borrow()
            .contains(&sp_runtime::codec::Encode::encode(account))
    })
}

/// Grant `account` full KYC for the rest of this test thread.
///
/// Benchmark accounts are hash-derived, so the `1..=3` / `10..=50` allowlists
/// above can never cover them.
#[cfg(feature = "runtime-benchmarks")]
pub fn grant_benchmark_kyc<A: sp_runtime::codec::Encode>(account: &A) {
    BENCHMARK_KYC.with(|granted| granted.borrow_mut().insert(account.encode()));
}

/// Mock KYC provider — delegates to MockOracle's get_kyc_level
pub struct MockKyc;
impl pallet_belize_identity::BelizeKyc<u64, u64> for MockKyc {
    fn is_kyc_verified(who: &u64, level: pallet_belize_identity::KycLevel, _now: u64) -> bool {
        let required = match level {
            pallet_belize_identity::KycLevel::L0 => 0,
            pallet_belize_identity::KycLevel::L1 => 1,
            pallet_belize_identity::KycLevel::L2 => 2,
            pallet_belize_identity::KycLevel::L3 => 3,
        };
        MockOracle::get_kyc_level(who).is_some_and(|l| l >= required)
    }

    fn residency(who: &u64) -> pallet_belize_identity::Residency {
        residency_of(who)
    }
}

/// Record a residency determination for the rest of this test thread.
pub fn set_residency<A: sp_runtime::codec::Encode>(
    account: &A,
    residency: pallet_belize_identity::Residency,
) {
    RESIDENCY.with(|map| {
        map.borrow_mut()
            .insert(sp_runtime::codec::Encode::encode(account), residency);
    });
}

fn residency_of<A: sp_runtime::codec::Encode>(account: &A) -> pallet_belize_identity::Residency {
    let key = sp_runtime::codec::Encode::encode(account);
    RESIDENCY.with(|map| map.borrow().get(&key).copied().unwrap_or_default())
}

/// Drop any remaining in-person taps for `account`.
pub fn clear_taps<A: sp_runtime::codec::Encode>(account: &A) {
    let key = sp_runtime::codec::Encode::encode(account);
    TAPS.with(|map| {
        map.borrow_mut().remove(&key);
    });
}

/// Give `account` `count` in-person taps for the rest of this test thread.
pub fn grant_taps<A: sp_runtime::codec::Encode>(account: &A, count: u32) {
    let key = sp_runtime::codec::Encode::encode(account);
    TAPS.with(|map| {
        *map.borrow_mut().entry(key).or_insert(0) += count;
    });
}

/// Mock presence provider.
///
/// Deliberately narrow: it models only the in-person tap and ignores `max_age`.
/// Age and expiry are enforced by the real pallet and covered by its own tests;
/// duplicating that here would test the mock, not the pallet.
pub struct MockPresence;
impl pallet_belize_proximity::PresenceProvider<u64, u64> for MockPresence {
    fn consume_presence(
        subject: &u64,
        required: Option<pallet_belize_proximity::PresenceMethod>,
        _max_age: u64,
    ) -> Result<pallet_belize_proximity::PresenceMethod, pallet_belize_proximity::PresenceError>
    {
        use pallet_belize_proximity::{PresenceError, PresenceMethod};

        if required.is_some_and(|method| method != PresenceMethod::InPersonTap) {
            return Err(PresenceError::NoValidAttestation);
        }

        let key = sp_runtime::codec::Encode::encode(subject);
        let remaining = TAPS.with(|map| {
            let mut map = map.borrow_mut();
            match map.get_mut(&key) {
                Some(count) if *count > 0 => {
                    *count -= 1;
                    true
                }
                _ => false,
            }
        });

        if remaining {
            Ok(PresenceMethod::InPersonTap)
        } else {
            Err(PresenceError::NoValidAttestation)
        }
    }

    fn has_presence(
        subject: &u64,
        required: Option<pallet_belize_proximity::PresenceMethod>,
    ) -> bool {
        if required
            .is_some_and(|method| method != pallet_belize_proximity::PresenceMethod::InPersonTap)
        {
            return false;
        }
        let key = sp_runtime::codec::Encode::encode(subject);
        TAPS.with(|map| map.borrow().get(&key).is_some_and(|count| *count > 0))
    }
}

impl pallet_belize_landledger::Config for Test {
    type Currency = Balances;
    type BelizeKyc = MockKyc;
    type GovernmentOrigin = frame_system::EnsureRoot<u64>;
    type SurveyorOrigin = frame_system::EnsureRoot<u64>;
    type EnvironmentalOrigin = frame_system::EnsureRoot<u64>;
    type Oracle = MockOracle;
    type Presence = MockPresence;
    type TransferPresenceMaxAge = ConstU64<30>;
    type RegistrationDeposit = RegistrationDeposit;
    type TransferTaxRate = TransferTaxRate;
    type MaxDescriptionLength = MaxDescriptionLength;
    type WeightInfo = ();
    type MaxPropertyPrice = ConstU128<100_000_000_000_000_000_000>; // 100M * 10^12
}

// Test account constants
pub const ALICE: u64 = 1; // Level 3 KYC
pub const BOB: u64 = 2; // Level 3 KYC
pub const CHARLIE: u64 = 3; // Level 3 KYC
pub const EVE: u64 = 10; // Level 2 KYC
pub const FERDIE: u64 = 11; // Level 2 KYC
pub const NO_KYC: u64 = 200; // No KYC
pub const LOW_KYC: u64 = 100; // Level 1 KYC (insufficient)
pub const SANCTIONED: u64 = 666; // Sanctioned account
pub const GOVERNMENT: u64 = 1000; // Government account for administrative functions
pub const FOREIGNER: u64 = 300; // Full KYC, explicitly not a Belizean resident

// Helper function to create test title number
pub fn test_title(n: u32) -> Vec<u8> {
    format!("BZ-TITLE-{:06}", n).into_bytes()
}

// Helper function to create test description
pub fn test_description(text: &str) -> Vec<u8> {
    text.as_bytes().to_vec()
}

// Helper function to create valid Belize coordinates
pub fn test_coordinates(lat_offset: i64, lon_offset: i64) -> (i64, i64) {
    // Belize latitude: ~15.5° to 18.5° N (15_500_000 to 18_500_000 micro-degrees)
    // Belize longitude: ~87.5° to 89.2° W (-89_200_000 to -87_500_000 micro-degrees)
    (17_000_000 + lat_offset, -88_000_000 + lon_offset)
}

// Build test externalities
pub fn new_test_ext() -> sp_io::TestExternalities {
    let mut t = frame_system::GenesisConfig::<Test>::default()
        .build_storage()
        .unwrap();

    pallet_balances::GenesisConfig::<Test> {
        balances: vec![
            (ALICE, 1_000_000_000),
            (BOB, 1_000_000_000),
            (CHARLIE, 1_000_000_000),
            (EVE, 500_000_000),
            (FERDIE, 500_000_000),
            (NO_KYC, 500_000_000),
            (LOW_KYC, 500_000_000),
            (SANCTIONED, 500_000_000),
            (GOVERNMENT, 1_000_000_000), // Government account
        ],
        ..Default::default()
    }
    .assimilate_storage(&mut t)
    .unwrap();

    let mut ext = sp_io::TestExternalities::new(t);
    ext.execute_with(|| {
        System::set_block_number(1);

        // Baseline for the fixtures the suite already had: the actors who
        // appear as land owners or buyers are Belizean and were tapped in.
        // `FOREIGNER`, `NO_KYC`, `LOW_KYC` and `SANCTIONED` are deliberately
        // left un-granted so the residency and presence gates can be shown to
        // refuse them.
        for account in [ALICE, BOB, CHARLIE, EVE, FERDIE] {
            set_residency(&account, pallet_belize_identity::Residency::Citizen);
            grant_taps(&account, 10);
        }
        set_residency(&FOREIGNER, pallet_belize_identity::Residency::NonResident);
        grant_taps(&FOREIGNER, 10);
    });
    ext
}

// Helper to run to a specific block
#[allow(dead_code)]
pub fn run_to_block(n: u64) {
    while System::block_number() < n {
        System::set_block_number(System::block_number() + 1);
    }
}
