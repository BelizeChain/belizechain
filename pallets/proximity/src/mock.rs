//! Test runtime for `pallet-belize-proximity`.
//!
//! The three registries are stubs with settable answers rather than real
//! pallets. This pallet's job is to enforce *its own* invariants given what the
//! registries report; re-testing the oracle's merchant expiry or the mesh
//! pallet's node lifecycle here would be testing someone else's code through a
//! copy of their logic.

use crate as pallet_belize_proximity;
use crate::{IdentityGate, MerchantRegistry, MeshRegistry};
use frame_support::{derive_impl, parameter_types, traits::ConstU32};
use sp_runtime::BuildStorage;
use std::cell::RefCell;

type Block = frame_system::mocking::MockBlock<Test>;

frame_support::construct_runtime!(
    pub enum Test {
        System: frame_system,
        Proximity: pallet_belize_proximity,
    }
);

#[derive_impl(frame_system::config_preludes::TestDefaultConfig)]
impl frame_system::Config for Test {
    type Block = Block;
}

parameter_types! {
    pub const MaxAttestationTtl: u64 = 1_000;
    pub const MinWitnessKyc: u8 = 2;
    pub const MinSubjectKyc: u8 = 1;
    pub const MaxAttestationsPerSubject: u32 = 4;
}

thread_local! {
    /// Accounts the stub treats as verified merchants.
    static MERCHANTS: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
    /// Accounts the stub treats as Belizean mesh witnesses.
    static MESH_WITNESSES: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
    /// Account -> KYC level. Absent means level 0.
    static KYC: RefCell<Vec<(u64, u8)>> = const { RefCell::new(Vec::new()) };
    /// Accounts under sanction.
    static SANCTIONED: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

pub fn set_merchant(account: u64, verified: bool) {
    MERCHANTS.with(|m| {
        let mut m = m.borrow_mut();
        m.retain(|a| *a != account);
        if verified {
            m.push(account);
        }
    });
}

pub fn set_mesh_witness(account: u64, is_witness: bool) {
    MESH_WITNESSES.with(|m| {
        let mut m = m.borrow_mut();
        m.retain(|a| *a != account);
        if is_witness {
            m.push(account);
        }
    });
}

pub fn set_kyc(account: u64, level: u8) {
    KYC.with(|k| {
        let mut k = k.borrow_mut();
        k.retain(|(a, _)| *a != account);
        k.push((account, level));
    });
}

pub fn set_sanctioned(account: u64, sanctioned: bool) {
    SANCTIONED.with(|s| {
        let mut s = s.borrow_mut();
        s.retain(|a| *a != account);
        if sanctioned {
            s.push(account);
        }
    });
}

pub struct StubMerchants;
impl MerchantRegistry<u64> for StubMerchants {
    fn is_verified_merchant(merchant: &u64) -> bool {
        MERCHANTS.with(|m| m.borrow().contains(merchant))
    }
}

pub struct StubMesh;
impl MeshRegistry<u64> for StubMesh {
    fn is_belizean_mesh_witness(who: &u64) -> bool {
        MESH_WITNESSES.with(|m| m.borrow().contains(who))
    }
}

pub struct StubIdentity;
impl IdentityGate<u64> for StubIdentity {
    fn kyc_level(account: &u64) -> u8 {
        KYC.with(|k| {
            k.borrow()
                .iter()
                .find(|(a, _)| a == account)
                .map(|(_, level)| *level)
                .unwrap_or(0)
        })
    }

    fn is_sanctioned(account: &u64) -> bool {
        SANCTIONED.with(|s| s.borrow().contains(account))
    }
}

impl pallet_belize_proximity::Config for Test {
    type Merchants = StubMerchants;
    type Mesh = StubMesh;
    type Identity = StubIdentity;
    type MaxAttestationTtl = MaxAttestationTtl;
    type MinWitnessKyc = MinWitnessKyc;
    type MinSubjectKyc = MinSubjectKyc;
    type MaxAttestationsPerSubject = ConstU32<4>;
    type WeightInfo = ();
}

pub fn new_test_ext() -> sp_io::TestExternalities {
    // Registries are process-global; reset them so tests cannot leak into each
    // other through a stale merchant flag.
    MERCHANTS.with(|m| m.borrow_mut().clear());
    MESH_WITNESSES.with(|m| m.borrow_mut().clear());
    KYC.with(|k| k.borrow_mut().clear());
    SANCTIONED.with(|s| s.borrow_mut().clear());

    let storage = frame_system::GenesisConfig::<Test>::default()
        .build_storage()
        .unwrap();
    let mut ext = sp_io::TestExternalities::new(storage);
    ext.execute_with(|| System::set_block_number(1));
    ext
}

/// A merchant witness that satisfies every gate.
pub const MERCHANT: u64 = 10;
/// A mesh node owner that satisfies every gate.
pub const MESH_OWNER: u64 = 11;
/// A KYC-verified subject.
pub const SUBJECT: u64 = 20;

/// Set up `MERCHANT`, `MESH_OWNER` and `SUBJECT` with passing credentials.
pub fn seed_participants() {
    set_merchant(MERCHANT, true);
    set_kyc(MERCHANT, 2);

    set_mesh_witness(MESH_OWNER, true);
    set_kyc(MESH_OWNER, 2);

    set_kyc(SUBJECT, 1);
}
