#![cfg_attr(not(feature = "std"), no_std)]

//! # BelizeChain Governance Pallet
//!
//! A comprehensive democratic governance system for Belize's sovereign blockchain infrastructure.
//!
//! ## Overview
//!
//! This pallet implements a multi-tiered democratic governance system that combines:
//! - **District Elections**: 6 electoral districts with proportional representation (12 council seats)
//! - **Departmental Governance**: 8 ministry departments with specialized decision-making
//! - **Foundation Board**: 7-member board for strategic oversight and technical governance
//! - **Compliance Integration**: KYC/AML verification through pallet-belize-compliance
//! - **Economic Incentives**: DALLA token rewards for participation
//! - **Advanced Features**: Vote delegation, proposal amendments, priority queues
//!
//! ## Architecture
//!
//! ### Governance Layers
//!
//! 1. **District Elections** (Phase 6)
//!    - 6 districts: Belize, Cayo, Corozal, Orange Walk, Stann Creek, Toledo
//!    - Each district elects 2 representatives
//!    - Elections occur every 3-6 months with stake-weighted voting
//!    - Delegate system for proxy voting
//!
//! 2. **Foundation Board** (Phase 4)
//!    - 7 specialized roles: Founder, Technical Steward, FSC Rep, BTB Delegate,
//!      Citizen Delegate, Security Auditor, Culture & Ethics Advisor
//!    - Term-based appointments (1-2 years for rotating seats)
//!    - Multi-signature authority for critical operations
//!
//! 3. **Departmental Governance** (Phase 3)
//!    - 8 ministries: Finance, Education, Health, Works, Justice, Tourism, Agriculture, Defense
//!    - Department-specific treasuries and spending authority
//!    - Specialized proposal types per department
//!
//! 4. **Proposal System** (Phases 1-2, 5, 7)
//!    - Lifecycle: Draft → Active → Voting → Approved/Rejected → Executed/Failed
//!    - 7-day voting periods with configurable thresholds
//!    - 66% supermajority requirement for sensitive proposals
//!    - Priority queue (Low/Normal/High/Critical) for proposal management
//!
//! ### Compliance Integration
//!
//! All governance operations require KYC verification through `pallet-belize-compliance`:
//! - **Observer** (Basic KYC): View proposals, limited participation
//! - **Contributor** (Standard KYC): Vote, submit proposals
//! - **Validator** (Enhanced KYC): Join council, board membership
//!
//! ### Economic Model
//!
//! DALLA token rewards incentivize active participation:
//! - **Vote Participation**: 10 DALLA per vote cast
//! - **Proposal Creation**: 100 DALLA for approved proposals
//! - **Council Service**: 500 DALLA per month for council members
//!
//! ## Usage Examples
//!
//! ### Creating a Proposal
//!
//! ```rust,ignore
//! use pallet_belize_governance::{Call, ProposalType};
//!
//! // Submit a treasury spending proposal (requires Standard KYC)
//! let proposal = Call::create_proposal {
//!     title: b"Road Repair Budget".to_vec(),
//!     description: b"Allocate 50,000 DALLA for district road repairs".to_vec(),
//!     proposal_type: ProposalType::Treasury,
//!     department: Some(Department::Works),
//!     metadata: None,
//! };
//! ```
//!
//! ### Voting on Proposals
//!
//! ```rust,ignore
//! // Cast a vote with conviction (requires Standard KYC)
//! let vote = Call::cast_vote {
//!     proposal_id: 42,
//!     approve: true,
//!     vote_choice_index: 1, // Yes vote
//!     conviction: 2, // 2x voting power with 30-day lock
//! };
//! ```
//!
//! ### Vote Delegation
//!
//! ```rust,ignore
//! // Delegate voting power to trusted representative (requires Basic KYC)
//! let delegation = Call::delegate_vote {
//!     delegate: trusted_account.clone(),
//!     expires_at: Some(current_block + 5_256_000), // 1 year expiry
//! };
//!
//! // Revoke delegation at any time
//! let revoke = Call::revoke_delegation {};
//! ```
//!
//! ### District Elections
//!
//! ```rust,ignore
//! // Register as candidate (requires Enhanced KYC + 1000 DALLA stake)
//! let candidacy = Call::register_as_candidate {
//!     district: District::Cayo,
//!     stake_amount: 1_000_000_000_000_000, // 1000 DALLA
//! };
//!
//! // Vote in district election (requires Standard KYC)
//! let election_vote = Call::vote_in_election {
//!     election_id: 1,
//!     candidate: candidate_account.clone(),
//! };
//! ```
//!
//! ### Council Operations
//!
//! ```rust,ignore
//! // Council member appoints board member (requires council membership)
//! let appointment = Call::appoint_council_member {
//!     account: new_member.clone(),
//!     role: BoardRole::SecurityAuditor,
//!     term_years: 2,
//! };
//!
//! // Execute approved proposal (requires council membership)
//! let execution = Call::execute_approved_proposal {
//!     proposal_id: 42,
//! };
//! ```
//!
//! ## Integration Points
//!
//! ### With pallet-belize-economy
//!
//! - Treasury management for governance operations
//! - DALLA reward distribution for participation
//! - Multi-signature treasury with governance oversight
//!
//! ### With pallet-belize-compliance
//!
//! - KYC/AML verification for all governance participants
//! - Tiered access control based on verification levels
//! - Automatic tier calculation from compliance status
//!
//! ### With pallet-belize-staking
//!
//! - Proof of Useful Work (PoUW) contributions influence voting weight
//! - Validator performance tracked for council eligibility
//! - Community rank system integration
//!
//! ## Security Considerations
//!
//! - **Access Control**: All sensitive operations require appropriate origin (Root, Council, FSC)
//! - **Economic Security**: Stake requirements prevent spam and ensure commitment
//! - **Rate Limiting**: Maximum proposal creation limits per account/period
//! - **Emergency Powers**: Root can override for national security scenarios
//! - **Audit Trail**: All governance actions emit events for transparency
//!
//! ## Performance Characteristics
//!
//! - **Storage Efficiency**: BoundedVec for all dynamic data with sensible limits
//! - **Computational Cost**: Optimized weight functions based on operation complexity
//! - **Scalability**: Handles 100+ concurrent proposals, 1000+ voters per proposal
//! - **Pagination**: Large datasets (delegations, amendments) support efficient iteration
//!
//! ## Testing
//!
//! Comprehensive test suite covering:
//! - 137 unit tests across 7 implementation phases
//! - Full lifecycle testing for all proposal types
//! - Edge case testing (max limits, expiry, conflicts)
//! - Integration testing with mock compliance pallet
//!
//! See `tests_phase*.rs` files for complete test coverage.
//!
//! ## Future Enhancements
//!
//! - **Quadratic Voting**: Research QV implementation for fairer preference aggregation
//! - **Liquid Democracy**: Extended delegation chains with transitive trust
//! - **Shielded Voting** (Roadmapped 2028): ZK selective disclosure for anonymous voting.
//!   The underlying commit-reveal scheme IS implemented (`commit_vote` / `reveal_vote`,
//!   backed by `VoteCommitments`); only the ZK disclosure layer remains roadmapped.
//!   Plaintext votes in `Votes` remain the default and stay public for accountability.
//! - **Cross-Chain Governance**: XCM integration for Polkadot governance participation
//!
//! ## References
//!
//! - [Polkadot Governance](https://wiki.polkadot.network/docs/learn-governance)
//! - [Substrate FRAME](https://docs.substrate.io/reference/frame-pallets/)
//! - [OpenGov Design](https://wiki.polkadot.network/docs/learn-opengov)

use codec::{Decode, Encode, MaxEncodedLen};
use frame_support::{
    dispatch::DispatchResult,
    pallet_prelude::*,
    sp_runtime::traits::AccountIdConversion,
    traits::{Currency, EnsureOrigin, ExistenceRequirement, Get, Randomness, ReservableCurrency},
};
use scale_info::TypeInfo;
#[cfg(feature = "std")]
use serde::{Deserialize, Serialize};
use sp_io::hashing::blake2_256;
use sp_runtime::traits::Saturating;

// Import GovernanceParticipation trait from Community pallet (Phase 6)
pub use pallet_belize_community::GovernanceParticipation;

/// Phase 5A — Cross-pallet behavior-flag integration trait.
///
/// Implemented in the runtime by a struct that forwards to the oracle pallet's
/// `has_active_behavior_flag` / `behavior_cooldown_end` public API.
/// Governance uses this as an addiction-loop circuit breaker.
pub trait BehaviorFlagProvider<AccountId, BlockNumber> {
    /// Returns `true` if `account` has an active, unexpired behavior flag.
    fn has_active_flag(account: &AccountId) -> bool;
    /// Returns the block at which the account's behavior cooldown expires, if any.
    fn cooldown_end(account: &AccountId) -> Option<BlockNumber>;
}

/// Phase 6A — Cross-pallet dual-house membership provider for bifurcated
/// constitutional ratification.
///
/// Implemented in the runtime by a struct that checks pallet_collective
/// membership for TechnicalCouncil (Instance1) and GovernanceCouncil (Instance2).
/// A Constitutional proposal MUST be independently ratified by at least one
/// member from each house before it can be executed.
pub trait DualHouseProvider<AccountId> {
    /// Returns `true` if `account` is a member of the Technical house (Instance1).
    fn is_technical_house_member(account: &AccountId) -> bool;
    /// Returns `true` if `account` is a member of the Governance house (Instance2).
    fn is_governance_house_member(account: &AccountId) -> bool;

    /// Benchmark-only scaffolding: arrange storage so that `account` passes the
    /// membership checks above.
    ///
    /// House-gated extrinsics (`ratify_constitutional_proposal`,
    /// `ratify_runtime_upgrade`) cannot be reached on a benchmark chain, because
    /// `pallet_collective` has no members there. Rather than short-circuiting the
    /// check, the runtime implements this hook by writing the real
    /// `pallet_collective::Members` storage, which keeps the membership lookup on
    /// the measured path.
    ///
    /// Compiled out of production builds, so it cannot be misused at runtime.
    #[cfg(feature = "runtime-benchmarks")]
    fn make_house_member(_account: &AccountId) {}
}

/// Blocks per year assuming 6-second block time (~5,256,000).
/// Used for term calculations, delegation expiry, and fiscal year defaults.
const BLOCKS_PER_YEAR: u32 = 5_256_000;

/// Maximum number of delegation receivers per delegate account.
const MAX_DELEGATION_RECEIVERS: usize = 100;

/// Highest accepted `conviction` argument. Values above this are rejected.
///
/// `conviction` arrives as a raw `u8` from the caller, so without a ceiling a
/// voter could pass `255` and claim 255× weight for free.
pub const MAX_CONVICTION: u8 = 3;

/// Voting-weight multiplier for each accepted conviction level.
///
/// Index is the `conviction` argument; the value multiplies base weight.
/// Level 0 costs nothing and grants nothing extra.
pub const CONVICTION_MULTIPLIERS: [u32; (MAX_CONVICTION + 1) as usize] = [1, 2, 3, 6];

/// Bond required per conviction level, in multiples of `ConvictionBondBase`.
///
/// Reserving the bond is what makes conviction cost something: it is held until
/// the lock expires and, because stake weight is derived from free balance, it
/// also reduces the voter's stake-derived weight while held.
pub const CONVICTION_BOND_MULTIPLIERS: [u32; (MAX_CONVICTION + 1) as usize] = [0, 1, 5, 20];

/// Voting-weight multiplier for `conviction`, or `None` if out of range.
pub fn conviction_multiplier(conviction: u8) -> Option<u32> {
    CONVICTION_MULTIPLIERS.get(conviction as usize).copied()
}

/// Integer square-root (floor) using Newton's method.
///
/// Deterministic, no floating-point. Returns `floor(sqrt(n))`.
/// Exposed as a free function so property tests and fuzz targets can exercise
/// the exact arithmetic used by quadratic voting.
///
/// Invariant: `isqrt_u128(n)^2 <= n < (isqrt_u128(n)+1)^2`
pub fn isqrt_u128(n: u128) -> u128 {
    if n == 0 {
        return 0;
    }
    let mut x = n;
    let mut y = x.div_ceil(2);
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

/// Participation tiers determine what governance actions an account can perform.
///
/// Tiers are automatically assigned based on KYC/AML verification level from
/// `pallet-belize-compliance`. Higher tiers require more comprehensive identity
/// verification but enable more powerful governance capabilities.
///
/// ## Tier Requirements
///
/// - **Observer**: Basic KYC verification - Can view proposals and delegate votes
/// - **Contributor**: Standard KYC verification - Can vote and create proposals
/// - **Validator**: Enhanced/Government KYC - Can serve on council and board
///
/// ## Integration
///
/// ```rust,ignore
/// let verification_level = pallet_compliance::get_verification_level(&account);
/// let tier = ParticipationTier::from_verification_level(verification_level);
///
/// match tier {
///     ParticipationTier::Observer => { /* Limited access */ },
///     ParticipationTier::Contributor => { /* Voting rights */ },
///     ParticipationTier::Validator => { /* Full governance access */ },
/// }
/// ```
#[derive(Encode, Decode, Clone, Copy, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
pub enum ParticipationTier {
    /// Observer tier - Basic KYC verification
    ///
    /// **Capabilities**:
    /// - View all proposals and governance activity
    /// - Delegate voting power to representatives
    /// - Claim delegation-based participation rewards
    ///
    /// **Restrictions**:
    /// - Cannot vote directly on proposals
    /// - Cannot create proposals
    /// - Cannot run for council positions
    Observer,

    /// Contributor tier - Standard KYC verification
    ///
    /// **Capabilities**:
    /// - All Observer capabilities
    /// - Vote on active proposals with conviction
    /// - Create proposals (Treasury, Council, Community, Department)
    /// - Claim voting participation rewards (10 DALLA per vote)
    /// - Vote in district elections
    ///
    /// **Restrictions**:
    /// - Cannot serve on foundation board
    /// - Cannot be elected to council
    Contributor,

    /// Validator tier - Enhanced/Government KYC verification
    ///
    /// **Capabilities**:
    /// - All Contributor capabilities
    /// - Run as candidate in district elections
    /// - Serve on foundation board (if appointed)
    /// - Execute approved proposals (if council member)
    /// - Claim council service rewards (500 DALLA/month)
    /// - Access to sensitive departmental proposals
    Validator,
}

impl ParticipationTier {
    /// Convert compliance verification level to participation tier.
    ///
    /// Maps `pallet-belize-compliance` verification levels to governance tiers:
    /// - Level 0 (None): Observer (restricted access)
    /// - Level 1 (Basic): Observer
    /// - Level 2 (Standard): Contributor (voting rights)
    /// - Level 3+ (Enhanced/Government): Validator (full access)
    ///
    /// # Arguments
    ///
    /// * `level` - Verification level from compliance pallet (0-4)
    ///
    /// # Returns
    ///
    /// Appropriate `ParticipationTier` for the given verification level
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// // Account with Standard KYC gets Contributor tier
    /// let tier = ParticipationTier::from_verification_level(2);
    /// assert_eq!(tier, ParticipationTier::Contributor);
    /// ```
    pub fn from_verification_level(level: u8) -> Self {
        match level {
            0 => Self::Observer,      // None - restricted
            1 => Self::Observer,      // Basic
            2 => Self::Contributor,   // Standard
            3..=4 => Self::Validator, // Enhanced/Government
            _ => Self::Observer,
        }
    }
}

/// Government departments for compartmentalized governance workflows.
///
/// Each department has specialized authority over specific areas of national operations,
/// with dedicated treasuries and approval workflows. Department-specific proposals enable
/// targeted decision-making by domain experts while maintaining democratic oversight.
///
/// ## Department Structure
///
/// - **Independent Treasuries**: Each department manages its own budget allocation
/// - **Specialized Workflows**: Department-specific proposal types and approval thresholds
/// - **Multi-Signature Authority**: Critical operations require FSC + department head approval
/// - **Accountability**: All department actions are recorded on-chain for public audit
///
/// ## Integration with Other Systems
///
/// - **Economy Pallet**: Treasury allocations and spending authorization
/// - **Compliance Pallet**: Department-level access control and verification
/// - **Identity Pallet**: Department employee credentials and role assignments
///
/// ## Example Usage
///
/// ```rust,ignore
/// // Create department-specific proposal
/// let proposal = Call::create_proposal {
///     title: b"School Stipend Program".to_vec(),
///     description: b"Distribute 200 DALLA per student for uniforms".to_vec(),
///     proposal_type: ProposalType::Department,
///     department: Some(Department::Education),
///     metadata: None,
/// };
/// ```
#[derive(
    Encode,
    Decode,
    codec::DecodeWithMemTracking,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Debug,
    TypeInfo,
    MaxEncodedLen,
)]
pub enum Department {
    /// Ministry of Finance - Economic management and fiscal policy
    ///
    /// **Responsibilities**:
    /// - Tax collection and revenue management
    /// - National treasury oversight
    /// - Government payroll and pensions
    /// - Economic policy proposals
    /// - Financial auditing and reporting
    ///
    /// **On-Chain Prefix**: `gov.finance`
    Finance,

    /// Ministry of Education - Educational system and student services
    ///
    /// **Responsibilities**:
    /// - School funding and infrastructure
    /// - Student stipends and scholarships
    /// - Teacher payroll and training
    /// - Educational grants and programs
    /// - Curriculum development oversight
    ///
    /// **On-Chain Prefix**: `gov.education`
    Education,

    /// Ministry of Health - Healthcare services and medical infrastructure
    ///
    /// **Responsibilities**:
    /// - Hospital operations and funding
    /// - Medical supply procurement
    /// - Healthcare worker payroll
    /// - Public health programs
    /// - Medical records management (privacy-preserving)
    ///
    /// **On-Chain Prefix**: `gov.health`
    Health,

    /// Ministry of Public Works - Infrastructure and construction
    ///
    /// **Responsibilities**:
    /// - Road and bridge construction/maintenance
    /// - Public building projects
    /// - Land grants and allocation
    /// - Infrastructure contracts
    /// - Utility management
    ///
    /// **On-Chain Prefix**: `gov.works`
    Works,

    /// Ministry of Justice - Legal system and compliance
    ///
    /// **Responsibilities**:
    /// - Legal compliance enforcement
    /// - Identity verification oversight
    /// - Dispute resolution mechanisms
    /// - Court system funding
    /// - Law enforcement coordination
    ///
    /// **On-Chain Prefix**: `gov.justice`
    Justice,

    /// Belize Tourism Board - Tourism promotion and development
    ///
    /// **Responsibilities**:
    /// - Tourism marketing and promotion
    /// - Travel incentive programs (5-8% DALLA rewards)
    /// - Tourism infrastructure funding
    /// - Cultural heritage preservation
    /// - Visitor services coordination
    ///
    /// **On-Chain Prefix**: `gov.tourism`
    Tourism,

    /// Ministry of Agriculture - Food security and rural development
    ///
    /// **Responsibilities**:
    /// - Farming subsidies and support
    /// - Food security programs
    /// - Rural infrastructure development
    /// - Agricultural research funding
    /// - Land use planning
    ///
    /// **On-Chain Prefix**: `gov.agriculture`
    Agriculture,

    /// Ministry of Defense - National security and border protection
    ///
    /// **Responsibilities**:
    /// - National security operations
    /// - Border protection and monitoring
    /// - Defense infrastructure
    /// - Emergency response coordination
    /// - Classified operations (limited on-chain data)
    ///
    /// **On-Chain Prefix**: `gov.defense`
    Defense,
}

impl Department {
    /// Get department name for display
    pub fn name(&self) -> &'static str {
        match self {
            Self::Finance => "Finance",
            Self::Education => "Education",
            Self::Health => "Health",
            Self::Works => "Public Works",
            Self::Justice => "Justice",
            Self::Tourism => "Tourism",
            Self::Agriculture => "Agriculture",
            Self::Defense => "Defense",
        }
    }

    /// Get department prefix for on-chain entity (e.g., gov.finance)
    pub fn prefix(&self) -> &'static str {
        match self {
            Self::Finance => "gov.finance",
            Self::Education => "gov.education",
            Self::Health => "gov.health",
            Self::Works => "gov.works",
            Self::Justice => "gov.justice",
            Self::Tourism => "gov.tourism",
            Self::Agriculture => "gov.agriculture",
            Self::Defense => "gov.defense",
        }
    }
}

/// AR-8: SCALE-decodable department action variants.
///
/// Encoded as `call_data` bytes in `ProposalAction::DepartmentAction`.
/// New variants must be added here and handled in `execute_department_action`.
#[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo)]
pub enum DepartmentCall<AccountId, Balance> {
    /// Transfer `amount` from the governance treasury to `recipient`.
    SpendBudget {
        recipient: AccountId,
        amount: Balance,
    },
    /// Set a named policy value for the department (key → value, both bounded).
    UpdatePolicy {
        policy_key: BoundedVec<u8, ConstU32<64>>,
        policy_value: BoundedVec<u8, ConstU32<256>>,
    },
    /// No-operation: emit `DepartmentActionExecuted` event only.
    NoOp,
}

/// Convenience alias used inside the pallet module.
pub use DepartmentCall as GovDepartmentCall;

/// Foundation Board roles for strategic governance and technical oversight.
///
/// The Foundation Board provides specialized expertise and strategic direction for
/// BelizeChain's development. The 7-member board combines permanent institutional
/// representatives with rotating citizen delegates to balance stability with
/// democratic representation.
///
/// ## Board Structure
///
/// - **Total Seats**: 7-11 (depending on role expansion)
/// - **Permanent Seats**: Founder, FSC Rep, BTB Delegate, Culture Advisor (4)
/// - **Technical Seats**: Technical Steward (up to 2), Security Auditor (up to 2)
/// - **Rotating Seats**: Citizen Delegate (up to 3, elected for 1-2 year terms)
///
/// ## Appointment Process
///
/// - **Permanent Roles**: Appointed by Root or existing council members
/// - **Citizen Delegates**: Elected through district election system
/// - **Term Limits**: 1-2 years for rotating seats, indefinite for permanent
///
/// ## Multi-Signature Authority
///
/// Critical operations require consensus from board members:
/// - Treasury allocations > 10,000 DALLA require 4-of-7 approval
/// - Runtime upgrades require unanimous technical member approval
/// - Emergency actions require FSC + 2 additional board members
///
/// ## Example Usage
///
/// ```rust,ignore
/// // Appoint a security auditor (requires council origin)
/// let appointment = Call::appoint_council_member {
///     account: auditor_account.clone(),
///     role: BoardRole::SecurityAuditor,
///     term_years: 2,
/// };
/// ```
// The `DecodeWithMemTracking` bound is required because `BoardRole` now appears
// in `Event::MonetaryAuthorityProposed`. Events must satisfy it under the current
// SDK; without it the derive fails with a trait-bound error at the event site,
// not here, which makes the cause easy to misread.
#[derive(
    Encode,
    Decode,
    codec::DecodeWithMemTracking,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Debug,
    TypeInfo,
    MaxEncodedLen,
)]
#[cfg_attr(feature = "std", derive(Serialize, Deserialize))]
pub enum BoardRole {
    /// Founder - Strategic lead and innovation oversight
    ///
    /// **Responsibilities**:
    /// - Long-term vision and strategic direction
    /// - Innovation initiatives and research oversight
    /// - Partnership development
    /// - Community engagement leadership
    ///
    /// **Appointment**: Root origin (permanent)
    /// **Max Count**: 1
    Founder,

    /// Technical Steward - Infrastructure maintenance and development
    ///
    /// **Responsibilities**:
    /// - Wallet and portal infrastructure maintenance
    /// - Developer tools and documentation
    /// - API and integration support
    /// - Technical roadmap execution
    ///
    /// **Appointment**: Founder or Council (renewable terms)
    /// **Max Count**: 2
    TechnicalSteward,

    /// FSC Representative - Regulatory compliance and financial oversight
    ///
    /// **Responsibilities**:
    /// - Financial Services Commission liaison
    /// - Regulatory compliance verification
    /// - Financial auditing and reporting
    /// - Legal framework adherence
    /// - KYC/AML policy enforcement
    ///
    /// **Appointment**: FSC or Root origin (permanent)
    /// **Max Count**: 1
    FSCRepresentative,

    /// BTB Delegate - Tourism and economic development
    ///
    /// **Responsibilities**:
    /// - Belize Tourism Board liaison
    /// - Tourism DAO funding management
    /// - Travel incentive program oversight
    /// - Entertainment and cultural initiatives
    ///
    /// **Appointment**: BTB or Council (permanent)
    /// **Max Count**: 1
    BTBDelegate,

    /// Citizen Delegate - Democratic representation of token holders
    ///
    /// **Responsibilities**:
    /// - Community voice in board decisions
    /// - Feedback collection from citizens
    /// - Proposal advocacy for community needs
    /// - Democratic accountability
    ///
    /// **Appointment**: District election (1-2 year rotating terms)
    /// **Max Count**: 3 (multiple rotating seats)
    ///
    /// **Special**: This is the only rotating board role
    CitizenDelegate,

    /// Security Auditor - Code security and smart contract integrity
    ///
    /// **Responsibilities**:
    /// - Runtime upgrade code reviews
    /// - Smart contract auditing
    /// - Security vulnerability assessment
    /// - Incident response coordination
    ///
    /// **Appointment**: Council or existing auditors (renewable terms)
    /// **Max Count**: 2
    SecurityAuditor,

    /// Culture & Ethics Advisor - Cultural relevance and ethical AI
    ///
    /// **Responsibilities**:
    /// - Cultural heritage preservation in tech design
    /// - Ethical AI development oversight (Nawal AI)
    /// - Community values integration
    /// - Inclusive design advocacy
    ///
    /// **Appointment**: Council or Root (permanent)
    /// **Max Count**: 1
    CultureEthicsAdvisor,

    /// Central Bank Governor - Monetary authority oversight
    ///
    /// **Responsibilities**:
    /// - bBZD reserve backing attestation (`update_reserves`)
    /// - Minting authorization (`set_minter_authorization`)
    /// - Monetary policy proposals to the Foundation Board
    /// - Joint oversight of the treasury with the FSC Representative
    ///
    /// **Appointment**: FSC or Root (permanent)
    /// **Max Count**: 1
    ///
    /// **Delegation**: The seat is held by an account, and governance resolves
    /// members by account (`CouncilMembers::<T>::get`). So the holder can issue a
    /// `proxy` scoped to `Governance` and let a staff member act for the seat
    /// while the councils still see the holder's account. Where FSC and Central
    /// Bank must both approve rather than one delegating, use `multisig`.
    ///
    /// **Encoding note**: appended last on purpose. SCALE encodes this enum by
    /// variant index, and `CouncilMember.role` is stored in `CouncilMembers`;
    /// inserting a variant anywhere but the end would reindex the existing
    /// seats and silently rewrite who holds which role.
    CentralBankGovernor,
}

impl BoardRole {
    /// Get role name for display
    pub fn name(&self) -> &'static str {
        match self {
            Self::Founder => "Founder",
            Self::TechnicalSteward => "Technical Steward",
            Self::FSCRepresentative => "FSC Representative",
            Self::BTBDelegate => "BTB Delegate",
            Self::CitizenDelegate => "Citizen Delegate",
            Self::SecurityAuditor => "Security Auditor",
            Self::CultureEthicsAdvisor => "Culture & Ethics Advisor",
            Self::CentralBankGovernor => "Central Bank Governor",
        }
    }

    /// Check if role requires rotation.
    /// All roles are now subject to term limits and rotation — no role is permanently exempt.
    pub fn is_rotating(&self) -> bool {
        true
    }

    /// Maximum allowed members per role
    pub fn max_count(&self) -> u32 {
        match self {
            Self::Founder => 1,
            Self::TechnicalSteward => 2,
            Self::FSCRepresentative => 1,
            Self::BTBDelegate => 1,
            // Five, not three: the district roster seats twelve delegates
            // (3+2+1+2+2+2 across the six districts), so a cap of three made
            // that roster unrepresentable. Five keeps a spare seat above the
            // twelve `GENESIS_SEAT_LADDER` can hand out.
            Self::CitizenDelegate => 5,
            Self::SecurityAuditor => 2,
            Self::CultureEthicsAdvisor => 1,
            Self::CentralBankGovernor => 1,
        }
    }
}

/// Fixed order in which genesis council seats are handed out.
///
/// `GenesisConfig::council_members` is `Vec<(AccountId, community_rank,
/// pouw_contribution)>` with no role field, so a genesis member's role has to be
/// derived from its seat index. This ladder is what makes that derivation
/// respect [`BoardRole::max_count`]: `Founder` is first and appears once, then the
/// permanent technical/regulatory seats, then the rotating citizen delegates.
///
/// It has twelve seats, one per delegate the six districts can seat
/// (3+2+1+2+2+2), and an over-long `council_members` list is rejected rather
/// than silently clamped.
///
/// **Keep in step with `BoardRole::max_count`.** If a cap is lowered below the
/// number of times its role appears here, genesis will seat more members of that
/// role than the runtime allows. `seat_ladder_respects_every_role_cap` is the
/// test that enforces it, so the two cannot drift apart silently again.
///
/// The order matters beyond `.len()`. Seats are handed out from the start of this
/// slice, so the leading entries are what a *small* genesis gets: a three-seat
/// board takes the first three and must end up with three distinct roles, not
/// one role counted three times. Only the trailing rotating delegates are put
/// back-to-back, because `CitizenDelegate` is the one role whose cap exceeds two
/// and therefore the only role that can absorb the remaining seats.
const GENESIS_SEAT_LADDER: &[BoardRole] = &[
    BoardRole::Founder,
    BoardRole::TechnicalSteward,
    BoardRole::FSCRepresentative,
    BoardRole::TechnicalSteward,
    BoardRole::BTBDelegate,
    BoardRole::SecurityAuditor,
    BoardRole::SecurityAuditor,
    BoardRole::CultureEthicsAdvisor,
    BoardRole::CitizenDelegate,
    BoardRole::CitizenDelegate,
    BoardRole::CitizenDelegate,
    BoardRole::CitizenDelegate,
];

/// Belize's 6 administrative districts (Phase 6)
#[derive(Encode, Decode, Clone, Copy, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
#[cfg_attr(feature = "std", derive(Serialize, Deserialize))]
pub enum BelizeDistrict {
    /// Belize District (largest population, includes Belize City)
    Belize,
    /// Cayo District (western, capital Belmopan)
    Cayo,
    /// Corozal District (northern, near Mexico border)
    Corozal,
    /// Orange Walk District (northern, sugar cane region)
    OrangeWalk,
    /// Stann Creek District (southern coast, tourism hub)
    StannCreek,
    /// Toledo District (southernmost, diverse indigenous population)
    Toledo,
}

impl BelizeDistrict {
    /// Get district name for display
    pub fn name(&self) -> &'static str {
        match self {
            Self::Belize => "Belize District",
            Self::Cayo => "Cayo District",
            Self::Corozal => "Corozal District",
            Self::OrangeWalk => "Orange Walk District",
            Self::StannCreek => "Stann Creek District",
            Self::Toledo => "Toledo District",
        }
    }

    /// Get number of council seats allocated per district (proportional to population)
    pub fn seat_allocation(&self) -> u32 {
        match self {
            Self::Belize => 3,     // Largest population
            Self::Cayo => 2,       // Second largest
            Self::Corozal => 1,    // Smaller population
            Self::OrangeWalk => 2, // Medium population
            Self::StannCreek => 2, // Medium population (tourism)
            Self::Toledo => 2,     // Smallest but needs representation
        }
    }

    /// Convert district to index (for events)
    pub fn to_index(&self) -> u8 {
        match self {
            Self::Belize => 0,
            Self::Cayo => 1,
            Self::Corozal => 2,
            Self::OrangeWalk => 3,
            Self::StannCreek => 4,
            Self::Toledo => 5,
        }
    }

    /// Convert index to district (for extrinsics)
    pub fn from_index(index: u8) -> Option<Self> {
        match index {
            0 => Some(Self::Belize),
            1 => Some(Self::Cayo),
            2 => Some(Self::Corozal),
            3 => Some(Self::OrangeWalk),
            4 => Some(Self::StannCreek),
            5 => Some(Self::Toledo),
            _ => None,
        }
    }
}

/// Election status (Phase 6)
#[derive(Encode, Decode, Clone, Copy, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
#[cfg_attr(feature = "std", derive(Serialize, Deserialize))]
pub enum ElectionStatus {
    /// Election announced, candidates can register
    Registration,
    /// Voting is open
    Voting,
    /// Election completed, results finalized
    Finalized,
    /// Election cancelled
    Cancelled,
}

/// Trait for compliance checking
pub trait ComplianceCheck<AccountId> {
    /// Check if account can participate in governance
    fn can_participate_in_governance(account: &AccountId) -> bool;

    /// CRIT-2 FIX: Return the number of accounts eligible to vote.
    /// Used to set dynamic quorum instead of a hardcoded placeholder.
    /// Default implementation returns 1 to avoid division-by-zero in callers.
    fn eligible_voter_count() -> u32 {
        1
    }
}

// GOVERNANCE_ID removed (E-7): dead constant, never used.

/// Minimum and maximum council members (design: 7 seats minimum, 12 maximum).
/// Enforced by the `GovernanceParameter::CouncilSize` update guard.
pub const MIN_COUNCIL_MEMBERS: u32 = 7;
pub const MAX_COUNCIL_MEMBERS: u32 = 12;

/// Voting periods in blocks (7 days = 7 * 24 * 60 * 10 = 100,800 blocks at 6s per block)
pub const VOTING_PERIOD: u32 = 100_800; // 7 days

/// Supermajority threshold (66%)
pub const SUPERMAJORITY_THRESHOLD: u32 = 66;

#[frame_support::pallet]
pub mod pallet {
    use super::*;
    use frame_support::ensure;
    use frame_system::pallet_prelude::{BlockNumberFor, OriginFor};
    use frame_system::{ensure_root, ensure_signed};
    use sp_runtime::{traits::Zero, SaturatedConversion};
    use sp_std::prelude::*;

    /// On-chain storage version for this pallet.
    ///
    /// Bump this and register a migration in the runtime's `Migrations` tuple
    /// whenever this pallet's storage layout changes.
    pub const STORAGE_VERSION: frame_support::traits::StorageVersion =
        frame_support::traits::StorageVersion::new(0);

    #[pallet::pallet]
    #[pallet::storage_version(STORAGE_VERSION)]
    pub struct Pallet<T>(_);

    #[pallet::config]
    pub trait Config: frame_system::Config {
        /// The overarching event type
        /// The currency used for governance operations
        type Currency: Currency<Self::AccountId> + ReservableCurrency<Self::AccountId>;

        /// Source of randomness for council selection
        type Randomness: Randomness<Self::Hash, BlockNumberFor<Self>>;

        /// Council origin for administrative functions
        type CouncilOrigin: EnsureOrigin<Self::RuntimeOrigin>;

        /// Community origin for community proposals
        type CommunityOrigin: EnsureOrigin<Self::RuntimeOrigin>;

        /// Compliance provider for KYC/AML checks
        type ComplianceProvider: ComplianceCheck<Self::AccountId>;

        /// Community participation tracker (Phase 6 integration)
        type CommunityParticipation: GovernanceParticipation<Self::AccountId>;

        /// Minimum deposit for proposals
        #[pallet::constant]
        type MinimumDeposit: Get<<Self::Currency as Currency<Self::AccountId>>::Balance>;

        /// Voting period duration in blocks
        #[pallet::constant]
        type VotingPeriod: Get<BlockNumberFor<Self>>;

        /// Launch period before voting starts
        #[pallet::constant]
        type LaunchPeriod: Get<BlockNumberFor<Self>>;

        /// Weight information for extrinsics
        type WeightInfo: WeightInfo;

        /// Benchmark-only: write real KYC state for `account` so the KYC gate
        /// runs its production path instead of a shim that answers "verified"
        /// without touching storage.
        #[cfg(feature = "runtime-benchmarks")]
        fn seed_bench_kyc(_account: &Self::AccountId, _level: u8) {}

        /// Maximum number of candidates per district election.
        /// Bounds the `iter_prefix().collect()` in `finalize_district_election`.
        #[pallet::constant]
        type MaxCandidatesPerElection: Get<u32>;

        /// Maximum consecutive terms a council member can serve before a mandatory break.
        #[pallet::constant]
        type MaxConsecutiveTerms: Get<u8>;

        /// Maximum number of permanent-role term extensions allowed (advisory; full enforcement
        /// requires a governance proposal).
        #[pallet::constant]
        type MaxPermanentTermExtensions: Get<u8>;

        /// Minimum blocks between successive proposal submissions from the same account.
        /// Emergency proposals (`is_emergency = true`) bypass this cooldown.
        #[pallet::constant]
        type ProposalCooldown: Get<BlockNumberFor<Self>>;

        /// Enactment delay (blocks) for Constitutional proposals.
        #[pallet::constant]
        type EnactmentPeriodConstitutional: Get<BlockNumberFor<Self>>;

        /// Enactment delay (blocks) for Economic proposals.
        #[pallet::constant]
        type EnactmentPeriodEconomic: Get<BlockNumberFor<Self>>;

        /// Enactment delay (blocks) for Standard / Technical / Community proposals.
        #[pallet::constant]
        type EnactmentPeriodStandard: Get<BlockNumberFor<Self>>;

        // ── Phase 2A: Quadratic voting ────────────────────────────────────────

        /// Whether stake-based quadratic voting is enabled.
        /// When `true`, stake units are square-rooted before being added to voting
        /// weight, preventing pure wealth domination of governance.
        #[pallet::constant]
        type QuadraticVotingEnabled: Get<bool>;

        /// Hard ceiling on stake-derived voting units per account.
        /// No account may gain more than this many units from stake regardless of
        /// how much DALLA they hold.  Applies before and after the QV square-root.
        #[pallet::constant]
        type MaxVotingUnits: Get<u32>;

        /// DALLA (in smallest unit) required per 1 raw stake-voting unit
        /// before the quadratic root is applied.
        #[pallet::constant]
        type StakeUnitSize: Get<<Self::Currency as Currency<Self::AccountId>>::Balance>;

        // ── Phase 2B: Wealth → responsibility ────────────────────────────────

        /// Stake balance threshold above which an account is classified as a
        /// "large holder" and subject to participation requirements.
        #[pallet::constant]
        type LargeHolderStakeThreshold: Get<<Self::Currency as Currency<Self::AccountId>>::Balance>;

        /// Minimum vote-participation rate (out of 100) required from large
        /// holders each quarter.  Holders who fall below this rate have their
        /// effective voting multiplier halved until the next quarterly reset.
        #[pallet::constant]
        type LargeHolderMinParticipationRate: Get<u8>;

        // ── Phase 4C: Exit right ──────────────────────────────────────────────

        /// Number of blocks for which a generated exit proof remains valid.
        /// Default: ~30 days at 6 s/block = 432,000 blocks.
        /// Any account may generate a proof of their on-chain state at any time.
        #[pallet::constant]
        type ExitProofValidity: Get<BlockNumberFor<Self>>;

        // ── Phase 5A: Addiction-loop circuit breaker ──────────────────────────

        /// Cross-pallet behavior-flag provider (oracle pallet implementation).
        /// When an account has an active flag, their proposal and vote actions
        /// are temporarily blocked as a circuit breaker.
        type BehaviorFlags: BehaviorFlagProvider<Self::AccountId, BlockNumberFor<Self>>;

        // ── Phase 6A: Constitutional dual-house ratification ───────────────────

        /// Runtime dual-house membership provider bridging to pallet_collective
        /// Instance1 (Technical) and Instance2 (Governance) for constitutional
        /// ratification checks.
        type DualHouseProvider: DualHouseProvider<Self::AccountId>;

        // ── Phase 6B: Constitutional parameter locks ───────────────────────────

        /// Origin required to lock or unlock a chain parameter constitutionally.
        /// Wired to `TechnicalCouncilSuperMajority` during bootstrap.
        /// TODO(MAINNET): Replace with dual-council compound origin.
        type ConstitutionalAdminOrigin: EnsureOrigin<Self::RuntimeOrigin>;

        // ── CONS-029: Emergency veto window ────────────────────────────────────

        /// Number of blocks emergency declarations remain in pending state
        /// before activation, allowing council veto.
        /// Default: 14,400 blocks (~24 hours at 6s/block).
        #[pallet::constant]
        type EmergencyVetoWindow: Get<BlockNumberFor<Self>>;

        // ── CONS-030: Action-type timelocks ────────────────────────────────────

        /// Minimum enactment delay for runtime upgrade proposals.
        /// Default: 100,800 blocks (~7 days at 6s/block).
        #[pallet::constant]
        type RuntimeUpgradeMinTimelock: Get<BlockNumberFor<Self>>;

        /// Minimum enactment delay for parameter change proposals.
        /// Default: 28,800 blocks (~48 hours at 6s/block).
        #[pallet::constant]
        type ParameterChangeMinTimelock: Get<BlockNumberFor<Self>>;

        // ── S5-4: Treasury per-period spend cap ─────────────────────────────

        /// Maximum cumulative treasury spend per rolling period.
        /// Prevents treasury drain attacks even if governance is compromised.
        #[pallet::constant]
        type MaxTreasurySpendPerPeriod: Get<BalanceOf<Self>>;

        /// Length of each treasury spending period in blocks.
        /// Cumulative spend resets at the start of each period.
        /// Default: 14,400 blocks (~24 hours at 6s/block).
        #[pallet::constant]
        type TreasurySpendPeriod: Get<BlockNumberFor<Self>>;

        /// Minimum quorum percentage for referendums and proposal finalization
        /// (P0-17 FIX). Prevents referendum creators from setting a trivially
        /// low quorum (e.g. 1%) and is also the participation floor a proposal
        /// must reach before it can be approved.
        /// Value is in range 1-100.  Recommended: 10.
        #[pallet::constant]
        type MinQuorumPercentage: Get<u8>;

        /// Origin allowed to apply a ratified runtime upgrade (H-3 FIX).
        ///
        /// Wired to `GovernanceCouncilSuperMajority` at the runtime level so the
        /// upgrade path no longer depends on `Root`/sudo existing. `Root` remains
        /// a bypass for testnet bootstrapping and emergencies.
        type RuntimeUpgradeOrigin: EnsureOrigin<Self::RuntimeOrigin>;

        // ── Conviction locks ─────────────────────────────────────────────────

        /// Base amount reserved per conviction level (see
        /// [`CONVICTION_BOND_MULTIPLIERS`]). Level 0 reserves nothing.
        #[pallet::constant]
        type ConvictionBondBase: Get<BalanceOf<Self>>;

        /// Lock period for conviction level 1. Default: ~7 days at 6s/block.
        #[pallet::constant]
        type ConvictionLockShort: Get<BlockNumberFor<Self>>;

        /// Lock period for conviction level 2. Default: ~30 days at 6s/block.
        #[pallet::constant]
        type ConvictionLockMedium: Get<BlockNumberFor<Self>>;

        /// Lock period for conviction level 3. Default: ~90 days at 6s/block.
        #[pallet::constant]
        type ConvictionLockLong: Get<BlockNumberFor<Self>>;
    }

    /// Type alias for balance amounts
    pub type BalanceOf<T> =
        <<T as Config>::Currency as Currency<<T as frame_system::Config>::AccountId>>::Balance;

    /// Council member information
    #[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
    #[cfg_attr(feature = "std", derive(Serialize, Deserialize))]
    pub struct CouncilMember<AccountId, BlockNumber> {
        /// Member account ID
        pub account: AccountId,
        /// Foundation board role (Phase 4)
        pub role: BoardRole,
        /// Term end block (Phase 4)
        pub term_end: BlockNumber,
        /// Whether this is a rotating position (Phase 4)
        pub is_rotating: bool,
        /// Community rank score
        pub community_rank: u32,
        /// PoUW contribution score
        pub pouw_contribution: u32,
        /// Total voting weight
        pub voting_weight: u32,
        /// Term start block
        pub term_start: BlockNumber,
        /// Election votes received
        pub votes_received: u32,
        /// Proposals authored
        pub proposals_authored: u32,
        /// Voting participation rate
        pub participation_rate: u8,
        /// Number of consecutive terms served (incremented on re-appointment, reset to 0 on fresh start).
        /// Used to enforce `MaxConsecutiveTerms`.
        pub consecutive_terms: u8,
    }

    /// Proposal information
    #[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
    pub struct Proposal<AccountId, BlockNumber, Balance> {
        /// Proposal ID
        pub id: u32,
        /// Proposer account
        pub proposer: AccountId,
        /// Proposal title
        pub title: BoundedVec<u8, ConstU32<256>>,
        /// Proposal description
        pub description: BoundedVec<u8, ConstU32<1024>>,
        /// Proposal type
        pub proposal_type: ProposalType,
        /// Required voting threshold
        pub threshold: VotingThreshold,
        /// Deposit amount
        pub deposit: Balance,
        /// Voting start block
        pub voting_start: BlockNumber,
        /// Voting end block  
        pub voting_end: BlockNumber,
        /// Current vote tally
        pub vote_tally: VoteTally,
        /// Proposal status
        pub status: ProposalStatus,
        /// Emergency flag
        pub is_emergency: bool,
        /// Department that owns this proposal (None for general proposals)
        pub department: Option<Department>,
        /// District that owns this proposal (None for national proposals) - NEW
        pub district: Option<BelizeDistrict>,
        /// Whether this proposal requires cross-department approval
        pub requires_cross_approval: bool,
        /// Departments that have approved this cross-department proposal
        pub cross_approved_by: BoundedVec<Department, ConstU32<8>>,
        /// Executable action for this proposal (Phase 5)
        pub action: Option<ProposalAction<AccountId, Balance>>,
        /// Block number when proposal was executed (Phase 5)
        pub executed_at: Option<BlockNumber>,
    }

    /// Types of governance proposals with specialized approval requirements.
    ///
    /// Each proposal type has different voting thresholds, time periods, and
    /// required approvals based on the sensitivity and impact of the decision.
    ///
    /// ## Approval Requirements
    ///
    /// | Type | Threshold | Approval Authority | Voting Period |
    /// |------|-----------|-------------------|---------------|
    /// | Treasury | Simple (51%) | Council or FSC | 7 days |
    /// | Council | Supermajority (66%) | Council | 7 days |
    /// | Community | Simple (51%) | Community vote | 7 days |
    /// | Department | Simple (51%) | Dept head + FSC | 3 days |
    /// | Emergency | Unanimous Council | Council + Root | 24 hours |
    ///
    /// ## Economic Integration
    ///
    /// - **Treasury proposals**: Require sufficient treasury balance verification
    /// - **Department proposals**: Check department-specific treasury allocation
    /// - **Emergency proposals**: Can override normal treasury limits
    ///
    /// ## Example Usage
    ///
    /// ```rust,ignore
    /// // Create a treasury spending proposal (requires Contributor tier)
    /// let proposal = Call::create_proposal {
    ///     title: b"Community Center Funding".to_vec(),
    ///     description: b"Allocate 5,000 DALLA for district community center".to_vec(),
    ///     proposal_type: ProposalType::Treasury,
    ///     department: None, // Treasury proposals not department-specific
    ///     metadata: None,
    /// };
    /// ```
    #[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
    pub enum ProposalType {
        /// Constitutional amendments - Fundamental governance changes
        ///
        /// **Requirements**:
        /// - Proposer must have Validator tier
        /// - Supermajority (66%) or Unanimous approval
        /// - Extended voting period
        ///
        /// **Use Cases**:
        /// - Fundamental governance structure changes
        /// - Voting threshold modifications
        /// - Constitutional rights and rules
        /// - System-wide governance reforms
        Constitutional,

        /// Economic policy changes - Financial and treasury management
        ///
        /// **Requirements**:
        /// - Proposer must have Contributor tier or higher
        /// - Treasury must have sufficient balance
        /// - Simple majority (51%) or Supermajority for large amounts
        ///
        /// **Use Cases**:
        /// - Treasury spending and allocations
        /// - Economic policy adjustments
        /// - Tax and revenue strategies
        /// - Financial incentive programs
        Economic,

        /// Council membership and governance structure changes
        ///
        /// **Requirements**:
        /// - Proposer must have Validator tier
        /// - Supermajority (66%) for approval
        /// - Existing council member approval
        ///
        /// **Use Cases**:
        /// - Add/remove council members
        /// - Change council structure
        /// - Modify member responsibilities
        /// - Update governance roles
        Council,

        /// Technical upgrades - Runtime and infrastructure changes
        ///
        /// **Requirements**:
        /// - Proposer must have Validator tier
        /// - Technical review by Security Auditor
        /// - Supermajority approval
        ///
        /// **Use Cases**:
        /// - Runtime upgrades
        /// - Smart contract deployments
        /// - Infrastructure improvements
        /// - Protocol modifications
        Technical,

        /// Emergency measures - Urgent national security actions
        ///
        /// **Requirements**:
        /// - Root or FSC origin
        /// - Unanimous council approval for non-Root
        /// - Immediate execution capability
        ///
        /// **Use Cases**:
        /// - National security threats
        /// - Economic crises
        /// - Natural disaster response
        /// - System vulnerability patches
        Emergency,

        /// International agreements - Cross-border and diplomatic
        ///
        /// **Requirements**:
        /// - Proposer must have Validator tier
        /// - FSC and relevant ministry approval
        /// - Supermajority approval
        ///
        /// **Use Cases**:
        /// - International partnerships
        /// - Cross-border agreements
        /// - Trade policies
        /// - Diplomatic initiatives
        International,

        /// Community-driven initiatives and programs
        ///
        /// **Requirements**:
        /// - Proposer must have Contributor tier
        /// - Simple majority (51%) for approval
        /// - Open to all verified citizens
        ///
        /// **Use Cases**:
        /// - Community programs
        /// - Local initiatives
        /// - Cultural events
        /// - Public feedback collection
        Community,

        /// District-specific local proposals - NEW
        ///
        /// **Requirements**:
        /// - Proposer must be resident of the district (verified via Identity)
        /// - Only district residents can vote
        /// - Simple majority (51%) for approval
        /// - District council approval for budgets > 10,000 DALLA
        ///
        /// **Use Cases**:
        /// - Local infrastructure projects (roads, bridges, public facilities)
        /// - District cultural events and festivals
        /// - Local education programs
        /// - District tourism initiatives
        /// - Municipal services (waste management, utilities)
        /// - Local economic development
        ///
        /// **Examples**:
        /// - Belize District: Road repairs in Belize City, coastal protection
        /// - Cayo District: Mountain Pine Ridge conservation, adventure tourism
        /// - Orange Walk: Sugar industry support, river cleanup
        /// - Corozal: Border infrastructure, trade facilitation
        /// - Stann Creek: Beach preservation, reef conservation
        /// - Toledo: Indigenous cultural programs, eco-tourism
        DistrictLocal,

        /// Wellbeing funding proposals - Phase 5B
        ///
        /// **Requirements**:
        /// - Proposer must have Contributor tier or higher
        /// - Simple majority (51%) for approval
        /// - 3-day voting period; reduced minimum deposit (5 DALLA)
        ///
        /// **Use Cases**:
        /// - Mental health programme grants
        /// - Digital wellness initiatives (anti-addiction UX, screen-time education)
        /// - Community wellbeing research and tooling
        /// - Occupational health support for gig-economy workers
        WellbeingFunding,
    }

    /// Voting threshold requirements
    #[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
    pub enum VotingThreshold {
        /// Simple majority (>50%)
        SimpleMajority,
        /// Supermajority (66%)
        Supermajority,
        /// Unanimous (100%)
        Unanimous,
        /// Custom percentage
        Custom(u8),
    }

    /// Vote tally tracking
    #[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
    pub struct VoteTally {
        /// Votes in favor
        pub ayes: u32,
        /// Votes against
        pub nays: u32,
        /// Abstentions
        pub abstentions: u32,
        /// Total voting weight
        pub total_weight: u32,
        /// Participation percentage
        pub participation: u8,
    }

    /// Proposal status
    #[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
    pub enum ProposalStatus {
        /// Proposal submitted, waiting for launch period
        Pending,
        /// Voting period active
        Voting,
        /// Proposal approved
        Approved,
        /// Proposal rejected
        Rejected,
        /// Proposal cancelled
        Cancelled,
        /// Proposal executed
        Executed,
    }

    /// Individual vote record
    #[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
    pub struct Vote {
        /// Vote choice
        pub vote: VoteChoice,
        /// Voting weight used
        pub weight: u32,
        /// Vote conviction/lock period
        pub conviction: u8,
        /// Voting timestamp
        pub timestamp: u32,
    }

    /// Vote choices
    #[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
    pub enum VoteChoice {
        /// Vote in favor
        Aye,
        /// Vote against
        Nay,
        /// Abstain from voting
        Abstain,
    }

    /// Executable actions for approved proposals (Phase 5)
    // `DecodeWithMemTracking` is required because `ProposalAction` is an argument
    // of `set_proposal_action`, and every `Call` variant argument must satisfy it
    // under the current SDK. The local member enums below carry it for the same
    // reason (a nested type must satisfy the derive's bound).
    #[derive(
        Encode,
        Decode,
        codec::DecodeWithMemTracking,
        Clone,
        PartialEq,
        Eq,
        Debug,
        TypeInfo,
        MaxEncodedLen,
    )]
    pub enum ProposalAction<AccountId, Balance> {
        /// Transfer funds from treasury
        TreasurySpend {
            recipient: AccountId,
            amount: Balance,
        },
        /// Upgrade the runtime code
        RuntimeUpgrade {
            code_hash: BoundedVec<u8, ConstU32<32>>,
        },
        /// Change governance parameter
        ParameterChange {
            parameter: GovernanceParameter,
            new_value: u32,
        },
        /// Execute department-specific action
        DepartmentAction {
            department: Department,
            call_data: BoundedVec<u8, ConstU32<1024>>,
        },
        /// Execute emergency action
        EmergencyAction { action_type: EmergencyActionType },
    }

    /// Governance parameters that can be changed via proposals (Phase 5)
    #[derive(
        Encode,
        Decode,
        codec::DecodeWithMemTracking,
        Clone,
        Copy,
        PartialEq,
        Eq,
        Debug,
        TypeInfo,
        MaxEncodedLen,
    )]
    pub enum GovernanceParameter {
        /// Duration of voting period in blocks
        VotingPeriod,
        /// Duration of launch period in blocks
        LaunchPeriod,
        /// Minimum deposit required for proposals
        MinimumDeposit,
        /// Supermajority threshold percentage (0-100)
        SupermajorityThreshold,
        /// Maximum council size
        CouncilSize,
        /// Emergency mode timeout in blocks
        EmergencyTimeout,
    }

    /// Emergency action types (Phase 5)
    #[derive(
        Encode,
        Decode,
        codec::DecodeWithMemTracking,
        Clone,
        Copy,
        PartialEq,
        Eq,
        Debug,
        TypeInfo,
        MaxEncodedLen,
    )]
    pub enum EmergencyActionType {
        /// Activate emergency mode
        ActivateEmergency,
        /// Deactivate emergency mode
        DeactivateEmergency,
        /// Freeze a specific account
        FreezeAccount,
        /// Unfreeze a specific account
        UnfreezeAccount,
        /// Halt all governance operations
        HaltGovernance,
        /// Resume governance operations
        ResumeGovernance,
    }

    /// Council election information (Phase 6)
    #[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
    #[cfg_attr(feature = "std", derive(Serialize, Deserialize))]
    pub struct Election<BlockNumber> {
        /// Election ID (block number when started)
        pub id: BlockNumber,
        /// District this election is for
        pub district: BelizeDistrict,
        /// Number of council seats available
        pub seats: u32,
        /// Registration end block
        pub registration_end: BlockNumber,
        /// Voting start block
        pub voting_start: BlockNumber,
        /// Voting end block
        pub voting_end: BlockNumber,
        /// Current election status
        pub status: ElectionStatus,
        /// Total votes cast
        pub total_votes: u32,
    }

    /// Election candidate information (Phase 6)
    #[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
    pub struct ElectionCandidate<AccountId, BlockNumber> {
        /// Candidate account ID
        pub account: AccountId,
        /// District they're running in
        pub district: BelizeDistrict,
        /// Election ID
        pub election_id: BlockNumber,
        /// Campaign platform/statement
        pub platform: BoundedVec<u8, ConstU32<512>>,
        /// Total votes received
        pub votes: u32,
        /// Registration block
        pub registered_at: BlockNumber,
    }

    /// Vote delegation information (Phase 7)
    #[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
    pub struct VoteDelegation<AccountId, BlockNumber> {
        /// Account delegating votes
        pub delegator: AccountId,
        /// Account receiving delegated votes
        pub delegate: AccountId,
        /// When delegation was created
        pub created_at: BlockNumber,
        /// Expiry block (delegation expires after this)
        pub expires_at: BlockNumber,
        /// Whether this delegation is currently active
        pub is_active: bool,
    }

    /// Proposal amendment (Phase 7)
    #[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
    pub struct ProposalAmendment<BlockNumber> {
        /// Proposal ID being amended
        pub proposal_id: u32,
        /// New title (if changed)
        pub new_title: Option<BoundedVec<u8, ConstU32<256>>>,
        /// New description (if changed)
        pub new_description: Option<BoundedVec<u8, ConstU32<1024>>>,
        /// When amendment was proposed
        pub proposed_at: BlockNumber,
        /// Whether amendment was applied
        pub is_applied: bool,
    }

    /// Referendum for direct democracy voting on specific questions.
    ///
    /// Referendums allow citizens to vote directly on specific policy questions,
    /// bypassing the representative council system. Requires quorum for validity.
    ///
    /// ## Referendum Types
    ///
    /// - **Binary**: Yes/No questions
    /// - **Multiple Choice**: Select one option from many
    /// - **Approval**: Approve/Reject with abstention option
    ///
    /// ## Quorum Requirements
    ///
    /// - National referendums: 40% participation minimum
    /// - District referendums: 30% participation minimum
    /// - Emergency referendums: 50% participation minimum
    ///
    /// ## Example Usage
    ///
    /// ```rust,ignore
    /// // Create national referendum on voting age
    /// governance.createReferendum(
    ///     title: "Lower Voting Age to 16",
    ///     description: "Should voting age be lowered?",
    ///     options: vec!["Yes", "No"],
    ///     quorum: 40,  // 40% participation required
    ///     duration: 201600,  // 14 days in blocks
    ///     district: None,  // National referendum
    /// )
    /// ```
    #[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
    pub struct Referendum<AccountId, BlockNumber> {
        /// Unique referendum ID
        pub id: u32,
        /// Creator of the referendum
        pub creator: AccountId,
        /// Referendum title (max 256 bytes)
        pub title: BoundedVec<u8, ConstU32<256>>,
        /// Referendum description (max 1024 bytes)
        pub description: BoundedVec<u8, ConstU32<1024>>,
        /// Voting options (e.g., ["Yes", "No", "Abstain"])
        pub options: BoundedVec<BoundedVec<u8, ConstU32<128>>, ConstU32<10>>, // Max 10 options
        /// Quorum percentage required (0-100)
        pub quorum_percentage: u8,
        /// Block when voting starts
        pub voting_start: BlockNumber,
        /// Block when voting ends
        pub voting_end: BlockNumber,
        /// Current vote counts per option
        pub vote_counts: BoundedVec<u32, ConstU32<10>>, // Vote count per option
        /// Total votes cast
        pub total_votes: u32,
        /// Current status
        pub status: ReferendumStatus,
        /// Optional district (None = national)
        pub district: Option<BelizeDistrict>,
        /// Winning option index (set after finalization)
        pub winning_option: Option<u8>,
    }

    /// Referendum status tracking
    #[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
    pub enum ReferendumStatus {
        /// Referendum is active, accepting votes
        Active,
        /// Referendum ended, quorum met, executed
        Passed,
        /// Referendum ended, quorum not met
        Failed,
        /// Referendum cancelled by governance
        Cancelled,
    }

    /// Individual vote on a referendum
    #[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
    pub struct ReferendumVote {
        /// Voter account
        pub voter: BoundedVec<u8, ConstU32<32>>, // AccountId as bytes
        /// Option index voted for (0-based)
        pub option_index: u8,
        /// Block when vote was cast
        pub voted_at: u32, // BlockNumber as u32
        /// Vote weight (based on community rank + PoUW)
        pub weight: u32,
    }

    /// District budget allocation for fiscal year management.
    ///
    /// Tracks allocated funds, spending, and funded proposals per district.
    /// Enables transparent budget management and accountability at district level.
    ///
    /// ## Fiscal Year Management
    ///
    /// - Budgets reset annually based on national allocations
    /// - Districts can request budget amendments via proposals
    /// - Inter-district transfers require multi-sig approval
    /// - Unspent funds roll over to next fiscal year (up to 20%)
    ///
    /// ## Example Usage
    ///
    /// ```rust,ignore
    /// // Allocate 5M DALLA to Cayo District for fiscal year
    /// governance.allocate_district_budget(
    ///     district_index: 1,  // Cayo
    ///     amount: 5_000_000_000000,  // 5M DALLA (12 decimals)
    ///     fiscal_year_blocks: 5_256_000,  // 1 year in blocks
    /// )
    /// ```
    #[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
    pub struct DistrictBudget<Balance, BlockNumber> {
        /// District identifier
        pub district: BelizeDistrict,
        /// Total allocated budget for fiscal year
        pub allocated: Balance,
        /// Amount already spent
        pub spent: Balance,
        /// Proposal IDs funded from this budget
        pub proposals_funded: BoundedVec<u32, ConstU32<100>>, // Max 100 proposals per year
        /// Block when fiscal year started
        pub fiscal_year_start: BlockNumber,
        /// Block when fiscal year ends
        pub fiscal_year_end: BlockNumber,
        /// Whether budget is active
        pub is_active: bool,
    }

    /// Treasury spend proposal for multi-sig approval workflow.
    ///
    /// Larger treasury spends (>10,000 DALLA) require Foundation Board approval
    /// via multi-signature workflow. Tracks approval status and signatories.
    ///
    /// ## Approval Workflow
    ///
    /// 1. Proposal created by authorized account
    /// 2. Foundation Board members sign (4-of-7 required)
    /// 3. Once threshold met, proposal executable
    /// 4. Execution transfers funds and records transaction
    ///
    /// ## Thresholds
    ///
    /// - < 10,000 DALLA: Single signature (council/FSC)
    /// - 10,000 - 100,000 DALLA: 3-of-7 multi-sig
    /// - > 100,000 DALLA: 4-of-7 multi-sig
    ///
    /// ## Example Usage
    ///
    /// ```rust,ignore
    /// // Create treasury spend proposal
    /// governance.propose_treasury_spend(
    ///     recipient: contractor_account,
    ///     amount: 50_000_000000,  // 50K DALLA
    ///     description: "Road construction payment",
    ///     district: Some(BelizeDistrict::Cayo),
    /// )
    /// ```
    #[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
    pub struct TreasurySpendProposal<AccountId, Balance, BlockNumber> {
        /// Unique proposal ID
        pub id: u32,
        /// Proposer account
        pub proposer: AccountId,
        /// Recipient of funds
        pub recipient: AccountId,
        /// Amount to transfer
        pub amount: Balance,
        /// Description/justification (max 512 bytes)
        pub description: BoundedVec<u8, ConstU32<512>>,
        /// Optional district (for district budget tracking)
        pub district: Option<BelizeDistrict>,
        /// Accounts that have approved (max 7 for Foundation Board)
        pub approvals: BoundedVec<AccountId, ConstU32<7>>,
        /// Required approval threshold
        pub threshold: u8,
        /// Block when proposal was created
        pub created_at: BlockNumber,
        /// Block when proposal expires (30 days default)
        pub expires_at: BlockNumber,
        /// Whether proposal has been executed
        pub executed: bool,
    }

    /// Proposal priority levels for queue management and processing order.
    ///
    /// Priority determines processing order when multiple proposals are active.
    /// Higher priority proposals are processed first, with stricter time constraints
    /// and expedited review procedures. Root origin can set proposal priority.
    ///
    /// ## Priority Assignment Rules
    ///
    /// | Priority | Typical Use Cases | Max Queue Size | Review Time |
    /// |----------|------------------|----------------|-------------|
    /// | Low | Community initiatives, minor changes | 50 | 14 days |
    /// | Normal | Standard proposals, most governance | 50 | 7 days |
    /// | High | Economic policy, technical upgrades | 50 | 3 days |
    /// | Critical | Emergency measures, security fixes | 50 | 24 hours |
    ///
    /// ## Queue Management
    ///
    /// - Each priority level can hold up to 50 proposals
    /// - Critical proposals bypass normal voting periods (with proper authority)
    /// - Priority can be escalated by Root or FSC for urgent matters
    /// - Expired low-priority proposals are auto-cancelled if not addressed
    ///
    /// ## Example Usage
    ///
    /// ```rust,ignore
    /// // Set proposal as critical (requires Root origin)
    /// let prioritize = Call::set_proposal_priority {
    ///     proposal_id: 42,
    ///     priority: ProposalPriority::Critical,
    /// };
    /// ```
    #[derive(Encode, Decode, Clone, Copy, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
    pub enum ProposalPriority {
        /// Low priority - Community initiatives and non-urgent changes
        ///
        /// **Characteristics**:
        /// - Extended review period (14 days)
        /// - Simple majority approval
        /// - Can be deprioritized if queue is full
        /// - Auto-cancelled after 30 days if not addressed
        ///
        /// **Numeric Value**: 1
        Low,

        /// Normal priority - Standard governance proposals
        ///
        /// **Characteristics**:
        /// - Standard review period (7 days)
        /// - Normal voting thresholds
        /// - Default priority for most proposals
        /// - Balanced processing order
        ///
        /// **Numeric Value**: 2
        Normal,

        /// High priority - Important economic or technical changes
        ///
        /// **Characteristics**:
        /// - Expedited review (3 days)
        /// - May require expert review
        /// - Higher visibility to voters
        /// - Processed before Normal/Low
        ///
        /// **Numeric Value**: 3
        High,

        /// Critical priority - Emergency measures and security fixes
        ///
        /// **Characteristics**:
        /// - Immediate review (24 hours)
        /// - May bypass normal voting for emergencies
        /// - Requires FSC or Root authority
        /// - Alerts all council members
        ///
        /// **Numeric Value**: 4
        Critical,
    }

    impl ProposalPriority {
        /// Get numeric value for sorting and comparison.
        ///
        /// Higher values indicate more urgent priority. Used for queue sorting
        /// and determining processing order.
        ///
        /// # Returns
        ///
        /// - `1` for Low
        /// - `2` for Normal
        /// - `3` for High
        /// - `4` for Critical
        ///
        /// # Example
        ///
        /// ```rust,ignore
        /// let critical = ProposalPriority::Critical;
        /// assert_eq!(critical.to_value(), 4);
        ///
        /// let normal = ProposalPriority::Normal;
        /// assert!(critical.to_value() > normal.to_value());
        /// ```
        pub fn to_value(&self) -> u8 {
            match self {
                Self::Low => 1,
                Self::Normal => 2,
                Self::High => 3,
                Self::Critical => 4,
            }
        }
    }

    /// Emergency type classification for Jaguar Mode
    ///
    /// Named after Belize's national animal, the Jaguar (Panthera onca),
    /// representing swift, decisive action during national crises.
    #[derive(Encode, Decode, Clone, Copy, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
    pub enum EmergencyType {
        /// Hurricane or tropical storm emergency
        Hurricane,
        /// Public health crisis (epidemic, pandemic)
        HealthCrisis,
        /// Economic crisis or financial emergency
        EconomicCrisis,
        /// Security threat or attack
        SecurityThreat,
        /// Infrastructure failure
        InfrastructureFailure,
        /// Other emergency requiring immediate response
        Other,
    }

    impl EmergencyType {
        /// Convert emergency type to numeric index for event emission
        pub fn to_index(&self) -> u8 {
            match self {
                Self::Hurricane => 0,
                Self::HealthCrisis => 1,
                Self::EconomicCrisis => 2,
                Self::SecurityThreat => 3,
                Self::InfrastructureFailure => 4,
                Self::Other => 5,
            }
        }
    }

    /// Jaguar Mode emergency status
    ///
    /// Tracks active national emergencies with detailed metadata for
    /// crisis response coordination.
    #[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen)]
    pub struct EmergencyStatus<BlockNumber> {
        /// Whether Jaguar Mode is currently active
        pub active: bool,
        /// Type of emergency
        pub emergency_type: EmergencyType,
        /// Human-readable description
        pub description: BoundedVec<u8, ConstU32<256>>,
        /// Block when emergency was declared
        pub declared_at: BlockNumber,
        /// Block when emergency expires (if set)
        pub expires_at: Option<BlockNumber>,
        /// Account that declared the emergency
        pub declared_by: Option<[u8; 32]>, // AccountId as bytes
        /// Whether this emergency is pending veto window (CONS-029)
        pub is_pending: bool,
        /// Block at which the veto window expires (CONS-029)
        pub veto_window_ends_at: Option<BlockNumber>,
    }

    #[allow(clippy::type_complexity)]
    #[pallet::storage]
    #[pallet::getter(fn council_members)]
    /// Current council members
    pub type CouncilMembers<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        T::AccountId,
        CouncilMember<T::AccountId, BlockNumberFor<T>>,
    >;

    #[allow(clippy::type_complexity)]
    #[pallet::storage]
    #[pallet::getter(fn proposals)]
    /// Active and historical proposals
    pub type Proposals<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        u32, // Proposal ID
        Proposal<T::AccountId, BlockNumberFor<T>, <T::Currency as Currency<T::AccountId>>::Balance>,
    >;

    #[pallet::storage]
    #[pallet::getter(fn votes)]
    /// Vote records for proposals.
    ///
    /// **Privacy Note**: Votes are stored in plaintext (voter -> vote).
    /// This is a deliberate design choice for governance accountability — council
    /// votes and proposal votes are public in most democratic systems.
    /// Callers wanting a hidden ballot can instead use the implemented commit-reveal
    /// path (`commit_vote` / `reveal_vote`), which writes here only once the
    /// commitment verifies.
    pub type Votes<T: Config> = StorageDoubleMap<
        _,
        Blake2_128Concat,
        u32, // Proposal ID
        Blake2_128Concat,
        T::AccountId, // Voter
        Vote,
    >;

    #[pallet::storage]
    /// Vote commitments for commit-reveal voting (Phase 3 roadmap).
    ///
    /// When commit-reveal is active for a proposal/referendum:
    /// 1. **Commit phase**: Voter submits `blake2_256(vote_choice || salt)`, stored here
    /// 2. **Reveal phase**: After voting period, voter submits `(vote_choice, salt)`,
    ///    pallet verifies hash match, records in `Votes`/`ReferendumVotes`, deletes commitment
    ///
    /// Written by `commit_vote` and consumed by `reveal_vote`, which verifies the
    /// commitment, records the vote in `Votes`, and removes the entry.
    pub type VoteCommitments<T: Config> = StorageDoubleMap<
        _,
        Blake2_128Concat,
        u32, // Proposal/Referendum ID
        Blake2_128Concat,
        T::AccountId, // Voter
        [u8; 32],     // blake2_256(vote_choice || salt)
        OptionQuery,
    >;

    #[pallet::storage]
    #[pallet::getter(fn community_ranks)]
    /// Community rank scores for voting weight calculation
    pub type CommunityRanks<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        T::AccountId,
        u32, // Community rank score
        ValueQuery,
    >;

    #[pallet::storage]
    #[pallet::getter(fn pouw_contributions)]
    /// PoUW contribution scores for voting weight
    pub type PoUWContributions<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        T::AccountId,
        u32, // PoUW contribution score
        ValueQuery,
    >;

    #[pallet::storage]
    #[pallet::getter(fn next_proposal_id)]
    /// Next available proposal ID
    pub type NextProposalId<T: Config> = StorageValue<_, u32, ValueQuery>;

    #[pallet::storage]
    #[pallet::getter(fn council_term)]
    /// Current council term information
    pub type CouncilTerm<T: Config> = StorageValue<_, u32, ValueQuery>; // Term number

    #[pallet::storage]
    #[pallet::getter(fn emergency_status)]
    /// Jaguar Mode: Emergency governance status for national crises
    /// Named after Belize's swift and powerful national animal
    pub type JaguarMode<T: Config> =
        StorageValue<_, EmergencyStatus<BlockNumberFor<T>>, OptionQuery>;

    #[pallet::storage]
    /// Council members who have vetoed the current pending emergency (CONS-029)
    pub type EmergencyVetoes<T: Config> = CountedStorageMap<
        _,
        Blake2_128Concat,
        T::AccountId,
        BlockNumberFor<T>, // block at which the veto was cast
    >;

    #[pallet::storage]
    #[pallet::getter(fn department_managers)]
    /// Department managers (multisig addresses that control each department)
    pub type DepartmentManagers<T: Config> =
        StorageMap<_, Blake2_128Concat, Department, T::AccountId, OptionQuery>;

    #[pallet::storage]
    #[pallet::getter(fn department_proposal_count)]
    /// Count of proposals submitted per department
    pub type DepartmentProposalCount<T: Config> =
        StorageMap<_, Blake2_128Concat, Department, u32, ValueQuery>;

    #[pallet::storage]
    /// Track which departments have approved cross-department proposals
    pub type CrossDepartmentApprovals<T: Config> = StorageDoubleMap<
        _,
        Blake2_128Concat,
        u32, // Proposal ID
        Blake2_128Concat,
        Department,
        bool,
        ValueQuery,
    >;

    // ===== Phase 4: Foundation Board System Storage =====

    #[pallet::storage]
    /// Board composition tracking by role
    pub type BoardComposition<T: Config> =
        StorageMap<_, Blake2_128Concat, BoardRole, u32, ValueQuery>;

    /// The account that acts as the joint monetary authority.
    ///
    /// Set only after **both** the `FSCRepresentative` seat and the
    /// `CentralBankGovernor` seat have approved the same account — see
    /// [`Call::propose_monetary_authority`] and
    /// [`Call::approve_monetary_authority`]. The runtime's `MonetaryOrigin`
    /// accepts only this account, so `update_reserves` and
    /// `set_minter_authorization` cannot run on one seat's word alone.
    ///
    /// The intended value is a 2-of-2 `pallet_multisig` account whose signatories
    /// are the two seat holders. The runtime cannot verify that from storage —
    /// `pallet_multisig` keeps approvals, not the signatory list, and the account
    /// id is a one-way derivation of `(signatories, threshold)`. The two-seat
    /// approval below is what makes the designation verifiable instead.
    #[pallet::storage]
    pub type MonetaryAuthority<T: Config> = StorageValue<_, T::AccountId, OptionQuery>;

    /// A monetary-authority account awaiting the second seat's approval.
    ///
    /// Holds the proposed account, **which account proposed it**, and which seat
    /// that account holds. The approver must hold the complementary seat, and the
    /// event can then name both signers without re-deriving anything from council
    /// state that may have changed in between.
    #[pallet::storage]
    pub type PendingMonetaryAuthority<T: Config> =
        StorageValue<_, (T::AccountId, T::AccountId, BoardRole), OptionQuery>;

    #[pallet::storage]
    /// Term expiry queue for automatic rotation
    pub type TermExpiryQueue<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        BlockNumberFor<T>,
        BoundedVec<T::AccountId, ConstU32<32>>,
        ValueQuery,
    >;

    #[pallet::storage]
    /// Last block at which an account submitted a proposal (used for cooldown enforcement).
    pub type AccountLastProposal<T: Config> =
        StorageMap<_, Blake2_128Concat, T::AccountId, BlockNumberFor<T>, ValueQuery>;

    #[pallet::storage]
    /// Earliest block at which an approved proposal may be executed (enactment delay).
    /// `None` means the proposal may be executed immediately once approved.
    pub type ProposalEnactmentBlock<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        u32, // proposal_id
        BlockNumberFor<T>,
        OptionQuery,
    >;

    // ===== Phase 2B: Wealth-responsibility storage =====

    #[pallet::storage]
    /// Per-account vote participation counters for the current quarter.
    /// Value is `(proposals_eligible, proposals_voted)`.
    /// Reset every `BLOCKS_PER_QUARTER` blocks in `on_initialize`.
    pub type AccountVoteParticipation<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        T::AccountId,
        (u32, u32), // (eligible, voted)
        ValueQuery,
    >;

    #[pallet::storage]
    /// Effective voting-weight multiplier for each account, expressed as a
    /// percentage (100 = full weight, 50 = half weight).  Large holders who
    /// fail the quarterly participation check are reduced to 50 until next
    /// quarterly reset.
    pub type EffectiveVotingMultiplier<T: Config> =
        StorageMap<_, Blake2_128Concat, T::AccountId, u8, ValueQuery>;

    #[pallet::storage]
    /// Block number of the last quarterly participation check.
    pub type LastParticipationCheckBlock<T: Config> =
        StorageValue<_, BlockNumberFor<T>, ValueQuery>;

    #[pallet::storage]
    /// Delegate election nominees (account -> vote count)
    pub type DelegateNominees<T: Config> =
        StorageMap<_, Blake2_128Concat, T::AccountId, u32, ValueQuery>;

    #[pallet::storage]
    /// Delegate election voters (to prevent double voting)
    pub type DelegateVoters<T: Config> = StorageDoubleMap<
        _,
        Blake2_128Concat,
        BlockNumberFor<T>, // Election ID (block number)
        Blake2_128Concat,
        T::AccountId, // Voter
        T::AccountId, // Nominee they voted for
        OptionQuery,
    >;

    #[pallet::storage]
    /// Current delegate election round
    pub type CurrentElection<T: Config> = StorageValue<_, BlockNumberFor<T>, OptionQuery>;

    /// Conviction bond held per account, and the block it may be released at.
    ///
    /// The bond is monotonic and non-additive: voting on ten proposals at the
    /// same conviction level reserves the bond once, not ten times. Raising the
    /// conviction level tops up the difference and pushes `unlock_at` further
    /// out; it never pulls it in. Released by [`Pallet::unlock_conviction`].
    #[pallet::storage]
    pub type ConvictionLocks<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        T::AccountId,
        (BalanceOf<T>, BlockNumberFor<T>),
        OptionQuery,
    >;

    // ===== PHASE 5: EXECUTION LAYER STORAGE =====

    #[pallet::storage]
    /// Current governance parameter values
    pub type GovernanceParameters<T: Config> =
        StorageMap<_, Blake2_128Concat, GovernanceParameter, u32, ValueQuery>;

    #[pallet::storage]
    /// Department treasury sub-account balances (tracked separately from main treasury)
    pub type DepartmentTreasuryBalances<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        Department,
        <T::Currency as Currency<T::AccountId>>::Balance,
        ValueQuery,
    >;

    #[pallet::storage]
    /// Track which proposals have been executed (prevent double execution)
    pub type ExecutedProposals<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        u32,               // proposal_id
        BlockNumberFor<T>, // executed_at block
        OptionQuery,
    >;

    #[pallet::storage]
    /// Pending runtime upgrade code hash (32 bytes)
    pub type PendingRuntimeUpgrade<T: Config> = StorageValue<
        _,
        [u8; 32], // Runtime code hash (fixed size)
        OptionQuery,
    >;

    /// Dual-house ratification of the pending runtime upgrade hash (H-3 FIX).
    ///
    /// Keyed by code hash → `(technical_house_ratified, governance_house_ratified)`.
    /// A non-root caller may only apply the upgrade once both flags are `true`.
    #[pallet::storage]
    pub type RuntimeUpgradeRatifications<T: Config> =
        StorageMap<_, Blake2_128Concat, [u8; 32], (bool, bool), ValueQuery>;

    // ===== PHASE 6: COUNCIL ELECTION SYSTEM STORAGE =====

    #[pallet::storage]
    /// Active district elections (district -> election info)
    pub type DistrictElections<T: Config> =
        StorageMap<_, Blake2_128Concat, BelizeDistrict, Election<BlockNumberFor<T>>, OptionQuery>;

    #[pallet::storage]
    /// Next election id to mint.
    ///
    /// Unset on a chain that has never used it, in which case the counter is seeded
    /// from the current block — ids minted here therefore stay above any id from
    /// the older `id == start block` scheme. Additive storage: an existing chain
    /// starts empty and needs no migration.
    pub type NextElectionId<T: Config> = StorageValue<_, BlockNumberFor<T>, OptionQuery>;

    #[pallet::storage]
    /// Election candidates (election_id -> candidate account -> candidate info)
    pub type ElectionCandidates<T: Config> = StorageDoubleMap<
        _,
        Blake2_128Concat,
        BlockNumberFor<T>, // Election ID
        Blake2_128Concat,
        T::AccountId, // Candidate account
        ElectionCandidate<T::AccountId, BlockNumberFor<T>>,
        OptionQuery,
    >;

    #[pallet::storage]
    /// Election votes (election_id -> voter -> candidate voted for).
    ///
    /// **Privacy Note**: Election votes are public for democratic accountability.
    /// Commit-reveal voting for elections is roadmapped for Phase 3.
    pub type ElectionVotes<T: Config> = StorageDoubleMap<
        _,
        Blake2_128Concat,
        BlockNumberFor<T>, // Election ID
        Blake2_128Concat,
        T::AccountId, // Voter
        T::AccountId, // Candidate they voted for
        OptionQuery,
    >;

    #[pallet::storage]
    /// District representation tracking (district -> list of council member accounts)
    pub type DistrictRepresentation<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        BelizeDistrict,
        BoundedVec<T::AccountId, ConstU32<5>>, // Max 5 representatives per district
        ValueQuery,
    >;

    // ===== PHASE 7: ADVANCED FEATURES STORAGE =====

    #[pallet::storage]
    /// Vote delegations (delegator -> delegation info)
    pub type VoteDelegations<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        T::AccountId, // Delegator
        VoteDelegation<T::AccountId, BlockNumberFor<T>>,
        OptionQuery,
    >;

    #[pallet::storage]
    /// Reverse delegation lookup (delegate -> list of delegators)
    pub type DelegationReceivers<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        T::AccountId,                            // Delegate
        BoundedVec<T::AccountId, ConstU32<100>>, // Max 100 delegators per delegate
        ValueQuery,
    >;

    #[pallet::storage]
    /// Proposal amendments (proposal_id -> amendment)
    pub type ProposalAmendments<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        u32, // Proposal ID
        ProposalAmendment<BlockNumberFor<T>>,
        OptionQuery,
    >;

    #[pallet::storage]
    /// Proposal priority queue (priority -> list of proposal IDs)
    pub type ProposalQueue<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        ProposalPriority,
        BoundedVec<u32, ConstU32<50>>, // Max 50 proposals per priority level
        ValueQuery,
    >;

    #[pallet::storage]
    /// Governance participation rewards claimed (account, reward_type -> amount)
    /// H-26 fix: per-type tracking so claiming a Vote reward does not block
    /// Proposal or Council claims.
    pub type RewardsClaimed<T: Config> = StorageDoubleMap<
        _,
        Blake2_128Concat,
        T::AccountId,
        Blake2_128Concat,
        u8, // reward_type: 0=Vote, 1=Proposal, 2=Council
        <T::Currency as Currency<T::AccountId>>::Balance,
        ValueQuery,
    >;

    #[pallet::storage]
    /// Total governance rewards distributed
    pub type TotalRewardsDistributed<T: Config> =
        StorageValue<_, <T::Currency as Currency<T::AccountId>>::Balance, ValueQuery>;

    // ===== REFERENDUM SYSTEM STORAGE =====

    #[pallet::storage]
    /// Active and historical referendums (referendum_id -> referendum)
    pub type Referendums<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        u32, // Referendum ID
        Referendum<T::AccountId, BlockNumberFor<T>>,
        OptionQuery,
    >;

    #[pallet::storage]
    /// Next available referendum ID
    pub type NextReferendumId<T: Config> = StorageValue<_, u32, ValueQuery>;

    #[pallet::storage]
    /// Referendum votes (referendum_id -> voter -> option_index).
    ///
    /// **Privacy Note**: Referendum votes are currently public. These are the
    /// highest-priority candidate for commit-reveal privacy since referendum
    /// votes are citizen-level and should not be linkable to individual voters.
    /// Migration to commit-reveal is roadmapped for Phase 3.
    pub type ReferendumVotes<T: Config> = StorageDoubleMap<
        _,
        Blake2_128Concat,
        u32, // Referendum ID
        Blake2_128Concat,
        T::AccountId, // Voter
        u8,           // Option index voted for
        OptionQuery,
    >;

    #[pallet::storage]
    /// Total eligible voters for referendum quorum calculation (cached at referendum creation)
    pub type ReferendumEligibleVoters<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        u32, // Referendum ID
        u32, // Number of eligible voters
        ValueQuery,
    >;

    // ===== TREASURY MANAGEMENT STORAGE =====

    #[pallet::storage]
    /// District budget allocations by district and fiscal year
    pub type DistrictBudgets<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        BelizeDistrict,
        DistrictBudget<BalanceOf<T>, BlockNumberFor<T>>,
    >;

    #[pallet::storage]
    /// Treasury spend proposals requiring multi-sig approval
    pub type TreasurySpendProposals<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        u32, // Proposal ID
        TreasurySpendProposal<T::AccountId, BalanceOf<T>, BlockNumberFor<T>>,
    >;

    #[pallet::storage]
    /// Next available treasury spend proposal ID
    pub type NextTreasuryProposalId<T: Config> = StorageValue<_, u32, ValueQuery>;

    #[pallet::storage]
    /// Total national treasury reserves (separate from district budgets)
    pub type NationalTreasuryReserve<T: Config> = StorageValue<_, BalanceOf<T>, ValueQuery>;

    #[pallet::storage]
    /// S5-4: Rolling treasury spend tracker.
    /// Stores (period_index, cumulative_spent) to enforce MaxTreasurySpendPerPeriod.
    pub type TreasurySpendTracker<T: Config> = StorageValue<_, (u32, BalanceOf<T>), ValueQuery>;

    #[pallet::storage]
    /// AR-8: Per-department on-chain policy store.
    ///
    /// Key: `(Department, policy_key_bytes)`.
    /// Value: `policy_value_bytes` (up to 256 bytes).
    /// Updated by `DepartmentCall::UpdatePolicy` dispatched through governance.
    pub type DepartmentPolicies<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        (Department, BoundedVec<u8, ConstU32<64>>),
        BoundedVec<u8, ConstU32<256>>,
        OptionQuery,
    >;

    // ===== GOVERNANCE-CONTROLLED CHAIN PARAMETERS (Audit P3 §32) =====

    #[pallet::storage]
    /// Runtime-configurable chain parameters, updatable via governance proposal.
    ///
    /// Keys use a short string identifier (e.g. `b"blocks_per_yr"`, `b"max_delegators"`).
    /// Values are u64 to accommodate block counts, percentages, and small amounts.
    ///
    /// ## Intended Usage
    ///
    /// Rather than hardcoding constants like `BLOCKS_PER_YEAR` or
    /// `MAX_DELEGATION_RECEIVERS`, this map allows governance to adjust operational
    /// parameters without a runtime upgrade. Individual pallets can query this map
    /// via a helper or fallback to their compile-time defaults.
    pub type ChainParameters<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        BoundedVec<u8, ConstU32<32>>, // parameter key
        u64,                          // parameter value
        OptionQuery,
    >;

    // ── Phase 6A: Constitutional dual-house ratification state ──────────────────────

    #[pallet::storage]
    #[pallet::getter(fn constitutional_ratification)]
    /// Dual-house ratification state for each Constitutional proposal.
    /// Maps `proposal_id → (technical_house_ratified, governance_house_ratified)`.
    /// Both booleans must be `true` before `execute_proposal` will proceed.
    pub type ConstitutionalRatifications<T: Config> =
        StorageMap<_, Blake2_128Concat, u32, (bool, bool), ValueQuery>;

    // ── Phase 6B: Constitutional parameter locks ────────────────────────────────

    #[pallet::storage]
    #[pallet::getter(fn is_param_locked)]
    /// Set of constitutionally locked parameter keys.
    /// A locked parameter cannot be modified by `update_chain_parameter`;
    /// it must first be unlocked via a dual-house-ratified Constitutional proposal.
    pub type LockedParameters<T: Config> =
        StorageMap<_, Blake2_128Concat, BoundedVec<u8, ConstU32<32>>, bool, ValueQuery>;

    #[pallet::genesis_config]
    pub struct GenesisConfig<T: Config> {
        /// Initial council members
        pub council_members: Vec<(
            T::AccountId,
            u32, // Community rank
            u32, // PoUW contribution
        )>,
        /// Democracy launch period (2 days)
        pub democracy_launch_period: BlockNumberFor<T>,
        /// Democracy voting period (7 days)
        pub democracy_voting_period: BlockNumberFor<T>,
        /// Minimum proposal deposit
        pub democracy_minimum_deposit: <T::Currency as Currency<T::AccountId>>::Balance,
    }

    impl<T: Config> Default for GenesisConfig<T> {
        fn default() -> Self {
            Self {
                council_members: vec![],
                democracy_launch_period: BlockNumberFor::<T>::from(28800u32), // 2 days
                democracy_voting_period: BlockNumberFor::<T>::from(VOTING_PERIOD), // 7 days
                democracy_minimum_deposit: 1000u32.into(),                    // 1000 DALLA
            }
        }
    }

    #[pallet::genesis_build]
    impl<T: Config> BuildGenesisConfig for GenesisConfig<T> {
        fn build(&self) {
            // Genesis seats are handed out along a fixed ladder, in order.
            //
            // `council_members` carries no role field, so each member's role has
            // to be derived. Stamping them all `BoardRole::Founder` — the old
            // behaviour — contradicted `Founder.max_count() == 1`: a three-member
            // genesis produced three Founders. Because genesis also never wrote
            // `BoardComposition`, and `add_board_member` reads that map as the
            // count, a fourth Founder could then be appointed. The invariant held
            // in storage while being false in `CouncilMembers`.
            assert!(
                self.council_members.len() <= GENESIS_SEAT_LADDER.len(),
                "governance genesis: {} council members exceeds the {} seats the genesis ladder provides; extend GENESIS_SEAT_LADDER or seat fewer members",
                self.council_members.len(),
                GENESIS_SEAT_LADDER.len(),
            );

            for (seat, (member, community_rank, pouw_contribution)) in
                self.council_members.iter().enumerate()
            {
                let voting_weight = community_rank + pouw_contribution;

                // Calculate 2-year term (default for genesis members)
                let term_blocks = BlockNumberFor::<T>::from(BLOCKS_PER_YEAR * 2);
                let term_end_zero: u64 = 0;
                let term_blocks_u64: u64 = TryInto::<u64>::try_into(term_blocks).unwrap_or(0);
                let term_end_u64 = term_end_zero.saturating_add(term_blocks_u64);
                // SAFETY: value derived from u32 block number arithmetic in u64; fits in BlockNumberFor<T> (runtime uses u32 block numbers)
                let term_end: BlockNumberFor<T> = term_end_u64.saturated_into();

                // Bounded above by the assert, so `unwrap_or` is only a total-function
                // formality rather than a silent clamp in practice.
                let role = GENESIS_SEAT_LADDER
                    .get(seat)
                    .copied()
                    .unwrap_or(BoardRole::CitizenDelegate);

                let council_member = CouncilMember {
                    account: member.clone(),
                    role,
                    term_end,
                    is_rotating: false,
                    community_rank: *community_rank,
                    pouw_contribution: *pouw_contribution,
                    voting_weight,
                    term_start: Zero::zero(),
                    votes_received: voting_weight, // Initial election assumption
                    proposals_authored: 0,
                    participation_rate: 100, // Start with perfect participation
                    consecutive_terms: 0,
                };

                CouncilMembers::<T>::insert(member, council_member);
                CommunityRanks::<T>::insert(member, *community_rank);
                PoUWContributions::<T>::insert(member, *pouw_contribution);
            }

            // Recompute the per-role counters from the seats actually written.
            // `add_board_member` and `remove_board_member` are the only other
            // writers, so without this the counters described a board with no
            // members while `CouncilMembers` held seats whose roles were capped.
            let mut composition: Vec<(BoardRole, u32)> = Vec::new();
            for (_, member) in CouncilMembers::<T>::iter() {
                match composition
                    .iter()
                    .position(|(role, _)| *role == member.role)
                {
                    Some(index) => {
                        composition[index].1 = composition[index].1.saturating_add(1);
                    }
                    None => composition.push((member.role, 1)),
                }
            }
            for (role, count) in composition {
                BoardComposition::<T>::insert(role, count);
            }

            // Start with term 1
            CouncilTerm::<T>::put(1);

            // ===== PHASE 5: Initialize Governance Parameters =====
            GovernanceParameters::<T>::insert(GovernanceParameter::VotingPeriod, VOTING_PERIOD);
            GovernanceParameters::<T>::insert(GovernanceParameter::LaunchPeriod, 28800u32); // 2 days
            GovernanceParameters::<T>::insert(GovernanceParameter::MinimumDeposit, 1000u32); // 1000 DALLA
            GovernanceParameters::<T>::insert(GovernanceParameter::SupermajorityThreshold, 66u32); // 66%
            GovernanceParameters::<T>::insert(
                GovernanceParameter::CouncilSize,
                MAX_COUNCIL_MEMBERS,
            ); // 12 seats
            GovernanceParameters::<T>::insert(GovernanceParameter::EmergencyTimeout, 86400u32);
            // 1 day
        }
    }

    #[pallet::hooks]
    impl<T: Config> Hooks<BlockNumberFor<T>> for Pallet<T> {
        /// Process automatic council term expiries and quarterly participation audits.
        /// Term expiries: drains up to 10 expired entries per block to bound work.
        /// Participation audit: runs once per quarter (~1,296,000 blocks at 6s/block).
        fn on_initialize(n: BlockNumberFor<T>) -> Weight {
            let mut weight = T::DbWeight::get().reads(2);

            // ── CONS-029: Finalize pending emergencies whose veto window elapsed ──
            if let Some(mut emergency) = JaguarMode::<T>::get() {
                weight = weight.saturating_add(T::DbWeight::get().reads(1));
                if emergency.is_pending {
                    if let Some(veto_end) = emergency.veto_window_ends_at {
                        if n >= veto_end {
                            // Veto window expired — activate the emergency
                            emergency.active = true;
                            emergency.is_pending = false;
                            JaguarMode::<T>::put(emergency);
                            // Clear veto records
                            let _ = EmergencyVetoes::<T>::clear(u32::MAX, None);
                            weight = weight.saturating_add(T::DbWeight::get().writes(2));
                            Self::deposit_event(Event::EmergencyFinalizedAfterVetoWindow);
                        }
                    }
                }
            }

            // ── Phase 2B: Quarterly participation check ───────────────────────
            // Runs once per quarter.  Bounded to MAX_CHECKS_PER_QUARTER accounts so
            // on-block work stays O(1).  Remaining accounts carry over to next quarter.
            let n_u64: u64 = TryInto::<u64>::try_into(n).unwrap_or(0);
            let last_check_u64: u64 =
                TryInto::<u64>::try_into(LastParticipationCheckBlock::<T>::get()).unwrap_or(0);
            const BLOCKS_PER_QUARTER: u64 = 1_296_000;
            if n_u64.saturating_sub(last_check_u64) >= BLOCKS_PER_QUARTER {
                LastParticipationCheckBlock::<T>::put(n);
                weight = weight.saturating_add(T::DbWeight::get().writes(1));

                let threshold = T::LargeHolderStakeThreshold::get();
                let min_rate = T::LargeHolderMinParticipationRate::get() as u32;
                const MAX_CHECKS_PER_QUARTER: usize = 20;

                // Collect first to avoid mutating while iterating.
                let entries: Vec<(T::AccountId, (u32, u32))> =
                    AccountVoteParticipation::<T>::iter()
                        .take(MAX_CHECKS_PER_QUARTER)
                        .collect();

                let checked_count = entries.len() as u32;

                for (account, (eligible, voted)) in entries {
                    // Evaluate only large holders.
                    let balance = T::Currency::free_balance(&account);
                    if balance >= threshold {
                        let participation_rate = voted
                            .saturating_mul(100)
                            .checked_div(eligible.max(1))
                            .unwrap_or(0);
                        let current_multiplier = EffectiveVotingMultiplier::<T>::get(&account);
                        if participation_rate < min_rate {
                            // Apply or maintain penalty at 50%.
                            if current_multiplier != 50 {
                                EffectiveVotingMultiplier::<T>::insert(&account, 50u8);
                                weight = weight.saturating_add(T::DbWeight::get().writes(1));
                                Self::deposit_event(Event::LargeHolderParticipationPenalty {
                                    who: account.clone(),
                                    new_multiplier: 50,
                                });
                            }
                        } else if current_multiplier < 100 {
                            // Good participation this quarter — restore full weight.
                            EffectiveVotingMultiplier::<T>::insert(&account, 100u8);
                            weight = weight.saturating_add(T::DbWeight::get().writes(1));
                        }
                    }
                    // Reset participation counters for next quarter regardless.
                    AccountVoteParticipation::<T>::remove(&account);
                    weight = weight
                        .saturating_add(T::DbWeight::get().reads(2))
                        .saturating_add(T::DbWeight::get().writes(1));
                }

                Self::deposit_event(Event::QuarterlyParticipationReset { checked_count });
            }

            // ── Phase 1: Automatic council term expiries ──────────────────────
            weight = weight.saturating_add(T::DbWeight::get().reads(1));
            let expired = TermExpiryQueue::<T>::take(n);

            if expired.is_empty() {
                return weight;
            }

            const MAX_EXPIRIES_PER_BLOCK: usize = 10;
            let (to_process, overflow): (Vec<_>, Vec<_>) = expired
                .into_iter()
                .enumerate()
                .partition(|(i, _)| *i < MAX_EXPIRIES_PER_BLOCK);

            // Remove expired members
            for (_, account) in &to_process {
                if Self::expire_seat(account) {
                    weight = weight.saturating_add(T::WeightInfo::expire_council_member());
                }
            }

            // Re-queue overflow to the next block
            if !overflow.is_empty() {
                let remaining = overflow.len() as u32;
                let next_block = n.saturating_add(BlockNumberFor::<T>::from(1u32));
                TermExpiryQueue::<T>::mutate(next_block, |queue| {
                    for (_, account) in overflow {
                        let _ = queue.try_push(account);
                    }
                });
                Self::deposit_event(Event::TermExpiryOverflow {
                    block: n,
                    remaining,
                });
                weight = weight.saturating_add(T::DbWeight::get().writes(1));
            }

            weight
        }
    }

    #[pallet::event]
    #[pallet::generate_deposit(pub(super) fn deposit_event)]
    pub enum Event<T: Config> {
        /// New proposal submitted
        ProposalSubmitted {
            proposal_id: u32,
            proposer: T::AccountId,
            proposal_type_index: u8, // Index into ProposalType enum
            threshold_index: u8,     // Index into VotingThreshold enum
        },
        /// Vote cast on proposal.
        ///
        /// **Privacy Note**: Vote choice and voter identity are public. This enables
        /// accountability for governance votes. Also emitted by `reveal_vote` once a
        /// committed vote verifies — see `VoteCommitted` and `VoteCommitments`.
        VoteCast {
            proposal_id: u32,
            voter: T::AccountId,
            vote_index: u8, // Index into VoteChoice enum
            weight: u32,
        },
        /// Proposal approved
        ProposalApproved {
            proposal_id: u32,
            ayes: u32, // Simplified tally
            nays: u32,
            abstentions: u32,
        },
        /// Proposal rejected
        ProposalRejected {
            proposal_id: u32,
            ayes: u32, // Simplified tally
            nays: u32,
            abstentions: u32,
        },
        // CouncilMemberElected, CouncilMemberRemoved, EmergencyTypeActivated
        // removed (E-7): orphaned events, never emitted via deposit_event.
        /// Community rank updated
        CommunityRankUpdated {
            account: T::AccountId,
            old_rank: u32,
            new_rank: u32,
        },
        /// PoUW contribution updated
        PoUWContributionUpdated {
            account: T::AccountId,
            old_contribution: u32,
            new_contribution: u32,
        },
        /// Council override executed
        CouncilOverrideExecuted {
            proposal_id: u32,
            override_reason: Vec<u8>,
        },
        /// Department manager set
        DepartmentManagerSet {
            department_index: u8,
            manager: T::AccountId,
        },
        /// Department proposal submitted
        DepartmentProposalSubmitted {
            proposal_id: u32,
            department_index: u8,
            proposer: T::AccountId,
        },
        /// Cross-department approval granted
        CrossDepartmentApproved {
            proposal_id: u32,
            department_index: u8,
            approver: T::AccountId,
        },
        // Phase 4: Foundation Board System Events
        /// Board member added with role
        BoardMemberAdded {
            member: T::AccountId,
            role_index: u8,
            term_end: BlockNumberFor<T>,
        },
        /// Board member removed
        BoardMemberRemoved {
            member: T::AccountId,
            role_index: u8,
            reason: BoundedVec<u8, ConstU32<128>>,
        },
        // TermExpired, DelegateElectionStarted removed (E-7): orphaned, never emitted.
        /// Citizen nominated for delegate position
        DelegateNominated {
            nominee: T::AccountId,
            nominator: T::AccountId,
        },
        /// Vote cast for delegate candidate
        DelegateVoteCast {
            voter: T::AccountId,
            nominee: T::AccountId,
            weight: u32,
        },
        // DelegateElectionCompleted removed (E-7): orphaned, never emitted.

        // ===== PHASE 5: EXECUTION LAYER EVENTS =====
        /// Proposal has been executed
        ProposalExecuted {
            proposal_id: u32,
            executor: T::AccountId,
            action_type: u8, // Index of ProposalAction variant
        },
        /// Runtime upgrade executed (governance approved — hash stored on-chain)
        RuntimeUpgradeExecuted {
            proposal_id: u32,
            code_hash: [u8; 32],
        },
        /// Voter committed a blinded vote hash for commit-reveal voting (AR-13)
        VoteCommitted {
            proposal_id: u32,
            voter: T::AccountId,
        },
        /// Voter revealed their committed vote; tally updated (AR-13)
        VoteRevealed {
            proposal_id: u32,
            voter: T::AccountId,
            /// 0 = Aye, 1 = Nay, 2 = Abstain
            vote_index: u8,
            weight: u32,
        },
        /// Governance-approved runtime upgrade code was verified and applied (AR-14)
        RuntimeUpgradeApplied { code_hash: [u8; 32] },
        /// A governance house ratified the pending runtime upgrade hash (H-3)
        RuntimeUpgradeRatified {
            who: T::AccountId,
            code_hash: [u8; 32],
            /// `true` when the caller is a member of the technical house.
            technical: bool,
            /// `true` when the caller is a member of the governance house.
            governance: bool,
        },
        /// Governance parameter changed
        ParameterChanged {
            parameter_index: u8, // Index of GovernanceParameter variant
            old_value: u32,
            new_value: u32,
        },
        /// Department action executed
        DepartmentActionExecuted {
            proposal_id: u32,
            department_index: u8, // Index of Department variant
        },
        /// Emergency action executed
        EmergencyActionExecuted {
            proposal_id: u32,
            action_type_index: u8, // Index of EmergencyActionType variant
        },
        /// Funds allocated to department treasury
        DepartmentFundsAllocated {
            department_index: u8, // Index of Department variant
            amount: BalanceOf<T>,
            from_proposal: u32,
        },

        // ===== PHASE 6: COUNCIL ELECTION SYSTEM EVENTS =====
        /// District election started
        DistrictElectionStarted {
            election_id: BlockNumberFor<T>,
            district_index: u8, // Index of BelizeDistrict (0-5)
            seats: u32,
            registration_end: BlockNumberFor<T>,
            voting_end: BlockNumberFor<T>,
        },
        /// Candidate registered for district election
        CandidateRegistered {
            election_id: BlockNumberFor<T>,
            candidate: T::AccountId,
            district_index: u8, // Index of BelizeDistrict (0-5)
        },
        /// Vote cast in district election
        ElectionVoteCast {
            election_id: BlockNumberFor<T>,
            voter: T::AccountId,
            candidate: T::AccountId,
            district_index: u8, // Index of BelizeDistrict (0-5)
        },
        /// District election finalized
        DistrictElectionFinalized {
            election_id: BlockNumberFor<T>,
            district_index: u8, // Index of BelizeDistrict (0-5)
            winners: BoundedVec<T::AccountId, ConstU32<5>>,
            total_votes: u32,
        },
        /// Council member elected from district
        CouncilMemberElectedFromDistrict {
            account: T::AccountId,
            district_index: u8, // Index of BelizeDistrict (0-5)
            votes_received: u32,
            term_end: BlockNumberFor<T>,
        },

        // ===== PHASE 7: ADVANCED FEATURES EVENTS =====
        /// Vote delegation created
        VoteDelegationCreated {
            delegator: T::AccountId,
            delegate: T::AccountId,
            expires_at: Option<BlockNumberFor<T>>,
        },
        /// Vote delegation revoked
        VoteDelegationRevoked {
            delegator: T::AccountId,
            delegate: T::AccountId,
        },
        /// Proposal amendment submitted
        ProposalAmendmentSubmitted {
            proposal_id: u32,
            proposer: T::AccountId,
        },
        // ProposalAmendmentApplied removed (E-7): orphaned, never emitted.
        /// Governance participation reward claimed
        RewardClaimed {
            account: T::AccountId,
            reward_type: u8, // 0=Vote, 1=Proposal, 2=Council
            amount: BalanceOf<T>,
        },
        /// Proposal added to priority queue
        ProposalQueuedWithPriority {
            proposal_id: u32,
            priority_index: u8, // 1=Low, 2=Normal, 3=High, 4=Critical
        },

        // ===== JAGUAR MODE: EMERGENCY GOVERNANCE EVENTS =====

        // JaguarModeActivated removed (E-7): orphaned, never emitted.
        /// 🐆 Jaguar Mode deactivated - Emergency ended
        JaguarModeDeactivated,
        /// 🐆 Emergency declaration pending — veto window open (CONS-029)
        EmergencyPendingActivation {
            emergency_type_index: u8,
            description: BoundedVec<u8, ConstU32<256>>,
            veto_window_ends_at: BlockNumberFor<T>,
        },
        /// 🐆 Council member vetoed a pending emergency (CONS-029)
        EmergencyVetoed {
            who: T::AccountId,
            vetoes_so_far: u32,
        },
        /// 🐆 Pending emergency finalized after veto window elapsed (CONS-029)
        EmergencyFinalizedAfterVetoWindow,

        // ===== REFERENDUM SYSTEM EVENTS =====
        /// Referendum created
        /// district_index: Optional (0=Belize, 1=Cayo, 2=Corozal, 3=OrangeWalk, 4=StannCreek, 5=Toledo)
        ReferendumCreated {
            referendum_id: u32,
            creator: T::AccountId,
            title: BoundedVec<u8, ConstU32<256>>,
            quorum_percentage: u8,
            district_index: Option<u8>,
        },
        /// Vote cast on referendum
        ReferendumVoteCast {
            referendum_id: u32,
            voter: T::AccountId,
            option_index: u8,
            weight: u32,
        },
        /// Referendum passed (quorum met, executed)
        ReferendumPassed {
            referendum_id: u32,
            winning_option_index: u8,
            total_votes: u32,
            participation_percentage: u8,
        },
        /// Referendum failed (quorum not met)
        ReferendumFailed {
            referendum_id: u32,
            total_votes: u32,
            participation_percentage: u8,
            required_quorum: u8,
        },
        // ReferendumCancelled removed (E-7): orphaned, never emitted.

        // ===== TREASURY MANAGEMENT EVENTS =====
        /// District budget allocated for fiscal year
        /// district_index: 0=Belize, 1=Cayo, 2=Corozal, 3=OrangeWalk, 4=StannCreek, 5=Toledo
        DistrictBudgetAllocated {
            district_index: u8,
            amount: BalanceOf<T>,
            fiscal_year_start: BlockNumberFor<T>,
            fiscal_year_end: BlockNumberFor<T>,
        },
        /// Treasury spend proposal created
        TreasurySpendProposed {
            proposal_id: u32,
            proposer: T::AccountId,
            recipient: T::AccountId,
            amount: BalanceOf<T>,
            threshold: u8,
        },
        /// Treasury spend proposal approved by signatory
        TreasurySpendApproved {
            proposal_id: u32,
            approver: T::AccountId,
            approvals_count: u8,
            threshold: u8,
        },
        /// Treasury spend proposal executed (funds transferred)
        TreasurySpendExecuted {
            proposal_id: u32,
            recipient: T::AccountId,
            amount: BalanceOf<T>,
            district_index: Option<u8>,
        },
        /// Budget transferred between districts
        DistrictBudgetTransferred {
            from_district_index: u8,
            to_district_index: u8,
            amount: BalanceOf<T>,
            reason: BoundedVec<u8, ConstU32<256>>,
        },
        /// District budget spending recorded
        DistrictBudgetSpent {
            district_index: u8,
            proposal_id: u32,
            amount: BalanceOf<T>,
            remaining: BalanceOf<T>,
        },

        // Emergency Governance Events
        /// Emergency proposal executed via fast-track
        EmergencyProposalExecuted {
            proposal_id: u32,
            emergency_type_index: u8,
            approval_percentage: u32,
        },
        /// Referendum fast-tracked during emergency
        ReferendumFastTracked {
            referendum_id: u32,
            original_deadline: BlockNumberFor<T>,
            new_deadline: BlockNumberFor<T>,
            emergency_type_index: u8,
        },
        /// Proposal result overridden during emergency
        ProposalEmergencyOverride {
            proposal_id: u32,
            executed: bool,
            overridden_by: [u8; 32],
            justification: BoundedVec<u8, ConstU32<512>>,
        },
        /// A governance-controlled chain parameter was updated
        ChainParameterUpdated {
            key: BoundedVec<u8, ConstU32<32>>,
            old_value: Option<u64>,
            new_value: u64,
        },

        // ===== PHASE 1: ETHICAL SAFEGUARDS EVENTS =====
        /// A council member's term expired and they were automatically removed.
        CouncilTermAutoExpired { account: T::AccountId },
        /// More than 10 terms expired in one block; remainder re-queued to next block.
        TermExpiryOverflow {
            block: BlockNumberFor<T>,
            remaining: u32,
        },
        /// An approved proposal has been queued for enactment at a future block.
        ProposalEnqueued {
            proposal_id: u32,
            execute_at: BlockNumberFor<T>,
        },
        // ProposalCooldownBlocked removed (E-7): orphaned, never emitted.
        /// A large holder failed the quarterly participation check and had their
        /// effective voting multiplier reduced.
        LargeHolderParticipationPenalty {
            who: T::AccountId,
            new_multiplier: u8,
        },
        /// Quarterly participation check completed.  `checked_count` is the number
        /// of large-holder accounts that were evaluated.
        QuarterlyParticipationReset { checked_count: u32 },

        // ── Phase 4C: Exit right event ────────────────────────────────────────
        /// Account generated a chain-signed exit proof of their on-chain state.
        /// The `proof_hash` is `blake2_256(account ++ free_balance ++ current_block)`.
        /// The proof can be independently verified off-chain to demonstrate
        /// the account's state at the moment of exit.
        ExitProofGenerated {
            account: T::AccountId,
            proof_hash: [u8; 32],
            valid_until: BlockNumberFor<T>,
        },

        // ===== PHASE 6A: CONSTITUTIONAL DUAL-HOUSE RATIFICATION EVENTS =====
        /// A house member cast a ratification vote for a Constitutional proposal.
        /// `house`: 0 = TechnicalCouncil, 1 = GovernanceCouncil.
        ConstitutionalRatificationCast {
            proposal_id: u32,
            ratifier: T::AccountId,
            house: u8,
            technical_approved: bool,
            governance_approved: bool,
        },

        /// Both houses have ratified; the Constitutional proposal is now executable.
        ConstitutionalRatificationComplete { proposal_id: u32 },

        // ===== PHASE 6B: CONSTITUTIONAL PARAMETER LOCK EVENTS =====
        /// A chain parameter was constitutionally locked.
        ParameterLocked { key: BoundedVec<u8, ConstU32<32>> },

        /// A constitutional lock on a chain parameter was lifted.
        ParameterUnlocked { key: BoundedVec<u8, ConstU32<32>> },

        // ===== CONVICTION LOCKS =====
        /// A conviction bond was reserved or topped up.
        ConvictionBondReserved {
            who: T::AccountId,
            conviction: u8,
            total_bond: BalanceOf<T>,
            unlock_at: BlockNumberFor<T>,
        },

        /// A conviction bond was released.
        ConvictionBondReleased {
            who: T::AccountId,
            amount: BalanceOf<T>,
        },

        /// One seat proposed a monetary-authority account; it now needs the
        /// other seat's approval.
        MonetaryAuthorityProposed {
            proposed: T::AccountId,
            proposer: T::AccountId,
            proposer_role: BoardRole,
        },

        /// Both seats approved, so the proposal is now the live authority.
        MonetaryAuthoritySet {
            authority: T::AccountId,
            fsc: T::AccountId,
            central_bank: T::AccountId,
        },

        /// The proposer attached the execution action to a proposal.
        ProposalActionSet {
            proposal_id: u32,
            proposer: T::AccountId,
        },
    }

    #[pallet::error]
    pub enum Error<T> {
        /// Proposal not found
        ProposalNotFound,
        /// Not a council member
        NotCouncilMember,
        /// Not compliant (KYC/AML verification required)
        NotCompliant,
        /// Too many approvals
        TooManyApprovals,
        /// Too many proposals funded
        TooManyProposals,
        /// Voting period has ended
        VotingPeriodEnded,
        /// Voting period not started
        VotingPeriodNotStarted,
        /// Already voted on this proposal
        AlreadyVoted,
        /// Insufficient deposit for proposal
        InsufficientDeposit,
        /// Invalid voting threshold
        InvalidThreshold,
        /// Council size limits exceeded
        CouncilSizeLimits,
        /// Insufficient voting weight
        InsufficientVotingWeight,
        /// Emergency mode restrictions
        EmergencyTypeRestrictions,
        /// Unauthorized operation
        Unauthorized,
        /// Invalid proposal type
        InvalidProposalType,
        /// Insufficient compliance/KYC level for governance participation
        InsufficientCompliance,
        /// Account is restricted by compliance
        RestrictedAccount,
        /// Not a department manager
        NotDepartmentManager,
        /// Department not found or not initialized
        DepartmentNotFound,
        /// Cross-department approval not required for this proposal
        CrossApprovalNotRequired,
        /// Department already approved this proposal
        DepartmentAlreadyApproved,
        /// Invalid department index
        InvalidDepartment,
        /// Too many cross-department approvals
        TooManyCrossApprovals,
        // Phase 4: Foundation Board System Errors
        /// Board role limit exceeded
        BoardRoleLimitExceeded,
        /// Invalid board role
        InvalidBoardRole,
        /// Member term has not expired
        TermNotExpired,
        /// Member not found in board
        MemberNotFound,
        /// Delegate election not active
        NoActiveElection,
        /// Already voted in current election
        AlreadyVotedInElection,
        /// Nominee not found
        NomineeNotFound,
        /// Term duration invalid (must be 1-2 years)
        InvalidTermDuration,

        // ===== PHASE 5: EXECUTION LAYER ERRORS =====
        /// Proposal not approved yet
        ProposalNotApproved,
        /// Proposal already executed
        AlreadyExecuted,
        /// No executable action defined for this proposal
        NoActionDefined,
        /// Insufficient treasury balance
        InsufficientTreasuryBalance,
        /// Treasury spend cap exceeded for this period (S5-4)
        TreasurySpendCapExceeded,
        /// Runtime upgrade code too large
        RuntimeCodeTooLarge,
        /// Invalid governance parameter value
        InvalidParameterValue,
        /// Department action execution failed
        DepartmentActionFailed,
        /// Emergency action not allowed
        EmergencyActionNotAllowed,
        /// Insufficient department treasury balance
        InsufficientDepartmentBalance,
        /// Invalid action type for this proposal
        InvalidActionType,

        // ===== PHASE 6: COUNCIL ELECTION SYSTEM ERRORS =====
        /// Election not found for this district
        ElectionNotFound,
        /// Election is not in registration phase
        NotInRegistrationPhase,
        /// Election is not in voting phase
        NotInVotingPhase,
        /// Candidate already registered for this election
        CandidateAlreadyRegistered,
        /// Maximum candidate count reached for this election
        TooManyCandidates,
        /// Already voted in this election
        AlreadyVotedInDistrictElection,
        /// Candidate not found in election
        CandidateNotFound,
        /// Election already active for this district
        ElectionAlreadyActive,
        /// Cannot finalize election yet (voting period not ended)
        VotingPeriodNotEnded,
        /// Election already finalized
        ElectionAlreadyFinalized,
        /// Invalid district
        InvalidDistrict,
        /// District required for DistrictLocal proposals
        DistrictRequired,
        /// Not a resident of the specified district
        NotDistrictResident,
        /// Platform statement too long
        PlatformTooLong,
        /// Not enough candidates to fill seats
        InsufficientCandidates,

        // ===== PHASE 7: ADVANCED FEATURES ERRORS =====
        /// Cannot delegate to self
        CannotDelegateToSelf,
        /// Delegation already exists
        DelegationAlreadyExists,
        /// No active delegation found
        NoDelegationFound,
        /// Delegate has too many delegators
        TooManyDelegators,
        /// Not the proposal author
        NotProposalAuthor,
        /// Amendment already exists
        AmendmentAlreadyExists,
        /// Amendment not found
        AmendmentNotFound,
        /// G-8 FIX: No amendment fields provided
        NoAmendmentProvided,
        /// Cannot amend after voting started
        CannotAmendAfterVoting,
        /// Reward already claimed
        RewardAlreadyClaimed,
        /// No reward available
        NoRewardAvailable,
        /// Insufficient treasury for rewards
        InsufficientTreasuryForRewards,
        /// Priority queue full
        PriorityQueueFull,
        /// Invalid priority level
        InvalidPriority,

        // ===== JAGUAR MODE: EMERGENCY GOVERNANCE ERRORS =====
        /// Emergency already active - cannot declare new emergency
        EmergencyAlreadyActive,
        /// No active emergency - cannot end emergency
        NoActiveEmergency,
        /// Emergency description too long (max 256 bytes)
        DescriptionTooLong,

        // ===== REFERENDUM SYSTEM ERRORS =====
        /// Referendum not found
        ReferendumNotFound,
        /// Referendum voting period has ended
        ReferendumVotingEnded,
        /// Referendum voting period not started yet
        ReferendumVotingNotStarted,
        /// Already voted on this referendum
        AlreadyVotedOnReferendum,
        /// Too many options for referendum (max 10)
        TooManyOptions,
        /// No options provided for referendum
        NoOptionsProvided,
        /// Invalid quorum percentage (must be 1-100)
        InvalidQuorum,
        /// Referendum title too long (max 256 bytes)
        ReferendumTitleTooLong,
        /// Referendum description too long (max 1024 bytes)
        ReferendumDescriptionTooLong,
        /// Invalid option index
        InvalidOptionIndex,
        /// Referendum not finalized yet
        ReferendumNotFinalized,
        /// Referendum already finalized
        ReferendumAlreadyFinalized,

        // ===== TREASURY MANAGEMENT ERRORS =====
        /// District budget not found
        DistrictBudgetNotFound,
        /// District budget already exists for fiscal year
        DistrictBudgetAlreadyExists,
        /// Insufficient district budget for spending
        InsufficientDistrictBudget,
        /// Treasury spend proposal not found
        TreasuryProposalNotFound,
        /// Treasury spend proposal already executed
        TreasuryProposalAlreadyExecuted,
        /// Treasury spend proposal expired
        TreasuryProposalExpired,
        /// Already approved this treasury proposal
        AlreadyApprovedTreasuryProposal,
        /// Insufficient approvals to execute treasury proposal
        InsufficientTreasuryApprovals,
        /// Treasury description too long (max 512 bytes)
        TreasuryDescriptionTooLong,
        /// Invalid fiscal year period (must be > 0 blocks)
        InvalidFiscalYearPeriod,
        /// Insufficient national treasury reserves
        InsufficientNationalTreasury,
        /// Transfer amount exceeds source district budget
        TransferExceedsSourceBudget,

        // Emergency Governance Errors
        /// JaguarMode not currently active
        NotInEmergencyMode,
        /// Proposal does not have emergency priority
        NotEmergencyProposal,
        /// Emergency proposal voting period has expired
        EmergencyProposalExpired,
        /// Super-majority (66%+) not achieved for emergency action
        InsufficientSuperMajority,
        /// Veto window has not yet expired (CONS-029)
        VetoWindowNotExpired,
        /// Emergency is still in pending veto phase (CONS-029)
        EmergencyStillPending,
        /// Council member already vetoed this pending emergency (CONS-029)
        AlreadyVetoed,
        /// No pending emergency to veto (CONS-029)
        NoPendingEmergency,

        // Chain Parameter Errors
        /// Parameter key too long (max 32 bytes)
        ParameterKeyTooLong,

        // Commit-Reveal Voting Errors (AR-13)
        /// A commitment for this proposal has already been submitted by the caller.
        VoteAlreadyCommitted,
        /// The revealed vote+salt does not match the stored commitment hash.
        CommitmentHashMismatch,
        /// No commitment found — caller must commit before revealing.
        NoCommitmentFound,
        /// This account already revealed its vote (and it was recorded in `Votes`).
        VoteAlreadyRevealedViaCommit,

        // Runtime Upgrade Errors (AR-14)
        /// No pending runtime upgrade has been approved via governance.
        RuntimeUpgradeNotPending,
        /// Submitted code hash does not match governance-approved hash.
        RuntimeCodeHashMismatch,
        /// Both governance houses must ratify the pending hash before a
        /// non-root origin may apply the upgrade (H-3).
        RuntimeUpgradeNotRatified,
        // Department Action Errors (AR-8)
        /// `call_data` bytes could not be SCALE-decoded as a valid `DepartmentCall`.
        InvalidCallData,

        // ===== PHASE 1: ETHICAL SAFEGUARDS ERRORS =====
        /// Account must wait `ProposalCooldown` blocks before submitting another proposal.
        ProposalCooldownActive,
        /// An approved proposal cannot be executed before its enactment delay has elapsed.
        EnactmentDelayNotPassed,
        /// Council member has reached the maximum number of consecutive terms.
        ConsecutiveTermLimitReached,

        // ===== PHASE 5A: BEHAVIOR FLAG CIRCUIT BREAKER ERRORS =====
        /// Account is in a behavior-flag cooldown period and may not submit proposals or vote.
        /// The cooldown was triggered by oracle consensus detecting an anti-social pattern
        /// (compulsive activity, reward-loop exploitation, or bot-like behavior).
        BehaviorCooldownActive,

        // ===== PHASE 6A: CONSTITUTIONAL DUAL-HOUSE RATIFICATION ERRORS =====
        /// Constitutional proposal requires dual-house ratification before it can be executed.
        /// Call `ratify_constitutional_proposal` from each house (Technical + Governance).
        ConstitutionalRatificationRequired,
        /// Caller is not a member of either governance house and cannot ratify.
        NotHouseMember,
        /// This governance house has already cast a ratification for this proposal.
        AlreadyRatifiedByHouse,
        /// Ratification is only applicable to Constitutional proposals.
        NotConstitutionalProposal,
        /// Proposal must reach Approved status before dual-house ratification can begin.
        ProposalNotYetApproved,

        // ===== PHASE 6B: CONSTITUTIONAL PARAMETER LOCK ERRORS =====
        /// This chain parameter has been constitutionally locked and cannot be updated.
        /// Unlock it via a dual-house-ratified Constitutional proposal first.
        ParameterConstitutionallyLocked,
        /// Parameter key is already locked; no-op lock rejected.
        ParameterAlreadyLocked,
        /// Parameter key is not currently locked; no-op unlock rejected.
        ParameterNotLocked,

        // ===== CONVICTION LOCKS =====
        /// Conviction level is above `MAX_CONVICTION`.
        InvalidConviction,
        /// The conviction bond is still locked; it cannot be released yet.
        ConvictionStillLocked,
        /// Account has no conviction bond to release.
        NoConvictionLock,

        // ===== EMERGENCY DECLARATION =====
        /// Emergency type index is outside the documented range (0-5).
        ///
        /// Previously any index >= 5 was silently stored as `EmergencyType::Other`,
        /// so a mistyped declaration became a different emergency than the caller
        /// asked for — and `Other` is the one type with no documented meaning.
        InvalidEmergencyType,

        // ===== MONETARY AUTHORITY CO-SIGNATURE =====
        /// The caller does not hold one of the two monetary seats.
        ///
        /// Monetary authority is held jointly by `FSCRepresentative` and
        /// `CentralBankGovernor`; no other role may propose, approve, or clear it.
        NotAMonetarySeat,

        /// The approving account holds the same seat that proposed.
        ///
        /// This is the whole point of the two-call design: a single seat approving
        /// its own proposal is exactly the control that is missing, so it is
        /// rejected rather than tolerated.
        MustBeComplementarySeat,

        /// No proposal is outstanding for the caller to approve.
        NoPendingMonetaryAuthority,

        /// The approval names a different account than the pending proposal.
        ///
        /// Silently treating these as the same would let the second seat redirect
        /// the authority to an account the first seat never agreed to.
        MonetaryAuthorityMismatch,

        // ===== FINALIZATION QUORUM / REVEAL WINDOW =====
        /// Unrevealed commit-reveal commitments still exist; wait for the reveal
        /// window (`voting_end + VotingPeriod`) before finalizing.
        RevealWindowNotElapsed,
        /// Proposal has already been finalized (or is otherwise outside the
        /// Pending/Voting state) and cannot be finalized again.
        ProposalAlreadyFinalized,

        /// The proposal already has an execution action and cannot be given another.
        ///
        /// Only an unset action can be filled in; a different action means a new
        /// proposal, not an edit.
        ProposalActionAlreadySet,
    }

    #[pallet::call]
    impl<T: Config> Pallet<T> {
        /// Submit a new governance proposal to the council.
        ///
        /// Creates a new proposal that will enter a voting period after the launch delay.
        /// Requires a minimum deposit that is refunded if the proposal passes and slashed
        /// if it fails to meet quorum.
        ///
        /// ## Complexity
        /// - **Reads**: 3 (Account balance, compliance status, next proposal ID)
        /// - **Writes**: 2 (Reserve deposit, store proposal)
        /// - **Weight**: `T::WeightInfo::submit_proposal()`
        ///
        /// ## Parameters
        ///
        /// - `origin`: Signed origin of the proposal author (requires Contributor tier or higher)
        /// - `title`: Proposal title (max 256 bytes, UTF-8 recommended)
        /// - `description`: Detailed proposal description (max 1024 bytes)
        /// - `proposal_type_index`: Type index (0=Constitutional, 1=Economic, 2=Council,
        ///   3=Technical, 4=Emergency, 5=International, 6=Community)
        /// - `threshold_index`: Voting threshold (0=SimpleMajority 51%, 1=Supermajority 66%,
        ///   2=Unanimous 100%)
        /// - `is_emergency`: If true, reduces launch period to 1 hour and voting to 3 hours
        ///
        /// ## Emits
        ///
        /// - `ProposalSubmitted`: When proposal is successfully created with proposal_id
        ///
        /// ## Errors
        ///
        /// - `InsufficientCompliance`: Proposer lacks required KYC verification
        /// - `InsufficientBalance`: Cannot reserve required deposit
        /// - `InvalidProposalType`: Invalid type or threshold index
        /// - `InvalidProposalData`: Title or description exceeds size limits
        ///
        /// ## Example
        ///
        /// ```rust,ignore
        /// // Submit a treasury spending proposal
        /// let result = Governance::submit_proposal(
        ///     Origin::signed(alice),
        ///     b"Road Repair Budget".to_vec(),
        ///     b"Allocate 50,000 DALLA for Cayo district road maintenance".to_vec(),
        ///     1, // Economic proposal
        ///     0, // Simple majority
        ///     false, // Not emergency
        /// );
        /// ```
        #[pallet::call_index(0)]
        #[pallet::weight(T::WeightInfo::submit_proposal())]
        pub fn submit_proposal(
            origin: OriginFor<T>,
            title: Vec<u8>,
            description: Vec<u8>,
            proposal_type_index: u8,
            threshold_index: u8,
            is_emergency: bool,
            district_index: Option<u8>,
        ) -> DispatchResult {
            let who = ensure_signed(origin)?;

            // Check compliance/KYC requirements
            ensure!(
                T::ComplianceProvider::can_participate_in_governance(&who),
                Error::<T>::InsufficientCompliance
            );

            // Phase 5A: Reject if account is in behavior-flag cooldown
            ensure!(
                !T::BehaviorFlags::has_active_flag(&who),
                Error::<T>::BehaviorCooldownActive
            );

            // Enforce proposal cooldown — emergency proposals bypass the wait.
            // Skip if account has never submitted (no entry in storage).
            if !is_emergency && AccountLastProposal::<T>::contains_key(&who) {
                let now = frame_system::Pallet::<T>::block_number();
                let last = AccountLastProposal::<T>::get(&who);
                let elapsed = now.saturating_sub(last);
                ensure!(
                    elapsed >= T::ProposalCooldown::get(),
                    Error::<T>::ProposalCooldownActive
                );
            }

            // Convert indices to enums with validation
            let proposal_type = match proposal_type_index {
                0 => ProposalType::Constitutional,
                1 => ProposalType::Economic,
                2 => ProposalType::Council,
                3 => ProposalType::Technical,
                4 => ProposalType::Emergency,
                5 => ProposalType::International,
                6 => ProposalType::Community,
                7 => ProposalType::DistrictLocal,
                8 => ProposalType::WellbeingFunding,
                _ => return Err(Error::<T>::InvalidProposalType.into()),
            };

            let threshold = match threshold_index {
                0 => VotingThreshold::SimpleMajority,
                1 => VotingThreshold::Supermajority,
                2 => VotingThreshold::Unanimous,
                _ => return Err(Error::<T>::InvalidThreshold.into()),
            };

            // Convert and validate district for DistrictLocal proposals
            let district = if let Some(idx) = district_index {
                ensure!(idx < 6, Error::<T>::InvalidDistrict);
                let dist = match idx {
                    0 => BelizeDistrict::Belize,
                    1 => BelizeDistrict::Cayo,
                    2 => BelizeDistrict::Corozal,
                    3 => BelizeDistrict::OrangeWalk,
                    4 => BelizeDistrict::StannCreek,
                    5 => BelizeDistrict::Toledo,
                    _ => return Err(Error::<T>::InvalidDistrict.into()),
                };

                // DistrictLocal proposals MUST specify a district
                if proposal_type == ProposalType::DistrictLocal {
                    Some(dist)
                } else {
                    // Optional district tag for non-DistrictLocal proposals
                    Some(dist)
                }
            } else {
                // DistrictLocal proposals MUST have a district
                if proposal_type == ProposalType::DistrictLocal {
                    return Err(Error::<T>::DistrictRequired.into());
                }
                None
            };

            let deposit = T::MinimumDeposit::get();

            // Reserve deposit
            T::Currency::reserve(&who, deposit)?;

            let current_block = frame_system::Pallet::<T>::block_number();
            let launch_period = if is_emergency {
                BlockNumberFor::<T>::from(3600u32) // 1 hour for emergency
            } else {
                T::LaunchPeriod::get()
            };

            let current_u64: u64 = TryInto::<u64>::try_into(current_block).unwrap_or(0);
            let launch_u64: u64 = TryInto::<u64>::try_into(launch_period).unwrap_or(0);
            let voting_start_u64 = current_u64.saturating_add(launch_u64);
            // SAFETY: value derived from u32 block number arithmetic in u64; fits in BlockNumberFor<T> (runtime uses u32 block numbers)
            let voting_start: BlockNumberFor<T> = voting_start_u64.saturated_into();
            let voting_period = if is_emergency {
                BlockNumberFor::<T>::from(21600u32) // 3 hours for emergency
            } else {
                T::VotingPeriod::get()
            };
            let voting_start_u64_2: u64 = TryInto::<u64>::try_into(voting_start).unwrap_or(0);
            let voting_period_u64: u64 = TryInto::<u64>::try_into(voting_period).unwrap_or(0);
            let voting_end_u64 = voting_start_u64_2.saturating_add(voting_period_u64);
            // SAFETY: value derived from u32 block number arithmetic in u64; fits in BlockNumberFor<T> (runtime uses u32 block numbers)
            let voting_end: BlockNumberFor<T> = voting_end_u64.saturated_into();

            let proposal_id = Self::next_proposal_id();

            let bounded_title: BoundedVec<u8, ConstU32<256>> = title
                .try_into()
                .map_err(|_| Error::<T>::InvalidProposalType)?;
            let bounded_description: BoundedVec<u8, ConstU32<1024>> = description
                .try_into()
                .map_err(|_| Error::<T>::InvalidProposalType)?;

            let proposal = Proposal {
                id: proposal_id,
                proposer: who.clone(),
                title: bounded_title,
                description: bounded_description,
                proposal_type: proposal_type.clone(),
                threshold: threshold.clone(),
                deposit,
                voting_start,
                voting_end,
                vote_tally: VoteTally {
                    ayes: 0,
                    nays: 0,
                    abstentions: 0,
                    total_weight: 0,
                    participation: 0,
                },
                status: ProposalStatus::Pending,
                is_emergency,
                department: None, // General proposal, no department
                district,
                requires_cross_approval: false,
                cross_approved_by: BoundedVec::default(),
                action: None,      // Phase 5: No action defined yet
                executed_at: None, // Phase 5: Not executed
            };

            Proposals::<T>::insert(proposal_id, proposal);
            NextProposalId::<T>::put(proposal_id.saturating_add(1));
            // Record the block of this submission for cooldown tracking
            AccountLastProposal::<T>::insert(&who, current_block);

            Self::deposit_event(Event::ProposalSubmitted {
                proposal_id,
                proposer: who,
                proposal_type_index: match &proposal_type {
                    ProposalType::Constitutional => 0,
                    ProposalType::Economic => 1,
                    ProposalType::Council => 2,
                    ProposalType::Technical => 3,
                    ProposalType::Emergency => 4,
                    ProposalType::International => 5,
                    ProposalType::Community => 6,
                    ProposalType::DistrictLocal => 7,
                    ProposalType::WellbeingFunding => 8,
                },
                threshold_index: match &threshold {
                    VotingThreshold::SimpleMajority => 0,
                    VotingThreshold::Supermajority => 1,
                    VotingThreshold::Unanimous => 2,
                    VotingThreshold::Custom(_) => 3,
                },
            });

            Ok(())
        }

        /// Cast a vote on an active proposal with optional conviction multiplier.
        ///
        /// Votes are weighted based on the voter's community rank and Proof of Useful Work
        /// contributions. Conviction voting allows voters to increase their voting power by
        /// locking tokens for longer periods. Each vote earns 10 DALLA participation reward.
        ///
        /// ## Complexity
        /// - **Reads**: 5 (Proposal, compliance, vote check, community rank, PoUW)
        /// - **Writes**: 2 (Record vote, update proposal tally)
        /// - **Weight**: `T::WeightInfo::cast_vote()`
        ///
        /// ## Parameters
        ///
        /// - `origin`: Signed origin of the voter (requires Contributor tier or higher)
        /// - `proposal_id`: ID of the proposal to vote on
        /// - `vote_choice_index`: Vote direction (0=Aye/Yes, 1=Nay/No, 2=Abstain)
        /// - `conviction`: Voting power multiplier (0=1x no lock, 1=2x 7-day lock,
        ///   2=3x 30-day lock, 3=6x 90-day lock)
        ///
        /// ## Voting Weight Formula
        ///
        /// ```text
        /// final_weight = (community_rank + pouw_contribution + stake_weight) * conviction_multiplier
        /// ```
        ///
        /// ## Conviction Locking Periods
        ///
        /// `conviction` is a caller-supplied `u8` and must be ≤ `MAX_CONVICTION`;
        /// anything higher is rejected with `InvalidConviction`. The multiplier
        /// and bond come from [`CONVICTION_MULTIPLIERS`] and
        /// [`CONVICTION_BOND_MULTIPLIERS`], and the lock length from the
        /// `ConvictionLock*` config constants.
        ///
        /// | Conviction | Multiplier | Bond | Lock Period |
        /// |------------|-----------|------|-------------|
        /// | 0 | 1x | none | None |
        /// | 1 | 2x | 1 × base | 7 days |
        /// | 2 | 3x | 5 × base | 30 days |
        /// | 3 | 6x | 20 × base | 90 days |
        ///
        /// The bond is reserved before weight is computed, so it leaves
        /// `free_balance` and reduces the stake component while held. It is
        /// non-additive across proposals and is returned by
        /// [`Pallet::unlock_conviction`] once the lock expires.
        ///
        /// ## Emits
        ///
        /// - `VoteCast`: When vote is successfully recorded with weight information
        /// - `ConvictionBondReserved`: When a bond is reserved or topped up
        ///
        /// ## Errors
        ///
        /// - `InvalidConviction`: Conviction level above `MAX_CONVICTION`
        /// - `InsufficientCompliance`: Voter lacks required KYC verification
        /// - `ProposalNotFound`: Invalid proposal ID
        /// - `VotingPeriodNotStarted`: Proposal not yet open for voting
        /// - `VotingPeriodEnded`: Voting period has closed
        /// - `AlreadyVoted`: Account has already voted on this proposal
        ///
        /// ## Example
        ///
        /// ```rust,ignore
        /// // Vote YES with strong conviction (3x weight, 30-day lock)
        /// let result = Governance::cast_vote(
        ///     Origin::signed(alice),
        ///     42, // proposal_id
        ///     0,  // Aye (Yes)
        ///     2,  // 3x conviction with 30-day lock
        /// );
        ///
        /// // Voter earns 10 DALLA participation reward
        /// // Voting weight = (rank + pouw) * 3
        /// ```
        #[pallet::call_index(1)]
        #[pallet::weight(T::WeightInfo::cast_vote())]
        pub fn cast_vote(
            origin: OriginFor<T>,
            proposal_id: u32,
            vote_choice_index: u8,
            conviction: u8,
        ) -> DispatchResult {
            let who = ensure_signed(origin)?;

            // Check compliance/KYC requirements
            ensure!(
                T::ComplianceProvider::can_participate_in_governance(&who),
                Error::<T>::InsufficientCompliance
            );

            // Phase 5A: Reject if account is in behavior-flag cooldown
            ensure!(
                !T::BehaviorFlags::has_active_flag(&who),
                Error::<T>::BehaviorCooldownActive
            );

            // Convert index to enum with validation
            let vote_choice = match vote_choice_index {
                0 => VoteChoice::Aye,
                1 => VoteChoice::Nay,
                2 => VoteChoice::Abstain,
                _ => return Err(Error::<T>::InvalidThreshold.into()), // Reuse existing error
            };

            // Conviction is a caller-supplied u8. Reject anything above the
            // documented ceiling before it reaches the weight calculation.
            let conviction_multiplier =
                conviction_multiplier(conviction).ok_or(Error::<T>::InvalidConviction)?;

            let mut proposal = Self::proposals(proposal_id).ok_or(Error::<T>::ProposalNotFound)?;
            let current_block = frame_system::Pallet::<T>::block_number();

            // Check voting period
            ensure!(
                current_block >= proposal.voting_start,
                Error::<T>::VotingPeriodNotStarted
            );
            ensure!(
                current_block <= proposal.voting_end,
                Error::<T>::VotingPeriodEnded
            );

            // Check if already voted
            ensure!(
                !Votes::<T>::contains_key(proposal_id, &who),
                Error::<T>::AlreadyVoted
            );

            // Lock the bond before computing weight: the reserved amount leaves
            // free_balance, so the stake component below already reflects it.
            Self::apply_conviction_lock(&who, conviction)?;

            // Calculate voting weight (community rank + PoUW contribution + stake QV)
            let community_rank = Self::community_ranks(&who);
            let pouw_contribution = Self::pouw_contributions(&who);

            // ── Phase 2A: Stake-based quadratic voting component ──────────────
            // Converts free balance → stake units → optionally quadratic-rooted → capped.
            let balance_u128: u128 = T::Currency::free_balance(&who).saturated_into::<u128>();
            let stake_unit_size_u128: u128 = T::StakeUnitSize::get().saturated_into::<u128>();
            let stake_units: u128 = balance_u128.checked_div(stake_unit_size_u128).unwrap_or(0);
            let raw_stake_weight = if T::QuadraticVotingEnabled::get() {
                Self::isqrt(stake_units)
            } else {
                stake_units
            };
            let stake_weight: u32 = raw_stake_weight.min(T::MaxVotingUnits::get() as u128) as u32;

            let base_weight = community_rank
                .saturating_add(pouw_contribution)
                .saturating_add(stake_weight);

            // P1-14 FIX: Include delegated voting power. calculate_voting_power()
            // returns 1 (base) + number of active delegations to this voter.
            let delegation_bonus = Self::calculate_voting_power(&who).saturating_sub(1);
            let base_weight = base_weight.saturating_add(delegation_bonus);

            // Apply conviction multiplier from the documented table
            let conviction_weight = base_weight.saturating_mul(conviction_multiplier);

            // ── Phase 2B: Apply effective voting multiplier (wealth-responsibility) ──
            // Defaults to 100 (full weight).  Large holders who missed last quarter's
            // participation threshold have this set to 50 until the next quarterly reset.
            let multiplier = EffectiveVotingMultiplier::<T>::get(&who);
            let effective_mult = if multiplier == 0 {
                100u32
            } else {
                multiplier as u32
            };
            let final_weight = conviction_weight.saturating_mul(effective_mult) / 100;

            // Track participation for the quarterly audit (Phase 2B).
            // Increment the "voted" counter; "eligible" is incremented in create_proposal
            // when a proposal enters the voting period.
            AccountVoteParticipation::<T>::mutate(&who, |(eligible, voted)| {
                // If neither counter has been touched yet this quarter, initialise eligible
                // based on the current proposal count so new voters aren't unfairly penalised.
                if *eligible == 0 && *voted == 0 {
                    *eligible = 1;
                }
                *voted = voted.saturating_add(1);
            });

            // Record vote
            let vote = Vote {
                vote: vote_choice.clone(),
                weight: final_weight,
                conviction,
                // SAFETY: BlockNumber fits in u64 (runtime uses u32 block numbers)
                timestamp: current_block.saturated_into(),
            };

            Votes::<T>::insert(proposal_id, &who, vote);

            // Update proposal tally
            match vote_choice {
                VoteChoice::Aye => {
                    proposal.vote_tally.ayes = proposal.vote_tally.ayes.saturating_add(final_weight)
                }
                VoteChoice::Nay => {
                    proposal.vote_tally.nays = proposal.vote_tally.nays.saturating_add(final_weight)
                }
                VoteChoice::Abstain => {
                    proposal.vote_tally.abstentions =
                        proposal.vote_tally.abstentions.saturating_add(final_weight)
                }
            }

            proposal.vote_tally.total_weight = proposal
                .vote_tally
                .total_weight
                .saturating_add(final_weight);

            // Update proposal status if needed
            proposal.status = ProposalStatus::Voting;

            Proposals::<T>::insert(proposal_id, proposal);

            // Record governance participation in Community pallet (Phase 6)
            let _ = T::CommunityParticipation::record_vote_cast(&who);

            Self::deposit_event(Event::VoteCast {
                proposal_id,
                voter: who,
                vote_index: match vote_choice {
                    VoteChoice::Aye => 0,
                    VoteChoice::Nay => 1,
                    VoteChoice::Abstain => 2,
                },
                weight: final_weight,
            });

            Ok(())
        }

        /// Finalize voting on a proposal
        #[pallet::call_index(2)]
        // DOS-009 FIX: Operational dispatch — governance finalization must not be
        // blocked during congestion.
        #[pallet::weight((T::WeightInfo::finalize_proposal(), DispatchClass::Operational))]
        pub fn finalize_proposal(origin: OriginFor<T>, proposal_id: u32) -> DispatchResult {
            let _who = ensure_signed(origin)?;

            let mut proposal = Self::proposals(proposal_id).ok_or(Error::<T>::ProposalNotFound)?;

            // Only a Pending/Voting proposal may be finalized. Without this, a
            // second call would re-tally an Approved/Rejected/Executed proposal
            // and reset its status and enactment schedule.
            ensure!(
                matches!(
                    proposal.status,
                    ProposalStatus::Pending | ProposalStatus::Voting
                ),
                Error::<T>::ProposalAlreadyFinalized
            );

            let current_block = frame_system::Pallet::<T>::block_number();

            // Ensure voting period has ended
            ensure!(
                current_block > proposal.voting_end,
                Error::<T>::VotingPeriodEnded
            );

            // G-1: Do not finalize while unrevealed commitments exist. `reveal_vote`
            // remains callable for one `VotingPeriod` after `voting_end`, so
            // finalizing earlier would close the proposal and discard those votes.
            let has_pending_commitments = VoteCommitments::<T>::iter_prefix(proposal_id)
                .next()
                .is_some();
            if has_pending_commitments {
                let reveal_deadline = proposal.voting_end.saturating_add(T::VotingPeriod::get());
                ensure!(
                    current_block > reveal_deadline,
                    Error::<T>::RevealWindowNotElapsed
                );
            }

            // Calculate result based on threshold
            let required_percentage = match proposal.threshold {
                VotingThreshold::SimpleMajority => 50,
                VotingThreshold::Supermajority => SUPERMAJORITY_THRESHOLD,
                VotingThreshold::Unanimous => 100,
                VotingThreshold::Custom(pct) => pct as u32,
            };

            let total_decisive_votes = proposal
                .vote_tally
                .ayes
                .saturating_add(proposal.vote_tally.nays);
            let approval_percentage = proposal
                .vote_tally
                .ayes
                .saturating_mul(100)
                .checked_div(total_decisive_votes.max(1))
                .unwrap_or(0);

            // Participation quorum: voting weight (abstentions included) as a
            // percentage of eligible voters, capped at 100. Recorded in the tally
            // so `VoteTally::participation` reflects the final figure.
            let eligible_voters = T::ComplianceProvider::eligible_voter_count().max(1) as u64;
            let participation_percentage =
                ((proposal.vote_tally.total_weight as u64).saturating_mul(100) / eligible_voters)
                    .min(100) as u8;
            proposal.vote_tally.participation = participation_percentage;
            let quorum_met = participation_percentage >= T::MinQuorumPercentage::get();

            // Determine outcome
            let approved = quorum_met && approval_percentage >= required_percentage;

            if approved {
                proposal.status = ProposalStatus::Approved;
                // Compute enactment delay based on proposal type
                let enact_delay = match proposal.proposal_type {
                    ProposalType::Constitutional => T::EnactmentPeriodConstitutional::get(),
                    ProposalType::Economic => T::EnactmentPeriodEconomic::get(),
                    _ => T::EnactmentPeriodStandard::get(),
                };
                // CONS-030: Enforce minimum timelocks per action type
                let action_timelock = match &proposal.action {
                    Some(ProposalAction::RuntimeUpgrade { .. }) => {
                        T::RuntimeUpgradeMinTimelock::get()
                    }
                    Some(ProposalAction::ParameterChange { .. }) => {
                        T::ParameterChangeMinTimelock::get()
                    }
                    _ => Zero::zero(),
                };
                let enact_delay = enact_delay.max(action_timelock);
                let current_u64_enact: u64 = TryInto::<u64>::try_into(current_block).unwrap_or(0);
                let delay_u64: u64 = TryInto::<u64>::try_into(enact_delay).unwrap_or(0);
                // SAFETY: derived from u32 block number arithmetic in u64; fits BlockNumberFor<T>
                let execute_at: BlockNumberFor<T> =
                    current_u64_enact.saturating_add(delay_u64).saturated_into();
                ProposalEnactmentBlock::<T>::insert(proposal_id, execute_at);
                Self::deposit_event(Event::ProposalEnqueued {
                    proposal_id,
                    execute_at,
                });
                Self::deposit_event(Event::ProposalApproved {
                    proposal_id,
                    ayes: proposal.vote_tally.ayes,
                    nays: proposal.vote_tally.nays,
                    abstentions: proposal.vote_tally.abstentions,
                });
            } else {
                proposal.status = ProposalStatus::Rejected;
                Self::deposit_event(Event::ProposalRejected {
                    proposal_id,
                    ayes: proposal.vote_tally.ayes,
                    nays: proposal.vote_tally.nays,
                    abstentions: proposal.vote_tally.abstentions,
                });
            }

            // Return deposit to proposer
            T::Currency::unreserve(&proposal.proposer, proposal.deposit);

            Proposals::<T>::insert(proposal_id, proposal);

            Ok(())
        }

        /// Update community rank (for future community pallet integration)
        #[pallet::call_index(3)]
        #[pallet::weight(T::WeightInfo::update_community_rank())]
        pub fn update_community_rank(
            origin: OriginFor<T>,
            account: T::AccountId,
            new_rank: u32,
        ) -> DispatchResult {
            // For now, only root can update - later will be community pallet
            ensure_root(origin)?;

            let old_rank = Self::community_ranks(&account);
            CommunityRanks::<T>::insert(&account, new_rank);

            // Update council member if applicable
            if let Some(mut member) = Self::council_members(&account) {
                member.community_rank = new_rank;
                member.voting_weight = member
                    .community_rank
                    .saturating_add(member.pouw_contribution);
                CouncilMembers::<T>::insert(&account, member);
            }

            Self::deposit_event(Event::CommunityRankUpdated {
                account,
                old_rank,
                new_rank,
            });

            Ok(())
        }

        /// Update PoUW contribution score (called by staking pallet)
        #[pallet::call_index(4)]
        #[pallet::weight(T::WeightInfo::update_pouw_contribution())]
        pub fn update_pouw_contribution(
            origin: OriginFor<T>,
            account: T::AccountId,
            new_contribution: u32,
        ) -> DispatchResult {
            // Only staking pallet should call this
            ensure_root(origin)?;

            let old_contribution = Self::pouw_contributions(&account);
            PoUWContributions::<T>::insert(&account, new_contribution);

            // Update council member if applicable
            if let Some(mut member) = Self::council_members(&account) {
                member.pouw_contribution = new_contribution;
                member.voting_weight = member
                    .community_rank
                    .saturating_add(member.pouw_contribution);
                CouncilMembers::<T>::insert(&account, member);
            }

            Self::deposit_event(Event::PoUWContributionUpdated {
                account,
                old_contribution,
                new_contribution,
            });

            Ok(())
        }

        /// Council override for emergency situations.
        ///
        /// P0-18 FIX: Override now requires JaguarMode to be **active** (not just
        /// `proposal.is_emergency`, which is caller-controlled).  This prevents
        /// any proposer from self-flagging a proposal as emergency and then having
        /// council approve it without votes or timelocks.
        #[pallet::call_index(5)]
        // DOS-009 FIX: Operational dispatch — council emergency override.
        #[pallet::weight((T::WeightInfo::council_override(), DispatchClass::Operational))]
        pub fn council_override(
            origin: OriginFor<T>,
            proposal_id: u32,
            override_reason: Vec<u8>,
        ) -> DispatchResult {
            T::CouncilOrigin::ensure_origin(origin)?;

            let mut proposal = Self::proposals(proposal_id).ok_or(Error::<T>::ProposalNotFound)?;

            // P0-18 FIX: Require JaguarMode to be active — the self-declared
            // `proposal.is_emergency` flag alone is no longer sufficient.
            let is_emergency_active = JaguarMode::<T>::get().map(|e| e.active).unwrap_or(false);
            ensure!(is_emergency_active, Error::<T>::NotInEmergencyMode);

            proposal.status = ProposalStatus::Approved;
            Proposals::<T>::insert(proposal_id, proposal.clone());

            // HIGH-4 FIX: Even emergency overrides must respect enactment timelock.
            // Use the proposal-type-specific enactment period so the override
            // cannot bypass the mandatory delay before execution.
            let enact_delay = match proposal.proposal_type {
                ProposalType::Constitutional => T::EnactmentPeriodConstitutional::get(),
                ProposalType::Economic => T::EnactmentPeriodEconomic::get(),
                _ => T::EnactmentPeriodStandard::get(),
            };
            let current_block = frame_system::Pallet::<T>::block_number();
            let current_u64: u64 = TryInto::<u64>::try_into(current_block).unwrap_or(0);
            let delay_u64: u64 = TryInto::<u64>::try_into(enact_delay).unwrap_or(0);
            let execute_at: BlockNumberFor<T> =
                current_u64.saturating_add(delay_u64).saturated_into();
            ProposalEnactmentBlock::<T>::insert(proposal_id, execute_at);

            Self::deposit_event(Event::CouncilOverrideExecuted {
                proposal_id,
                override_reason,
            });

            Ok(())
        }

        /// Set department manager (root only)
        #[pallet::call_index(6)]
        #[pallet::weight(T::WeightInfo::set_department_manager())]
        pub fn set_department_manager(
            origin: OriginFor<T>,
            department_index: u8,
            manager: T::AccountId,
        ) -> DispatchResult {
            ensure_root(origin)?;

            let department = match department_index {
                0 => Department::Finance,
                1 => Department::Education,
                2 => Department::Health,
                3 => Department::Works,
                4 => Department::Justice,
                5 => Department::Tourism,
                6 => Department::Agriculture,
                7 => Department::Defense,
                _ => return Err(Error::<T>::InvalidDepartment.into()),
            };

            DepartmentManagers::<T>::insert(department, manager.clone());

            Self::deposit_event(Event::DepartmentManagerSet {
                department_index,
                manager,
            });

            Ok(())
        }

        /// Submit a department-specific proposal
        #[pallet::call_index(7)]
        #[pallet::weight(T::WeightInfo::submit_department_proposal())]
        pub fn submit_department_proposal(
            origin: OriginFor<T>,
            department_index: u8,
            title: Vec<u8>,
            description: Vec<u8>,
            proposal_type_index: u8,
            threshold_index: u8,
            requires_cross_approval: bool,
        ) -> DispatchResult {
            let who = ensure_signed(origin)?;

            // Check compliance
            ensure!(
                T::ComplianceProvider::can_participate_in_governance(&who),
                Error::<T>::InsufficientCompliance
            );

            // Convert department index
            let department = match department_index {
                0 => Department::Finance,
                1 => Department::Education,
                2 => Department::Health,
                3 => Department::Works,
                4 => Department::Justice,
                5 => Department::Tourism,
                6 => Department::Agriculture,
                7 => Department::Defense,
                _ => return Err(Error::<T>::InvalidDepartment.into()),
            };

            // Verify caller is the department manager
            let manager =
                DepartmentManagers::<T>::get(department).ok_or(Error::<T>::DepartmentNotFound)?;
            ensure!(who == manager, Error::<T>::NotDepartmentManager);

            // Convert proposal type and threshold
            let proposal_type = match proposal_type_index {
                0 => ProposalType::Constitutional,
                1 => ProposalType::Economic,
                2 => ProposalType::Council,
                3 => ProposalType::Technical,
                4 => ProposalType::Emergency,
                5 => ProposalType::International,
                6 => ProposalType::Community,
                _ => return Err(Error::<T>::InvalidProposalType.into()),
            };

            let threshold = match threshold_index {
                0 => VotingThreshold::SimpleMajority,
                1 => VotingThreshold::Supermajority,
                2 => VotingThreshold::Unanimous,
                _ => return Err(Error::<T>::InvalidThreshold.into()),
            };

            let deposit = T::MinimumDeposit::get();
            T::Currency::reserve(&who, deposit)?;

            let current_block = frame_system::Pallet::<T>::block_number();
            let current_u64: u64 = TryInto::<u64>::try_into(current_block).unwrap_or(0);
            let launch_period_u64: u64 =
                TryInto::<u64>::try_into(T::LaunchPeriod::get()).unwrap_or(0);
            let voting_start_u64 = current_u64.saturating_add(launch_period_u64);
            // SAFETY: value derived from u32 block number arithmetic in u64; fits in BlockNumberFor<T> (runtime uses u32 block numbers)
            let voting_start: BlockNumberFor<T> = voting_start_u64.saturated_into();
            let voting_period_u64: u64 =
                TryInto::<u64>::try_into(T::VotingPeriod::get()).unwrap_or(0);
            let voting_end_u64 = voting_start_u64.saturating_add(voting_period_u64);
            // SAFETY: value derived from u32 block number arithmetic in u64; fits in BlockNumberFor<T> (runtime uses u32 block numbers)
            let voting_end: BlockNumberFor<T> = voting_end_u64.saturated_into();

            let proposal_id = Self::next_proposal_id();

            let bounded_title: BoundedVec<u8, ConstU32<256>> = title
                .try_into()
                .map_err(|_| Error::<T>::InvalidProposalType)?;
            let bounded_description: BoundedVec<u8, ConstU32<1024>> = description
                .try_into()
                .map_err(|_| Error::<T>::InvalidProposalType)?;

            let proposal = Proposal {
                id: proposal_id,
                proposer: who.clone(),
                title: bounded_title,
                description: bounded_description,
                proposal_type,
                threshold,
                deposit,
                voting_start,
                voting_end,
                vote_tally: VoteTally {
                    ayes: 0,
                    nays: 0,
                    abstentions: 0,
                    total_weight: 0,
                    participation: 0,
                },
                status: ProposalStatus::Pending,
                is_emergency: false,
                department: Some(department),
                district: None, // Department proposals are not district-specific
                requires_cross_approval,
                cross_approved_by: BoundedVec::default(),
                action: None,      // Phase 5: No action defined yet
                executed_at: None, // Phase 5: Not executed
            };

            Proposals::<T>::insert(proposal_id, proposal);
            NextProposalId::<T>::put(proposal_id.saturating_add(1));

            // Increment department proposal count
            let count = DepartmentProposalCount::<T>::get(department);
            DepartmentProposalCount::<T>::insert(department, count.saturating_add(1));

            // Record proposal submission in Community pallet (Phase 6)
            let _ = T::CommunityParticipation::record_proposal_submission(&who);

            Self::deposit_event(Event::DepartmentProposalSubmitted {
                proposal_id,
                department_index,
                proposer: who,
            });

            Ok(())
        }

        /// Approve a cross-department proposal
        #[pallet::call_index(8)]
        #[pallet::weight(T::WeightInfo::approve_cross_department())]
        pub fn approve_cross_department(
            origin: OriginFor<T>,
            proposal_id: u32,
            department_index: u8,
        ) -> DispatchResult {
            let who = ensure_signed(origin)?;

            // Convert department index
            let department = match department_index {
                0 => Department::Finance,
                1 => Department::Education,
                2 => Department::Health,
                3 => Department::Works,
                4 => Department::Justice,
                5 => Department::Tourism,
                6 => Department::Agriculture,
                7 => Department::Defense,
                _ => return Err(Error::<T>::InvalidDepartment.into()),
            };

            // Verify caller is the department manager
            let manager =
                DepartmentManagers::<T>::get(department).ok_or(Error::<T>::DepartmentNotFound)?;
            ensure!(who == manager, Error::<T>::NotDepartmentManager);

            // Get proposal and verify it requires cross approval
            let mut proposal = Self::proposals(proposal_id).ok_or(Error::<T>::ProposalNotFound)?;
            ensure!(
                proposal.requires_cross_approval,
                Error::<T>::CrossApprovalNotRequired
            );

            // Check if this department already approved
            ensure!(
                !CrossDepartmentApprovals::<T>::get(proposal_id, department),
                Error::<T>::DepartmentAlreadyApproved
            );

            // Mark approval
            CrossDepartmentApprovals::<T>::insert(proposal_id, department, true);

            // Add to approved list
            proposal
                .cross_approved_by
                .try_push(department)
                .map_err(|_| Error::<T>::TooManyCrossApprovals)?;
            Proposals::<T>::insert(proposal_id, proposal);

            Self::deposit_event(Event::CrossDepartmentApproved {
                proposal_id,
                department_index,
                approver: who,
            });

            Ok(())
        }

        // ===== Phase 4: Foundation Board System Extrinsics =====

        /// Add a new board member with a specific role and term
        #[pallet::call_index(9)]
        #[pallet::weight(T::WeightInfo::add_board_member())]
        pub fn add_board_member(
            origin: OriginFor<T>,
            account: T::AccountId,
            role_index: u8,
            term_years: u8,
        ) -> DispatchResult {
            // Requires root or council supermajority
            T::CouncilOrigin::ensure_origin(origin)?;

            // Validate term duration (1-2 years)
            ensure!(
                (1..=2).contains(&term_years),
                Error::<T>::InvalidTermDuration
            );

            // Convert role index to BoardRole
            let role = match role_index {
                0 => BoardRole::Founder,
                1 => BoardRole::TechnicalSteward,
                2 => BoardRole::FSCRepresentative,
                3 => BoardRole::BTBDelegate,
                4 => BoardRole::CitizenDelegate,
                5 => BoardRole::SecurityAuditor,
                6 => BoardRole::CultureEthicsAdvisor,
                7 => BoardRole::CentralBankGovernor,
                _ => return Err(Error::<T>::InvalidBoardRole.into()),
            };

            // Check role limits
            let current_count = BoardComposition::<T>::get(role);
            ensure!(
                current_count < role.max_count(),
                Error::<T>::BoardRoleLimitExceeded
            );

            // Calculate term end
            let term_blocks = BlockNumberFor::<T>::from(BLOCKS_PER_YEAR * term_years as u32);
            let current_block = frame_system::Pallet::<T>::block_number();
            let current_u64: u64 = TryInto::<u64>::try_into(current_block).unwrap_or(0);
            let term_blocks_u64: u64 = TryInto::<u64>::try_into(term_blocks).unwrap_or(0);
            let term_end_u64 = current_u64.saturating_add(term_blocks_u64);
            // SAFETY(saturated_into): value derived from u32 block number arithmetic in u64; fits in BlockNumberFor<T> (runtime uses u32 block numbers)
            let term_end: BlockNumberFor<T> = term_end_u64.saturated_into();

            // Consecutive-term guard: re-appointment increments the count; fresh appointment starts at 0.
            let consecutive = if let Some(existing) = CouncilMembers::<T>::get(&account) {
                let next = existing.consecutive_terms.saturating_add(1);
                ensure!(
                    next < T::MaxConsecutiveTerms::get(),
                    Error::<T>::ConsecutiveTermLimitReached
                );
                next
            } else {
                0u8
            };

            // Create council member
            let member = CouncilMember {
                account: account.clone(),
                role,
                term_end,
                is_rotating: role.is_rotating(),
                community_rank: 100,
                pouw_contribution: 0,
                voting_weight: 100,
                term_start: current_block,
                votes_received: 0,
                proposals_authored: 0,
                participation_rate: 0,
                consecutive_terms: consecutive,
            };

            // Add to council
            CouncilMembers::<T>::insert(&account, member);

            // Update board composition
            BoardComposition::<T>::insert(role, current_count + 1);

            // Add to term expiry queue
            TermExpiryQueue::<T>::try_mutate(term_end, |members| {
                members
                    .try_push(account.clone())
                    .map_err(|_| Error::<T>::CouncilSizeLimits)
            })?;

            Self::deposit_event(Event::BoardMemberAdded {
                member: account,
                role_index,
                term_end,
            });

            Ok(())
        }

        /// Remove a board member (expired term or resignation)
        #[pallet::call_index(10)]
        #[pallet::weight(T::WeightInfo::remove_board_member())]
        pub fn remove_board_member(
            origin: OriginFor<T>,
            account: T::AccountId,
            reason: Vec<u8>,
        ) -> DispatchResult {
            // Requires root or council supermajority
            T::CouncilOrigin::ensure_origin(origin)?;

            // Get member info
            let member = CouncilMembers::<T>::get(&account).ok_or(Error::<T>::MemberNotFound)?;

            // Remove from council
            CouncilMembers::<T>::remove(&account);

            // Update board composition
            let current_count = BoardComposition::<T>::get(member.role);
            if current_count > 0 {
                BoardComposition::<T>::insert(member.role, current_count - 1);
            }

            // Remove from expiry queue
            TermExpiryQueue::<T>::mutate(member.term_end, |members| {
                members.retain(|m| m != &account);
            });

            let bounded_reason: BoundedVec<u8, ConstU32<128>> =
                reason.try_into().unwrap_or_default();

            // Convert role to index for event
            let role_index = match member.role {
                BoardRole::Founder => 0,
                BoardRole::TechnicalSteward => 1,
                BoardRole::FSCRepresentative => 2,
                BoardRole::BTBDelegate => 3,
                BoardRole::CitizenDelegate => 4,
                BoardRole::SecurityAuditor => 5,
                BoardRole::CultureEthicsAdvisor => 6,
                BoardRole::CentralBankGovernor => 7,
            };

            Self::deposit_event(Event::BoardMemberRemoved {
                member: account,
                role_index,
                reason: bounded_reason,
            });

            Ok(())
        }

        /// 🐆 Activate Jaguar Mode - Declare National Emergency
        ///
        /// Named after Belize's national animal, the Jaguar (Panthera onca),
        /// representing swift, decisive action during national crises.
        ///
        /// **Requires**: Root or Foundation Board authority
        /// **Use Cases**: Hurricanes, health crises, economic emergencies, security threats
        ///
        /// # Parameters
        /// - `emergency_type`: Type of emergency (Hurricane, HealthCrisis, etc.)
        /// - `description`: Human-readable description (max 256 bytes)
        /// - `duration_hours`: How long emergency lasts (converted to blocks)
        ///
        /// # Effects
        /// - Activates fast-track governance procedures
        /// - Enables emergency fund disbursement
        /// - Alerts all council members and stakeholders
        ///
        /// # Example
        /// ```ignore
        /// declare_emergency(
        ///     EmergencyType::Hurricane,
        ///     b"Category 5 Hurricane Dean - landfall in 24 hours".to_vec(),
        ///     72  // 3-day emergency period
        /// )
        /// ```
        #[pallet::call_index(23)]
        #[pallet::weight(T::WeightInfo::declare_emergency())]
        pub fn declare_emergency(
            origin: OriginFor<T>,
            emergency_type_index: u8, // 0=Hurricane, 1=HealthCrisis, 2=EconomicCrisis, 3=SecurityThreat, 4=InfrastructureFailure, 5=Other
            description: Vec<u8>,
            duration_hours: u32,
        ) -> DispatchResult {
            // Get declarer account bytes (before consuming origin)
            let declarer_bytes: Option<[u8; 32]> = if let Ok(who) = ensure_signed(origin.clone()) {
                let encoded = who.encode();
                let mut bytes = [0u8; 32];
                let len = encoded.len().min(32);
                bytes[..len].copy_from_slice(&encoded[..len]);
                Some(bytes)
            } else {
                None
            };

            // Requires root or board authority
            T::CouncilOrigin::try_origin(origin)
                .map(|_| ())
                .or_else(ensure_root)?;

            // Check if emergency already active or pending
            if let Some(existing) = JaguarMode::<T>::get() {
                ensure!(
                    !existing.active && !existing.is_pending,
                    Error::<T>::EmergencyAlreadyActive
                );
            }

            // Convert index to EmergencyType.
            //
            // Out-of-range indices are rejected rather than folded into `Other`:
            // every other index argument in this pallet (`role_index`,
            // `district_index`, referendum option indices) errors out, and a
            // declaration that silently records the wrong emergency type is worse
            // than one that fails, because the stored type drives the response.
            let emergency_type = match emergency_type_index {
                0 => EmergencyType::Hurricane,
                1 => EmergencyType::HealthCrisis,
                2 => EmergencyType::EconomicCrisis,
                3 => EmergencyType::SecurityThreat,
                4 => EmergencyType::InfrastructureFailure,
                5 => EmergencyType::Other,
                _ => return Err(Error::<T>::InvalidEmergencyType.into()),
            };

            // Convert description to bounded vec
            let bounded_description: BoundedVec<u8, ConstU32<256>> = description
                .try_into()
                .map_err(|_| Error::<T>::DescriptionTooLong)?;

            // Calculate expiry block (6 second blocks: 600 blocks/hour)
            let current_block = frame_system::Pallet::<T>::block_number();
            let blocks_per_hour: u32 = 600;
            let duration_blocks = blocks_per_hour.saturating_mul(duration_hours);
            let expires_at = current_block + duration_blocks.into();

            // Create emergency status (CONS-029: pending with veto window)
            let veto_window_ends = current_block + T::EmergencyVetoWindow::get();
            let emergency = EmergencyStatus {
                active: false,
                emergency_type,
                description: bounded_description.clone(),
                declared_at: current_block,
                expires_at: Some(expires_at),
                declared_by: declarer_bytes,
                is_pending: true,
                veto_window_ends_at: Some(veto_window_ends),
            };

            // Store emergency status
            JaguarMode::<T>::put(emergency);
            // Clear any prior veto records
            let _ = EmergencyVetoes::<T>::clear(u32::MAX, None);

            // Emit pending event (CONS-029)
            Self::deposit_event(Event::EmergencyPendingActivation {
                emergency_type_index,
                description: bounded_description,
                veto_window_ends_at: veto_window_ends,
            });

            Ok(())
        }

        /// 🐆 Deactivate Jaguar Mode - End National Emergency
        ///
        /// Manually ends an active emergency before its expiry time.
        ///
        /// **Requires**: Root or Foundation Board authority
        ///
        /// # Effects
        /// - Deactivates emergency governance procedures
        /// - Resumes normal governance operations
        /// - Logs emergency end for historical records
        #[pallet::call_index(24)]
        #[pallet::weight(T::WeightInfo::end_emergency())]
        pub fn end_emergency(origin: OriginFor<T>) -> DispatchResult {
            // Requires root or board authority
            T::CouncilOrigin::try_origin(origin)
                .map(|_| ())
                .or_else(ensure_root)?;

            // Check if emergency is active or pending
            let emergency = JaguarMode::<T>::get().ok_or(Error::<T>::NoActiveEmergency)?;

            ensure!(
                emergency.active || emergency.is_pending,
                Error::<T>::NoActiveEmergency
            );

            // Clear emergency status and any veto records
            JaguarMode::<T>::kill();
            let _ = EmergencyVetoes::<T>::clear(u32::MAX, None);

            Self::deposit_event(Event::JaguarModeDeactivated);

            Ok(())
        }

        /// 🐆 Veto a pending emergency declaration (CONS-029)
        ///
        /// Council members may veto during the veto window period.
        /// If more than 1/3 of council members veto, the pending
        /// emergency is cancelled.
        #[pallet::call_index(44)]
        // DOS-009 FIX: Operational dispatch — emergency veto is safety-critical.
        // DOS-010 FIX: benchmarked at the worst case — bounded council scan (up
        // to 200 reads) and `EmergencyVetoes` clear (up to 200 writes).
        #[pallet::weight((T::WeightInfo::veto_emergency(), DispatchClass::Operational))]
        pub fn veto_emergency(origin: OriginFor<T>) -> DispatchResult {
            let who = ensure_signed(origin)?;

            // Must be a council member
            ensure!(
                CouncilMembers::<T>::contains_key(&who),
                Error::<T>::NotCouncilMember
            );

            // Must have a pending emergency
            let emergency = JaguarMode::<T>::get().ok_or(Error::<T>::NoPendingEmergency)?;
            ensure!(emergency.is_pending, Error::<T>::NoPendingEmergency);

            // Must not have already vetoed
            ensure!(
                !EmergencyVetoes::<T>::contains_key(&who),
                Error::<T>::AlreadyVetoed
            );

            // Record veto
            let current_block = frame_system::Pallet::<T>::block_number();
            EmergencyVetoes::<T>::insert(&who, current_block);
            let veto_count = EmergencyVetoes::<T>::count();

            Self::deposit_event(Event::EmergencyVetoed {
                who,
                vetoes_so_far: veto_count,
            });

            // If vetoes exceed 1/3 of council, cancel the pending emergency
            // DOS-010 FIX: Bounded iteration — consistent with council_size() helper.
            let max_council = T::MaxCandidatesPerElection::get() as usize;
            let council_count = CouncilMembers::<T>::iter().take(max_council).count() as u32;
            let veto_threshold = council_count / 3 + 1; // strict > 1/3
            if veto_count >= veto_threshold {
                JaguarMode::<T>::kill();
                let _ = EmergencyVetoes::<T>::clear(u32::MAX, None);
                Self::deposit_event(Event::JaguarModeDeactivated);
            }

            Ok(())
        }

        /// Nominate a citizen for delegate position
        #[pallet::call_index(11)]
        #[pallet::weight(T::WeightInfo::nominate_for_delegate())]
        pub fn nominate_for_delegate(
            origin: OriginFor<T>,
            nominee: T::AccountId,
        ) -> DispatchResult {
            let who = ensure_signed(origin)?;

            // Check compliance
            ensure!(
                T::ComplianceProvider::can_participate_in_governance(&nominee),
                Error::<T>::InsufficientCompliance
            );

            // Ensure election is active
            let _election_id = CurrentElection::<T>::get().ok_or(Error::<T>::NoActiveElection)?;

            // Add nominee (initialize vote count to 0)
            if !DelegateNominees::<T>::contains_key(&nominee) {
                DelegateNominees::<T>::insert(&nominee, 0);
            }

            Self::deposit_event(Event::DelegateNominated {
                nominee,
                nominator: who,
            });

            Ok(())
        }

        /// Vote for a delegate candidate
        #[pallet::call_index(12)]
        #[pallet::weight(T::WeightInfo::vote_for_delegate())]
        pub fn vote_for_delegate(origin: OriginFor<T>, nominee: T::AccountId) -> DispatchResult {
            let who = ensure_signed(origin)?;

            // Check compliance
            ensure!(
                T::ComplianceProvider::can_participate_in_governance(&who),
                Error::<T>::InsufficientCompliance
            );

            // Ensure election is active
            let election_id = CurrentElection::<T>::get().ok_or(Error::<T>::NoActiveElection)?;

            // Check if already voted
            ensure!(
                !DelegateVoters::<T>::contains_key(election_id, &who),
                Error::<T>::AlreadyVotedInElection
            );

            // Verify nominee exists
            ensure!(
                DelegateNominees::<T>::contains_key(&nominee),
                Error::<T>::NomineeNotFound
            );

            // Calculate voting weight (could be based on token balance)
            let weight = 1u32; // Simple 1 token = 1 vote for now

            // Record vote
            DelegateVoters::<T>::insert(election_id, &who, &nominee);

            // Increment nominee vote count
            DelegateNominees::<T>::mutate(&nominee, |count| {
                *count = count.saturating_add(weight);
            });

            Self::deposit_event(Event::DelegateVoteCast {
                voter: who,
                nominee,
                weight,
            });

            Ok(())
        }

        // ===== REFERENDUM SYSTEM EXTRINSICS =====

        /// Create a referendum for direct democracy voting.
        ///
        /// Referendums allow citizens to vote directly on specific policy questions.
        /// Requires minimum deposit and compliance checks. Supports binary, multiple
        /// choice, or approval voting.
        ///
        /// ## Parameters
        ///
        /// - `origin`: Creator of the referendum (must be compliant)
        /// - `title`: Short title (max 256 bytes)
        /// - `description`: Detailed description (max 1024 bytes)
        /// - `options`: Voting options (2-10 options, e.g., ["Yes", "No"])
        /// - `quorum_percentage`: Required participation (1-100%)
        /// - `duration_blocks`: Voting period duration
        /// - `district_index`: Optional district restriction (0-5)
        #[pallet::call_index(25)]
        #[pallet::weight(T::WeightInfo::create_referendum())]
        pub fn create_referendum(
            origin: OriginFor<T>,
            title: Vec<u8>,
            description: Vec<u8>,
            options: Vec<Vec<u8>>,
            quorum_percentage: u8,
            duration_blocks: u32,
            district_index: Option<u8>,
        ) -> DispatchResult {
            let who = ensure_signed(origin)?;

            // Compliance check
            ensure!(
                T::ComplianceProvider::can_participate_in_governance(&who),
                Error::<T>::InsufficientCompliance
            );

            // Validate options
            ensure!(!options.is_empty(), Error::<T>::NoOptionsProvided);
            ensure!(options.len() <= 10, Error::<T>::TooManyOptions);

            // Validate quorum — P0-17 FIX: enforce minimum floor
            ensure!(
                quorum_percentage >= T::MinQuorumPercentage::get() && quorum_percentage <= 100,
                Error::<T>::InvalidQuorum
            );

            // Convert title and description to bounded vecs
            let bounded_title: BoundedVec<u8, ConstU32<256>> = title
                .try_into()
                .map_err(|_| Error::<T>::ReferendumTitleTooLong)?;
            let bounded_description: BoundedVec<u8, ConstU32<1024>> = description
                .try_into()
                .map_err(|_| Error::<T>::ReferendumDescriptionTooLong)?;

            // Convert options
            let bounded_options: BoundedVec<BoundedVec<u8, ConstU32<128>>, ConstU32<10>> = options
                .into_iter()
                .map(|opt| opt.try_into())
                .collect::<Result<Vec<_>, _>>()
                .map_err(|_| Error::<T>::ReferendumDescriptionTooLong)?
                .try_into()
                .map_err(|_| Error::<T>::TooManyOptions)?;

            // Convert district if specified
            let district = if let Some(idx) = district_index {
                ensure!(idx < 6, Error::<T>::InvalidDistrict);
                Some(match idx {
                    0 => BelizeDistrict::Belize,
                    1 => BelizeDistrict::Cayo,
                    2 => BelizeDistrict::Corozal,
                    3 => BelizeDistrict::OrangeWalk,
                    4 => BelizeDistrict::StannCreek,
                    5 => BelizeDistrict::Toledo,
                    _ => return Err(Error::<T>::InvalidDistrict.into()),
                })
            } else {
                None
            };

            // Calculate voting period
            let current_block = frame_system::Pallet::<T>::block_number();
            let duration = BlockNumberFor::<T>::from(duration_blocks);
            let voting_start = current_block;

            let current_u64: u64 = TryInto::<u64>::try_into(current_block).unwrap_or(0);
            let duration_u64: u64 = TryInto::<u64>::try_into(duration).unwrap_or(0);
            let voting_end_u64 = current_u64.saturating_add(duration_u64);
            // SAFETY(saturated_into): value derived from u32 block number arithmetic in u64; fits in BlockNumberFor<T> (runtime uses u32 block numbers)
            let voting_end: BlockNumberFor<T> = voting_end_u64.saturated_into();

            // Generate referendum ID
            let referendum_id = NextReferendumId::<T>::get();
            NextReferendumId::<T>::put(referendum_id.saturating_add(1));

            // Initialize vote counts
            let vote_counts: BoundedVec<u32, ConstU32<10>> = bounded_options
                .iter()
                .map(|_| 0u32)
                .collect::<Vec<_>>()
                .try_into()
                .map_err(|_| Error::<T>::TooManyOptions)?;

            // Create referendum
            let referendum = Referendum {
                id: referendum_id,
                creator: who.clone(),
                title: bounded_title.clone(),
                description: bounded_description,
                options: bounded_options,
                quorum_percentage,
                voting_start,
                voting_end,
                vote_counts,
                total_votes: 0,
                status: ReferendumStatus::Active,
                district,
                winning_option: None,
            };

            // Store referendum
            Referendums::<T>::insert(referendum_id, referendum);

            // CRIT-2 FIX: Dynamically count eligible voters from the compliance
            // provider instead of storing a hardcoded placeholder.
            let eligible_count = T::ComplianceProvider::eligible_voter_count();
            ReferendumEligibleVoters::<T>::insert(referendum_id, eligible_count);

            Self::deposit_event(Event::ReferendumCreated {
                referendum_id,
                creator: who,
                title: bounded_title,
                quorum_percentage,
                district_index,
            });

            Ok(())
        }

        /// Cast a vote on an active referendum.
        ///
        /// Voting weight is based on community rank + PoUW contributions.
        /// Each account can vote only once per referendum.
        ///
        /// ## Parameters
        ///
        /// - `origin`: Voter account
        /// - `referendum_id`: ID of referendum to vote on
        /// - `option_index`: Index of option being voted for (0-based)
        #[pallet::call_index(26)]
        #[pallet::weight(T::WeightInfo::vote_on_referendum())]
        pub fn vote_on_referendum(
            origin: OriginFor<T>,
            referendum_id: u32,
            option_index: u8,
        ) -> DispatchResult {
            let who = ensure_signed(origin)?;

            // Compliance check
            ensure!(
                T::ComplianceProvider::can_participate_in_governance(&who),
                Error::<T>::InsufficientCompliance
            );

            // Get referendum
            let mut referendum =
                Referendums::<T>::get(referendum_id).ok_or(Error::<T>::ReferendumNotFound)?;

            // Check referendum is active
            ensure!(
                referendum.status == ReferendumStatus::Active,
                Error::<T>::ReferendumNotFinalized
            );

            // Check voting period
            let current_block = frame_system::Pallet::<T>::block_number();
            ensure!(
                current_block >= referendum.voting_start,
                Error::<T>::ReferendumVotingNotStarted
            );
            ensure!(
                current_block <= referendum.voting_end,
                Error::<T>::ReferendumVotingEnded
            );

            // Check not already voted
            ensure!(
                !ReferendumVotes::<T>::contains_key(referendum_id, &who),
                Error::<T>::AlreadyVotedOnReferendum
            );

            // Validate option index
            ensure!(
                (option_index as usize) < referendum.options.len(),
                Error::<T>::InvalidOptionIndex
            );

            // Calculate voting weight
            let community_rank = CommunityRanks::<T>::get(&who);
            let pouw_contribution = PoUWContributions::<T>::get(&who);
            let weight = community_rank.saturating_add(pouw_contribution).max(1);

            // Record participation in Community pallet (Phase 6 integration)
            let _ = T::CommunityParticipation::record_vote_cast(&who);

            // Record vote
            ReferendumVotes::<T>::insert(referendum_id, &who, option_index);

            // Update vote counts
            referendum.vote_counts[option_index as usize] =
                referendum.vote_counts[option_index as usize].saturating_add(weight);
            referendum.total_votes = referendum.total_votes.saturating_add(weight);

            // Update referendum
            Referendums::<T>::insert(referendum_id, referendum);

            Self::deposit_event(Event::ReferendumVoteCast {
                referendum_id,
                voter: who,
                option_index,
                weight,
            });

            Ok(())
        }

        /// Finalize a referendum after voting period ends.
        ///
        /// Checks quorum, determines winning option, and updates status.
        /// Can be called by anyone after voting period ends.
        ///
        /// ## Parameters
        ///
        /// - `origin`: Any signed account
        /// - `referendum_id`: ID of referendum to finalize
        #[pallet::call_index(27)]
        #[pallet::weight(T::WeightInfo::finalize_referendum())]
        pub fn finalize_referendum(origin: OriginFor<T>, referendum_id: u32) -> DispatchResult {
            let _who = ensure_signed(origin)?;

            // Get referendum
            let mut referendum =
                Referendums::<T>::get(referendum_id).ok_or(Error::<T>::ReferendumNotFound)?;

            // Check not already finalized
            ensure!(
                referendum.status == ReferendumStatus::Active,
                Error::<T>::ReferendumAlreadyFinalized
            );

            // Check voting period ended
            let current_block = frame_system::Pallet::<T>::block_number();
            ensure!(
                current_block > referendum.voting_end,
                Error::<T>::VotingPeriodNotEnded
            );

            // Calculate participation percentage (capped at 100 to prevent u8 wrap)
            let eligible_voters = ReferendumEligibleVoters::<T>::get(referendum_id);
            let participation_percentage = (referendum.total_votes as u64 * 100)
                .checked_div(eligible_voters as u64)
                .unwrap_or(0)
                .min(100) as u8;

            // Check quorum
            if participation_percentage >= referendum.quorum_percentage {
                // Find winning option (highest vote count)
                let mut winning_index = 0u8;
                let mut max_votes = 0u32;
                for (idx, &votes) in referendum.vote_counts.iter().enumerate() {
                    if votes > max_votes {
                        max_votes = votes;
                        winning_index = idx as u8;
                    }
                }

                referendum.status = ReferendumStatus::Passed;
                referendum.winning_option = Some(winning_index);

                Self::deposit_event(Event::ReferendumPassed {
                    referendum_id,
                    winning_option_index: winning_index,
                    total_votes: referendum.total_votes,
                    participation_percentage,
                });
            } else {
                // Quorum not met
                referendum.status = ReferendumStatus::Failed;

                Self::deposit_event(Event::ReferendumFailed {
                    referendum_id,
                    total_votes: referendum.total_votes,
                    participation_percentage,
                    required_quorum: referendum.quorum_percentage,
                });
            }

            // Update referendum
            Referendums::<T>::insert(referendum_id, referendum);

            Ok(())
        }

        // ===== PHASE 5: EXECUTION LAYER EXTRINSICS =====

        /// Execute an approved proposal's on-chain action.
        ///
        /// After a proposal is approved through voting, this extrinsic triggers the
        /// actual on-chain execution of the proposed action. Actions can include:
        /// - **TreasuryTransfer**: Send DALLA from governance treasury to recipient
        /// - **ParameterChange**: Modify governance parameters (voting thresholds, periods)
        /// - **EmergencyAction**: Execute emergency measures (pause, resume, upgrade)
        /// - **CouncilAction**: Add/remove council members, change structure
        ///
        /// Execution is permanent and cannot be undone. Only approved proposals with
        /// defined actions can be executed. The executor must be a council member.
        ///
        /// ## Complexity
        /// - **Reads**: 5 (Proposal, execution status, action verification, treasury)
        /// - **Writes**: 3 (Update proposal status, mark executed, perform action)
        /// - **Weight**: 50M computational + 5 reads + 3 writes (varies by action type)
        ///
        /// ## Parameters
        ///
        /// - `origin`: Signed origin of executor (must be council member)
        /// - `proposal_id`: ID of the approved proposal to execute
        ///
        /// ## Execution Safety
        ///
        /// Multiple safety checks prevent double-execution and invalid execution:
        /// 1. Verify proposal exists
        /// 2. Check not already executed (via proposal flag and storage)
        /// 3. Verify proposal status is Approved
        /// 4. Verify action is defined
        /// 5. Execute action with rollback on failure
        /// 6. Mark as executed atomically
        ///
        /// ## Action Types
        ///
        /// | Action Type | Description | Requirements |
        /// |-------------|-------------|--------------|
        /// | TreasuryTransfer | Send DALLA from treasury | Sufficient balance |
        /// | ParameterChange | Update governance params | Valid parameter & value |
        /// | EmergencyAction | Emergency operations | Root or FSC origin |
        /// | CouncilAction | Council changes | Council consensus |
        ///
        /// ## Emits
        ///
        /// - `ProposalExecuted`: When proposal action is successfully executed
        ///
        /// ## Errors
        ///
        /// - `ProposalNotFound`: Invalid proposal ID
        /// - `AlreadyExecuted`: Proposal has already been executed
        /// - `ProposalNotApproved`: Proposal not yet approved by voting
        /// - `NoActionDefined`: Proposal has no executable action
        /// - `InsufficientTreasuryBalance`: Treasury lacks funds for transfer
        /// - `InvalidParameterValue`: Parameter change value out of valid range
        ///
        /// ## Example
        ///
        /// ```rust,ignore
        /// // Execute approved treasury spending proposal
        /// // (Proposal 42 was approved with 70% yes votes)
        /// let result = Governance::execute_proposal(
        ///     Origin::signed(council_member), // Must be council member
        ///     42, // proposal_id
        /// );
        ///
        /// // If action was TreasuryTransfer { recipient: alice, amount: 50_000 DALLA }
        /// // -> Alice receives 50,000 DALLA from governance treasury
        /// // -> Proposal marked as executed
        /// // -> ProposalExecuted event emitted
        /// ```
        #[pallet::call_index(13)]
        #[pallet::weight(T::WeightInfo::execute_proposal())]
        pub fn execute_proposal(origin: OriginFor<T>, proposal_id: u32) -> DispatchResult {
            let who = ensure_signed(origin)?;

            // Only council members can execute approved proposals
            ensure!(Self::is_council_member(&who), Error::<T>::NotCouncilMember);

            // Get proposal
            let mut proposal =
                Proposals::<T>::get(proposal_id).ok_or(Error::<T>::ProposalNotFound)?;

            // Check if already executed FIRST (before checking approval)
            ensure!(proposal.executed_at.is_none(), Error::<T>::AlreadyExecuted);

            // Double-check via storage
            ensure!(
                !ExecutedProposals::<T>::contains_key(proposal_id),
                Error::<T>::AlreadyExecuted
            );

            // Ensure proposal is approved
            ensure!(
                proposal.status == ProposalStatus::Approved,
                Error::<T>::ProposalNotApproved
            );

            // Enforce enactment delay: the proposal may not be executed before its scheduled block
            if let Some(enact_at) = ProposalEnactmentBlock::<T>::get(proposal_id) {
                ensure!(
                    frame_system::Pallet::<T>::block_number() >= enact_at,
                    Error::<T>::EnactmentDelayNotPassed
                );
            }

            // Phase 6A: Constitutional proposals require both houses to have independently
            // ratified via `ratify_constitutional_proposal` before execution proceeds.
            if proposal.proposal_type == ProposalType::Constitutional {
                let (tech, gov) = ConstitutionalRatifications::<T>::get(proposal_id);
                ensure!(tech && gov, Error::<T>::ConstitutionalRatificationRequired);
            }

            // Get action or fail
            let action = proposal.action.clone().ok_or(Error::<T>::NoActionDefined)?;

            // Execute the action based on type
            Self::execute_action(&action, proposal_id)?;

            // Mark proposal as executed
            let current_block = frame_system::Pallet::<T>::block_number();
            proposal.status = ProposalStatus::Executed;
            proposal.executed_at = Some(current_block);

            // Update storage
            Proposals::<T>::insert(proposal_id, proposal);
            ExecutedProposals::<T>::insert(proposal_id, current_block);

            // Get action type index for event
            let action_type = Self::get_action_type_index(&action);

            Self::deposit_event(Event::ProposalExecuted {
                proposal_id,
                executor: who,
                action_type,
            });

            Ok(())
        }

        // ===== PHASE 6: COUNCIL ELECTION SYSTEM EXTRINSICS =====

        /// Start a district council election
        #[pallet::call_index(14)]
        #[pallet::weight(T::WeightInfo::start_district_election())]
        pub fn start_district_election(
            origin: OriginFor<T>,
            district_index: u8,
            seats: u32,
            registration_period_blocks: u32,
            voting_period_blocks: u32,
        ) -> DispatchResult {
            ensure_root(origin)?;

            // Convert district index
            let district = match district_index {
                0 => BelizeDistrict::Belize,
                1 => BelizeDistrict::Cayo,
                2 => BelizeDistrict::Corozal,
                3 => BelizeDistrict::OrangeWalk,
                4 => BelizeDistrict::StannCreek,
                5 => BelizeDistrict::Toledo,
                _ => return Err(Error::<T>::InvalidDistrict.into()),
            };

            // Verify seat allocation doesn't exceed district limit
            ensure!(
                seats <= district.seat_allocation(),
                Error::<T>::InvalidDistrict
            );

            // Ensure no election is still running for this district.
            //
            // A finalized or cancelled election is history, not a lock. Requiring
            // the key to be absent outright made each district single-use: there
            // are six districts, so the chain allowed six elections in total and
            // the council could never be re-elected. The previous election's id is
            // its start block, and candidates are keyed by
            // `(election_id, account)`, so overwriting the record loses only its
            // queryable copy — the outcome lives in `DistrictRepresentation`,
            // `CouncilMembers` and the `DistrictElectionFinalized` event.
            if let Some(existing) = DistrictElections::<T>::get(district) {
                ensure!(
                    matches!(
                        existing.status,
                        ElectionStatus::Finalized | ElectionStatus::Cancelled
                    ),
                    Error::<T>::ElectionAlreadyActive
                );
            }

            // Calculate election timeline
            let current_block = frame_system::Pallet::<T>::block_number();
            let current_u64: u64 = TryInto::<u64>::try_into(current_block).unwrap_or(0);
            let reg_end_u64 = current_u64.saturating_add(registration_period_blocks.into());
            // SAFETY(saturated_into): value derived from u32 block number arithmetic in u64; fits in BlockNumberFor<T> (runtime uses u32 block numbers)
            let registration_end: BlockNumberFor<T> = reg_end_u64.saturated_into();
            let voting_start = registration_end;
            let voting_end_u64 = reg_end_u64.saturating_add(voting_period_blocks.into());
            // SAFETY(saturated_into): value derived from u32 block number arithmetic in u64; fits in BlockNumberFor<T> (runtime uses u32 block numbers)
            let voting_end: BlockNumberFor<T> = voting_end_u64.saturated_into();

            // Create election
            //
            // The id is a counter, not the start block. `ElectionCandidates` is
            // keyed by `(election_id, account)`, so two districts started in the
            // same block used to share an id and therefore a candidate pool —
            // finalizing the second district awarded its seats to candidates who
            // had registered in the first. The counter is seeded from the current
            // block the first time it is used, which keeps new ids above any id
            // minted by the old `id == start block` rule.
            let election_id = Self::next_election_id(current_block);
            let election = Election {
                id: election_id,
                district,
                seats,
                registration_end,
                voting_start,
                voting_end,
                status: ElectionStatus::Registration,
                total_votes: 0,
            };

            // Store election
            DistrictElections::<T>::insert(district, election);

            Self::deposit_event(Event::DistrictElectionStarted {
                election_id,
                district_index,
                seats,
                registration_end,
                voting_end,
            });

            Ok(())
        }

        /// Register as a candidate in a district election
        #[pallet::call_index(15)]
        #[pallet::weight(T::WeightInfo::register_candidate())]
        pub fn register_candidate(
            origin: OriginFor<T>,
            district_index: u8,
            platform: Vec<u8>,
        ) -> DispatchResult {
            let who = ensure_signed(origin)?;

            // Check compliance
            ensure!(
                T::ComplianceProvider::can_participate_in_governance(&who),
                Error::<T>::InsufficientCompliance
            );

            // Convert district index
            let district = match district_index {
                0 => BelizeDistrict::Belize,
                1 => BelizeDistrict::Cayo,
                2 => BelizeDistrict::Corozal,
                3 => BelizeDistrict::OrangeWalk,
                4 => BelizeDistrict::StannCreek,
                5 => BelizeDistrict::Toledo,
                _ => return Err(Error::<T>::InvalidDistrict.into()),
            };

            // Get election
            let mut election =
                DistrictElections::<T>::get(district).ok_or(Error::<T>::ElectionNotFound)?;

            // Verify registration phase
            ensure!(
                election.status == ElectionStatus::Registration,
                Error::<T>::NotInRegistrationPhase
            );

            // Verify registration period not ended
            let current_block = frame_system::Pallet::<T>::block_number();
            ensure!(
                current_block < election.registration_end,
                Error::<T>::NotInRegistrationPhase
            );

            // Check if already registered
            ensure!(
                !ElectionCandidates::<T>::contains_key(election.id, &who),
                Error::<T>::CandidateAlreadyRegistered
            );

            // Enforce maximum candidate limit per election
            let candidate_count = ElectionCandidates::<T>::iter_prefix(election.id).count() as u32;
            ensure!(
                candidate_count < T::MaxCandidatesPerElection::get(),
                Error::<T>::TooManyCandidates
            );

            // Convert platform to BoundedVec
            let bounded_platform: BoundedVec<u8, ConstU32<512>> = platform
                .try_into()
                .map_err(|_| Error::<T>::PlatformTooLong)?;

            // Create candidate
            let candidate = ElectionCandidate {
                account: who.clone(),
                district,
                election_id: election.id,
                platform: bounded_platform,
                votes: 0,
                registered_at: current_block,
            };

            // Store candidate
            ElectionCandidates::<T>::insert(election.id, &who, candidate);

            // Transition to voting if registration period ended
            if current_block >= election.registration_end {
                election.status = ElectionStatus::Voting;
                DistrictElections::<T>::insert(district, election.clone());
            }

            Self::deposit_event(Event::CandidateRegistered {
                election_id: election.id,
                candidate: who,
                district_index,
            });

            Ok(())
        }

        /// Vote in a district election
        #[pallet::call_index(16)]
        #[pallet::weight(T::WeightInfo::vote_in_district_election())]
        pub fn vote_in_district_election(
            origin: OriginFor<T>,
            district_index: u8,
            candidate: T::AccountId,
        ) -> DispatchResult {
            let who = ensure_signed(origin)?;

            // Check compliance
            ensure!(
                T::ComplianceProvider::can_participate_in_governance(&who),
                Error::<T>::InsufficientCompliance
            );

            // Convert district index
            let district = match district_index {
                0 => BelizeDistrict::Belize,
                1 => BelizeDistrict::Cayo,
                2 => BelizeDistrict::Corozal,
                3 => BelizeDistrict::OrangeWalk,
                4 => BelizeDistrict::StannCreek,
                5 => BelizeDistrict::Toledo,
                _ => return Err(Error::<T>::InvalidDistrict.into()),
            };

            // Get election
            let mut election =
                DistrictElections::<T>::get(district).ok_or(Error::<T>::ElectionNotFound)?;

            // Transition to voting if needed
            let current_block = frame_system::Pallet::<T>::block_number();
            if election.status == ElectionStatus::Registration
                && current_block >= election.voting_start
            {
                election.status = ElectionStatus::Voting;
            }

            // Verify voting phase
            ensure!(
                election.status == ElectionStatus::Voting,
                Error::<T>::NotInVotingPhase
            );

            // Verify within voting period
            ensure!(
                current_block >= election.voting_start && current_block < election.voting_end,
                Error::<T>::NotInVotingPhase
            );

            // Check if already voted
            ensure!(
                !ElectionVotes::<T>::contains_key(election.id, &who),
                Error::<T>::AlreadyVotedInDistrictElection
            );

            // Verify candidate exists
            let mut candidate_info = ElectionCandidates::<T>::get(election.id, &candidate)
                .ok_or(Error::<T>::CandidateNotFound)?;

            // Record vote
            ElectionVotes::<T>::insert(election.id, &who, &candidate);

            // Update candidate vote count
            candidate_info.votes = candidate_info.votes.saturating_add(1);
            ElectionCandidates::<T>::insert(election.id, &candidate, candidate_info);

            // Update election total votes
            election.total_votes = election.total_votes.saturating_add(1);
            DistrictElections::<T>::insert(district, election.clone());

            Self::deposit_event(Event::ElectionVoteCast {
                election_id: election.id,
                voter: who,
                candidate,
                district_index,
            });

            Ok(())
        }

        /// Finalize a district election and assign council seats
        #[pallet::call_index(17)]
        // DOS-015 FIX: benchmarked at the worst case — every seat iterates,
        // sorts and seats up to MaxCandidatesPerElection (200) candidates.
        #[pallet::weight(T::WeightInfo::finalize_district_election())]
        pub fn finalize_district_election(
            origin: OriginFor<T>,
            district_index: u8,
        ) -> DispatchResult {
            ensure_root(origin)?;

            // Convert district index
            let district = match district_index {
                0 => BelizeDistrict::Belize,
                1 => BelizeDistrict::Cayo,
                2 => BelizeDistrict::Corozal,
                3 => BelizeDistrict::OrangeWalk,
                4 => BelizeDistrict::StannCreek,
                5 => BelizeDistrict::Toledo,
                _ => return Err(Error::<T>::InvalidDistrict.into()),
            };

            // Get election
            let mut election =
                DistrictElections::<T>::get(district).ok_or(Error::<T>::ElectionNotFound)?;

            // Verify voting period ended
            let current_block = frame_system::Pallet::<T>::block_number();
            ensure!(
                current_block >= election.voting_end,
                Error::<T>::VotingPeriodNotEnded
            );

            // Verify not already finalized
            ensure!(
                election.status != ElectionStatus::Finalized,
                Error::<T>::ElectionAlreadyFinalized
            );

            // Get all candidates for this election (bounded by MaxCandidatesPerElection)
            let max_candidates = T::MaxCandidatesPerElection::get() as usize;
            let mut candidates: Vec<(T::AccountId, u32)> =
                ElectionCandidates::<T>::iter_prefix(election.id)
                    .take(max_candidates)
                    .map(|(account, info)| (account, info.votes))
                    .collect();

            // Sort by votes (descending)
            candidates.sort_by_key(|a| core::cmp::Reverse(a.1));

            // Take top N candidates based on seat count
            let winners: Vec<T::AccountId> = candidates
                .iter()
                .take(election.seats as usize)
                .map(|(account, _)| account.clone())
                .collect();

            // Verify we have winners
            ensure!(!winners.is_empty(), Error::<T>::InsufficientCandidates);

            // District elections seat `CitizenDelegate`s, so they must respect that
            // role's limit. Nothing enforced it here: a district may seat up to
            // `district.seat_allocation()` members and there are six districts, so
            // thirty delegates could sit against a role cap of three. The cap is
            // whatever `add_board_member` uses, read from the same place.
            //
            // Counted from `CouncilMembers` rather than `BoardComposition`: only
            // `add_board_member` and `remove_board_member` maintain the latter, so
            // it has never reflected delegates seated by election. Re-seating a
            // sitting delegate is not a new seat, hence the exclusion.
            let max_delegates = BoardRole::CitizenDelegate.max_count();
            let retained_delegates = CouncilMembers::<T>::iter()
                .filter(|(account, member)| {
                    member.role == BoardRole::CitizenDelegate && !winners.contains(account)
                })
                .count() as u32;
            let delegates_after_seating = retained_delegates.saturating_add(winners.len() as u32);
            ensure!(
                delegates_after_seating <= max_delegates,
                Error::<T>::BoardRoleLimitExceeded
            );

            // Calculate term end (2 years from now)
            let term_blocks: BlockNumberFor<T> = (BLOCKS_PER_YEAR * 2).into();
            let current_u64: u64 = TryInto::<u64>::try_into(current_block).unwrap_or(0);
            let term_blocks_u64: u64 = TryInto::<u64>::try_into(term_blocks).unwrap_or(0);
            let term_end_u64 = current_u64.saturating_add(term_blocks_u64);
            // SAFETY(saturated_into): value derived from u32 block number arithmetic in u64; fits in BlockNumberFor<T> (runtime uses u32 block numbers)
            let term_end: BlockNumberFor<T> = term_end_u64.saturated_into();

            // Assign council seats to winners
            let mut district_members: Vec<T::AccountId> = Vec::new();

            for winner in winners.iter() {
                // Get candidate info for vote count
                if let Some(candidate_info) = ElectionCandidates::<T>::get(election.id, winner) {
                    // Create or update council member
                    let member = CouncilMember {
                        account: winner.clone(),
                        role: BoardRole::CitizenDelegate,
                        term_end,
                        is_rotating: true,
                        community_rank: 100,
                        pouw_contribution: 0,
                        voting_weight: 100,
                        term_start: current_block,
                        votes_received: candidate_info.votes,
                        proposals_authored: 0,
                        participation_rate: 0,
                        consecutive_terms: 0,
                    };

                    CouncilMembers::<T>::insert(winner, member);
                    district_members.push(winner.clone());

                    Self::deposit_event(Event::CouncilMemberElectedFromDistrict {
                        account: winner.clone(),
                        district_index,
                        votes_received: candidate_info.votes,
                        term_end,
                    });
                }
            }

            // Update district representation
            let bounded_members: BoundedVec<T::AccountId, ConstU32<5>> =
                district_members.try_into().unwrap_or_default();
            DistrictRepresentation::<T>::insert(district, bounded_members.clone());

            // Keep the role counter in step with the seats just filled, so
            // `BoardComposition` stops disagreeing with `CouncilMembers` about how
            // many delegates are seated.
            BoardComposition::<T>::insert(BoardRole::CitizenDelegate, delegates_after_seating);

            // Mark election as finalized
            election.status = ElectionStatus::Finalized;
            DistrictElections::<T>::insert(district, election.clone());

            Self::deposit_event(Event::DistrictElectionFinalized {
                election_id: election.id,
                district_index,
                winners: bounded_members,
                total_votes: election.total_votes,
            });

            Ok(())
        }

        // ===== PHASE 7: ADVANCED FEATURES EXTRINSICS =====

        /// Delegate voting power to a trusted representative.
        ///
        /// Enables liquid democracy by allowing voters to delegate their voting power
        /// to another account they trust. The delegate can then vote on their behalf
        /// for all proposals. Delegation can be revoked at any time and expires
        /// automatically after a specified period (default 1 year).
        ///
        /// This enables:
        /// - **Liquid Democracy**: Citizens can delegate to domain experts
        /// - **Participation Scaling**: Voters delegate when busy, vote directly when engaged
        /// - **Trust Networks**: Build networks of trusted representatives
        /// - **Observer Participation**: Basic KYC accounts can participate via delegation
        ///
        /// ## Complexity
        /// - **Reads**: 2 (Check existing delegation, delegate's current delegators)
        /// - **Writes**: 2 (Store delegation, update delegate's receiver list)
        /// - **Weight**: 25M computational + 2 reads + 2 writes
        ///
        /// ## Parameters
        ///
        /// - `origin`: Signed origin of the delegator (requires Basic KYC or higher)
        /// - `delegate`: Account to receive voting power (should have Contributor tier for voting)
        /// - `expires_at`: Optional expiry block (default: current_block + 5,256,000 = 1 year)
        ///
        /// ## Delegation Limits
        ///
        /// - **Max Delegators per Delegate**: 100 (prevents centralization)
        /// - **Default Expiry**: 1 year (5,256,000 blocks ≈ 12 months at 6s/block)
        /// - **Self-Delegation**: Not allowed
        /// - **Revocation**: Can revoke at any time via `revoke_delegation()`
        ///
        /// ## Voting Weight Calculation
        ///
        /// When delegate votes, their weight includes all delegators:
        /// ```text
        /// delegate_total_weight = delegate_base_weight + count_of_active_delegators
        /// ```
        ///
        /// ## Emits
        ///
        /// - `VoteDelegationCreated`: When delegation is successfully established
        ///
        /// ## Errors
        ///
        /// - `CannotDelegateToSelf`: Attempting to delegate to own account
        /// - `DelegationAlreadyExists`: Delegator already has an active delegation
        /// - `TooManyDelegators`: Delegate already has 100 delegators (max limit)
        ///
        /// ## Example
        ///
        /// ```rust,ignore
        /// // Delegate voting power to trusted expert for 6 months
        /// let six_months = current_block + 2_628_000; // ~6 months
        /// let result = Governance::delegate_vote(
        ///     Origin::signed(alice),
        ///     expert_account.clone(), // Trusted delegate
        ///     Some(six_months), // Custom expiry
        /// );
        ///
        /// // Alice's voting power now added to expert_account's weight
        /// // Alice can still revoke at any time
        /// ```
        #[pallet::call_index(18)]
        #[pallet::weight(T::WeightInfo::delegate_vote())]
        pub fn delegate_vote(
            origin: OriginFor<T>,
            delegate: T::AccountId,
            expires_at: Option<BlockNumberFor<T>>,
        ) -> DispatchResult {
            let delegator = ensure_signed(origin)?;

            // M48 FIX: Check compliance/KYC requirements for both delegator and delegate
            ensure!(
                T::ComplianceProvider::can_participate_in_governance(&delegator),
                Error::<T>::InsufficientCompliance
            );
            ensure!(
                T::ComplianceProvider::can_participate_in_governance(&delegate),
                Error::<T>::InsufficientCompliance
            );

            // Cannot delegate to self
            ensure!(delegator != delegate, Error::<T>::CannotDelegateToSelf);

            // Check if delegation already exists
            ensure!(
                !VoteDelegations::<T>::contains_key(&delegator),
                Error::<T>::DelegationAlreadyExists
            );

            // Check delegate's delegator count
            let mut receivers = DelegationReceivers::<T>::get(&delegate);
            ensure!(
                receivers.len() < MAX_DELEGATION_RECEIVERS,
                Error::<T>::TooManyDelegators
            );

            let current_block = frame_system::Pallet::<T>::block_number();
            let expires_at_final = expires_at.unwrap_or_else(|| {
                // Default: 1 year (5,256,000 blocks)
                let current_u64: u64 = TryInto::<u64>::try_into(current_block).unwrap_or(0);
                let expiry_u64 = current_u64.saturating_add(BLOCKS_PER_YEAR as u64);
                // SAFETY(saturated_into): value derived from u32 block number arithmetic in u64; fits in BlockNumberFor<T> (runtime uses u32 block numbers)
                expiry_u64.saturated_into()
            });

            // Create delegation
            let delegation = VoteDelegation {
                delegator: delegator.clone(),
                delegate: delegate.clone(),
                created_at: current_block,
                expires_at: expires_at_final,
                is_active: true,
            };

            VoteDelegations::<T>::insert(&delegator, delegation);

            // Add to receiver list
            receivers
                .try_push(delegator.clone())
                .map_err(|_| Error::<T>::TooManyDelegators)?;
            DelegationReceivers::<T>::insert(&delegate, receivers);

            Self::deposit_event(Event::VoteDelegationCreated {
                delegator,
                delegate,
                expires_at: Some(expires_at_final),
            });

            Ok(())
        }

        /// Revoke vote delegation
        #[pallet::call_index(19)]
        #[pallet::weight(T::WeightInfo::revoke_delegation())]
        pub fn revoke_delegation(origin: OriginFor<T>) -> DispatchResult {
            let delegator = ensure_signed(origin)?;

            // Get existing delegation
            let delegation =
                VoteDelegations::<T>::get(&delegator).ok_or(Error::<T>::NoDelegationFound)?;

            let delegate = delegation.delegate.clone();

            // Remove delegation
            VoteDelegations::<T>::remove(&delegator);

            // Remove from receiver list
            let mut receivers = DelegationReceivers::<T>::get(&delegate);
            receivers.retain(|acc| acc != &delegator);
            DelegationReceivers::<T>::insert(&delegate, receivers);

            Self::deposit_event(Event::VoteDelegationRevoked {
                delegator,
                delegate,
            });

            Ok(())
        }

        /// Amend a proposal (only by original proposer before voting ends)
        #[pallet::call_index(20)]
        #[pallet::weight(T::WeightInfo::amend_proposal())]
        pub fn amend_proposal(
            origin: OriginFor<T>,
            proposal_id: u32,
            new_title: Option<BoundedVec<u8, ConstU32<256>>>,
            new_description: Option<BoundedVec<u8, ConstU32<1024>>>,
        ) -> DispatchResult {
            let proposer = ensure_signed(origin)?;

            // Get proposal
            let mut proposal =
                Proposals::<T>::get(proposal_id).ok_or(Error::<T>::ProposalNotFound)?;

            // Verify proposer is author
            ensure!(proposal.proposer == proposer, Error::<T>::NotProposalAuthor);

            // Verify voting hasn't started
            let current_block = frame_system::Pallet::<T>::block_number();
            ensure!(
                current_block < proposal.voting_start,
                Error::<T>::CannotAmendAfterVoting
            );

            // Check if amendment already exists
            ensure!(
                !ProposalAmendments::<T>::contains_key(proposal_id),
                Error::<T>::AmendmentAlreadyExists
            );

            // At least one field must be provided
            ensure!(
                new_title.is_some() || new_description.is_some(),
                Error::<T>::NoAmendmentProvided
            );

            // Create amendment record
            let amendment = ProposalAmendment {
                proposal_id,
                new_title: new_title.clone(),
                new_description: new_description.clone(),
                proposed_at: current_block,
                is_applied: false,
            };

            ProposalAmendments::<T>::insert(proposal_id, amendment);

            // Apply amendments to proposal
            if let Some(title) = new_title {
                proposal.title = title;
            }
            if let Some(description) = new_description {
                proposal.description = description;
            }

            Proposals::<T>::insert(proposal_id, proposal);

            Self::deposit_event(Event::ProposalAmendmentSubmitted {
                proposal_id,
                proposer,
            });

            Ok(())
        }

        /// Claim participation rewards
        #[pallet::call_index(21)]
        // DOS-004 FIX: benchmarked at the worst case — 50-entry bounded scan.
        #[pallet::weight(T::WeightInfo::claim_participation_reward())]
        pub fn claim_participation_reward(origin: OriginFor<T>, reward_type: u8) -> DispatchResult {
            let claimer = ensure_signed(origin)?;

            // Same compliance and behavior-flag gates as `cast_vote`.
            ensure!(
                T::ComplianceProvider::can_participate_in_governance(&claimer),
                Error::<T>::InsufficientCompliance
            );
            ensure!(
                !T::BehaviorFlags::has_active_flag(&claimer),
                Error::<T>::BehaviorCooldownActive
            );

            // Determine reward amount based on type
            // 0 = Vote (10 DALLA)
            // 1 = Proposal (100 DALLA)
            // 2 = Council (500 DALLA/month)
            let reward_amount: BalanceOf<T> = match reward_type {
                0 => {
                    // Vote reward - check if voted on any proposal (bounded scan)
                    let next_id = NextProposalId::<T>::get();
                    let max_check = next_id.min(50);
                    let has_voted =
                        (0..max_check).any(|pid| Votes::<T>::contains_key(pid, &claimer));
                    ensure!(has_voted, Error::<T>::NoRewardAvailable);
                    // SAFETY(saturated_into): constant 10_000_000_000_000 fits in BalanceOf<T> (u128 on standard runtimes)
                    10_000_000_000_000u128.saturated_into() // 10 DALLA (12 decimals)
                }
                1 => {
                    // Proposal reward - check if authored
                    // SECURITY: Bounded iteration prevents DoS via storage bloat (§1.7 / DOS-004)
                    // 50 is a practical bound — recent proposals only.
                    let has_proposed = Proposals::<T>::iter()
                        .take(50)
                        .any(|(_, prop)| prop.proposer == claimer);
                    ensure!(has_proposed, Error::<T>::NoRewardAvailable);
                    // SAFETY(saturated_into): constant 100_000_000_000_000 fits in BalanceOf<T> (u128 on standard runtimes)
                    100_000_000_000_000u128.saturated_into() // 100 DALLA
                }
                2 => {
                    // Council reward - check if council member
                    ensure!(
                        CouncilMembers::<T>::contains_key(&claimer),
                        Error::<T>::NoRewardAvailable
                    );
                    // SAFETY(saturated_into): constant 500_000_000_000_000 fits in BalanceOf<T> (u128 on standard runtimes)
                    500_000_000_000_000u128.saturated_into() // 500 DALLA
                }
                _ => return Err(Error::<T>::InvalidPriority.into()),
            };

            // Check if already claimed this type (H-26: per reward_type)
            let claimed = RewardsClaimed::<T>::get(&claimer, reward_type);
            ensure!(claimed == Zero::zero(), Error::<T>::RewardAlreadyClaimed);

            // Transfer DALLA tokens from treasury to claimer
            // Treasury is managed by the governance pallet and funded through:
            // 1. Transaction fees (collected by pallet-economy)
            // 2. Treasury proposals (approved by council)
            // 3. Initial endowment at genesis
            let treasury_account = Self::account_id();

            // Ensure treasury has sufficient balance
            let treasury_balance = T::Currency::free_balance(&treasury_account);
            ensure!(
                treasury_balance >= reward_amount,
                Error::<T>::InsufficientTreasuryForRewards
            );

            // Transfer reward from treasury to claimer
            T::Currency::transfer(
                &treasury_account,
                &claimer,
                reward_amount,
                ExistenceRequirement::KeepAlive,
            )?;

            // Record claim (H-26: per reward_type)
            RewardsClaimed::<T>::insert(&claimer, reward_type, reward_amount);

            let total_distributed = TotalRewardsDistributed::<T>::get();
            TotalRewardsDistributed::<T>::put(total_distributed.saturating_add(reward_amount));

            Self::deposit_event(Event::RewardClaimed {
                account: claimer,
                reward_type,
                // SAFETY(saturated_into): BalanceOf<T> → u128 is lossless on standard runtimes (Balance is u128)
                amount: reward_amount.saturated_into(),
            });

            Ok(())
        }

        /// Set proposal priority (admin function)
        #[pallet::call_index(22)]
        #[pallet::weight(T::WeightInfo::set_proposal_priority())]
        pub fn set_proposal_priority(
            origin: OriginFor<T>,
            proposal_id: u32,
            priority: u8,
        ) -> DispatchResult {
            ensure_root(origin)?;

            // Validate priority (1-4)
            ensure!((1..=4).contains(&priority), Error::<T>::InvalidPriority);

            // Verify proposal exists
            ensure!(
                Proposals::<T>::contains_key(proposal_id),
                Error::<T>::ProposalNotFound
            );

            let priority_enum = match priority {
                1 => ProposalPriority::Low,
                2 => ProposalPriority::Normal,
                3 => ProposalPriority::High,
                4 => ProposalPriority::Critical,
                _ => return Err(Error::<T>::InvalidPriority.into()),
            };

            // Get or create queue for this priority
            let mut queue = ProposalQueue::<T>::get(priority_enum);

            // Check if queue is full
            ensure!(queue.len() < 50, Error::<T>::PriorityQueueFull);

            // Add to queue if not already present
            if !queue.contains(&proposal_id) {
                queue
                    .try_push(proposal_id)
                    .map_err(|_| Error::<T>::PriorityQueueFull)?;
                ProposalQueue::<T>::insert(priority_enum, queue);
            }

            Self::deposit_event(Event::ProposalQueuedWithPriority {
                proposal_id,
                priority_index: priority,
            });

            Ok(())
        }

        // ===== TREASURY MANAGEMENT EXTRINSICS =====

        /// Allocate budget to a district for the fiscal year.
        ///
        /// Creates or updates the district budget allocation. Only authorized
        /// accounts (Root, FSC, or Foundation Board) can allocate budgets.
        ///
        /// ## Parameters
        ///
        /// - `origin`: Root or authorized governance account
        /// - `district_index`: District identifier (0-5)
        /// - `amount`: Budget amount in DALLA (12 decimals)
        /// - `fiscal_year_blocks`: Duration of fiscal year in blocks
        #[pallet::call_index(28)]
        #[pallet::weight(T::WeightInfo::allocate_district_budget())]
        pub fn allocate_district_budget(
            origin: OriginFor<T>,
            district_index: u8,
            amount: BalanceOf<T>,
            fiscal_year_blocks: u32,
        ) -> DispatchResult {
            ensure_root(origin)?;

            // Validate district index and convert
            let district =
                BelizeDistrict::from_index(district_index).ok_or(Error::<T>::InvalidDistrict)?;

            // Validate fiscal year period
            ensure!(fiscal_year_blocks > 0, Error::<T>::InvalidFiscalYearPeriod);

            let current_block = <frame_system::Pallet<T>>::block_number();
            let fiscal_year_end = current_block + fiscal_year_blocks.into();

            // Check if budget already exists and is active
            if let Some(existing) = DistrictBudgets::<T>::get(district) {
                ensure!(!existing.is_active, Error::<T>::DistrictBudgetAlreadyExists);
            }

            // Create new budget
            let budget = DistrictBudget {
                district,
                allocated: amount,
                spent: Zero::zero(),
                proposals_funded: BoundedVec::default(),
                fiscal_year_start: current_block,
                fiscal_year_end,
                is_active: true,
            };

            DistrictBudgets::<T>::insert(district, budget);

            Self::deposit_event(Event::DistrictBudgetAllocated {
                district_index,
                amount,
                fiscal_year_start: current_block,
                fiscal_year_end,
            });

            Ok(())
        }

        /// Propose a treasury spend (requires multi-sig approval for large amounts).
        ///
        /// Creates a treasury spend proposal that requires Foundation Board approval
        /// via multi-signature workflow. Approval threshold depends on amount:
        /// - < 10,000 DALLA: Immediate execution (no multi-sig)
        /// - 10,000 - 100,000 DALLA: 3-of-7 approval required
        /// - > 100,000 DALLA: 4-of-7 approval required
        ///
        /// ## Parameters
        ///
        /// - `origin`: Proposer (must be council member or FSC)
        /// - `recipient`: Account to receive funds
        /// - `amount`: Amount to transfer (12 decimals)
        /// - `description`: Justification (max 512 bytes)
        /// - `district_index`: Optional district for budget tracking
        #[pallet::call_index(29)]
        #[pallet::weight(T::WeightInfo::propose_treasury_spend())]
        pub fn propose_treasury_spend(
            origin: OriginFor<T>,
            recipient: T::AccountId,
            amount: BalanceOf<T>,
            description: Vec<u8>,
            district_index: Option<u8>,
        ) -> DispatchResult {
            let proposer = ensure_signed(origin)?;

            // Validate compliance
            ensure!(
                T::ComplianceProvider::can_participate_in_governance(&proposer),
                Error::<T>::NotCompliant
            );

            // Validate description length
            ensure!(
                description.len() <= 512,
                Error::<T>::TreasuryDescriptionTooLong
            );
            let bounded_description = BoundedVec::try_from(description)
                .map_err(|_| Error::<T>::TreasuryDescriptionTooLong)?;

            // Convert district index if provided
            let district = if let Some(idx) = district_index {
                Some(BelizeDistrict::from_index(idx).ok_or(Error::<T>::InvalidDistrict)?)
            } else {
                None
            };

            // Determine approval threshold based on amount
            // Converting amount to u128 for comparison (assuming 12 decimals)
            // SAFETY(saturated_into): BalanceOf<T> → u128 is lossless on standard runtimes (Balance is u128)
            let amount_value: u128 = amount.saturated_into();
            // At 12 decimals these bounds are 10 and 100 DALLA. (The comment
            // previously read "10K / 100K", which was off by 1000x.)
            let threshold = if amount_value < 10_000_000_000_000 {
                // < 10 DALLA
                1u8 // Single approval
            } else if amount_value < 100_000_000_000_000 {
                // < 100 DALLA
                3u8 // 3-of-7
            } else {
                4u8 // 4-of-7 for larger amounts
            };

            let current_block = <frame_system::Pallet<T>>::block_number();
            let expires_at = current_block + 432000u32.into(); // 30 days

            let proposal_id = NextTreasuryProposalId::<T>::get();
            let proposal = TreasurySpendProposal {
                id: proposal_id,
                proposer: proposer.clone(),
                recipient: recipient.clone(),
                amount,
                description: bounded_description,
                district,
                approvals: BoundedVec::default(),
                threshold,
                created_at: current_block,
                expires_at,
                executed: false,
            };

            TreasurySpendProposals::<T>::insert(proposal_id, proposal);
            NextTreasuryProposalId::<T>::put(proposal_id + 1);

            Self::deposit_event(Event::TreasurySpendProposed {
                proposal_id,
                proposer,
                recipient,
                amount,
                threshold,
            });

            Ok(())
        }

        /// Approve a treasury spend proposal (Foundation Board member signature).
        ///
        /// Foundation Board members approve treasury spend proposals. Once the
        /// required threshold is met, the proposal can be executed.
        ///
        /// ## Parameters
        ///
        /// - `origin`: Board member account
        /// - `proposal_id`: ID of treasury spend proposal
        #[pallet::call_index(30)]
        #[pallet::weight(T::WeightInfo::approve_treasury_spend())]
        pub fn approve_treasury_spend(origin: OriginFor<T>, proposal_id: u32) -> DispatchResult {
            let approver = ensure_signed(origin)?;

            // Only council members can approve treasury spends
            ensure!(
                Self::is_council_member(&approver),
                Error::<T>::NotCouncilMember
            );

            // Get proposal
            let mut proposal = TreasurySpendProposals::<T>::get(proposal_id)
                .ok_or(Error::<T>::TreasuryProposalNotFound)?;

            // Check not executed
            ensure!(
                !proposal.executed,
                Error::<T>::TreasuryProposalAlreadyExecuted
            );

            // Check not expired
            let current_block = <frame_system::Pallet<T>>::block_number();
            ensure!(
                current_block <= proposal.expires_at,
                Error::<T>::TreasuryProposalExpired
            );

            // Check not already approved by this account
            ensure!(
                !proposal.approvals.contains(&approver),
                Error::<T>::AlreadyApprovedTreasuryProposal
            );

            // Add approval
            proposal
                .approvals
                .try_push(approver.clone())
                .map_err(|_| Error::<T>::TooManyApprovals)?;

            let approvals_count = proposal.approvals.len() as u8;

            TreasurySpendProposals::<T>::insert(proposal_id, proposal.clone());

            Self::deposit_event(Event::TreasurySpendApproved {
                proposal_id,
                approver,
                approvals_count,
                threshold: proposal.threshold,
            });

            Ok(())
        }

        /// Execute an approved treasury spend proposal.
        ///
        /// Once the required approval threshold is met, any account can execute
        /// the treasury spend. Funds are transferred from national treasury or
        /// district budget (if specified).
        ///
        /// ## Parameters
        ///
        /// - `origin`: Any signed account
        /// - `proposal_id`: ID of approved treasury spend proposal
        #[pallet::call_index(31)]
        #[pallet::weight(T::WeightInfo::execute_treasury_proposal())]
        pub fn execute_treasury_proposal(origin: OriginFor<T>, proposal_id: u32) -> DispatchResult {
            let _executor = ensure_signed(origin)?;

            // Get proposal
            let mut proposal = TreasurySpendProposals::<T>::get(proposal_id)
                .ok_or(Error::<T>::TreasuryProposalNotFound)?;

            // Check not executed
            ensure!(
                !proposal.executed,
                Error::<T>::TreasuryProposalAlreadyExecuted
            );

            // Check not expired
            let current_block = <frame_system::Pallet<T>>::block_number();
            ensure!(
                current_block <= proposal.expires_at,
                Error::<T>::TreasuryProposalExpired
            );

            // Check approval threshold met
            let approvals_count = proposal.approvals.len() as u8;
            ensure!(
                approvals_count >= proposal.threshold,
                Error::<T>::InsufficientTreasuryApprovals
            );

            // If district specified, deduct from district budget
            if let Some(district) = proposal.district {
                let mut budget = DistrictBudgets::<T>::get(district)
                    .ok_or(Error::<T>::DistrictBudgetNotFound)?;

                // Check sufficient budget
                ensure!(
                    budget.allocated >= budget.spent + proposal.amount,
                    Error::<T>::InsufficientDistrictBudget
                );

                // Update budget
                budget.spent += proposal.amount;
                budget
                    .proposals_funded
                    .try_push(proposal_id)
                    .map_err(|_| Error::<T>::TooManyProposals)?;

                DistrictBudgets::<T>::insert(district, budget.clone());

                Self::deposit_event(Event::DistrictBudgetSpent {
                    district_index: district.to_index(),
                    proposal_id,
                    amount: proposal.amount,
                    remaining: budget.allocated - budget.spent,
                });
            } else {
                // Deduct from national treasury
                let reserves = NationalTreasuryReserve::<T>::get();
                ensure!(
                    reserves >= proposal.amount,
                    Error::<T>::InsufficientNationalTreasury
                );
                NationalTreasuryReserve::<T>::put(reserves - proposal.amount);
            }

            // Transfer funds from governance treasury to recipient
            Self::execute_treasury_spend(&proposal.recipient, proposal.amount, proposal_id)?;

            // Mark as executed
            proposal.executed = true;
            TreasurySpendProposals::<T>::insert(proposal_id, proposal.clone());

            let district_index = proposal.district.map(|d| d.to_index());

            Self::deposit_event(Event::TreasurySpendExecuted {
                proposal_id,
                recipient: proposal.recipient,
                amount: proposal.amount,
                district_index,
            });

            Ok(())
        }

        /// Transfer budget between districts (requires Root authority).
        ///
        /// Allows reallocation of funds between district budgets with proper
        /// authorization and justification. Useful for emergency situations or
        /// adjusting allocations mid-year.
        ///
        /// ## Parameters
        ///
        /// - `origin`: Root authority
        /// - `from_district_index`: Source district (0-5)
        /// - `to_district_index`: Destination district (0-5)
        /// - `amount`: Amount to transfer
        /// - `reason`: Justification (max 256 bytes)
        #[pallet::call_index(32)]
        #[pallet::weight(T::WeightInfo::transfer_district_budget())]
        pub fn transfer_district_budget(
            origin: OriginFor<T>,
            from_district_index: u8,
            to_district_index: u8,
            amount: BalanceOf<T>,
            reason: Vec<u8>,
        ) -> DispatchResult {
            ensure_root(origin)?;

            // Validate district indices
            // Validate and convert district indices
            ensure!(
                from_district_index != to_district_index,
                Error::<T>::InvalidDistrict
            );

            let from_district = BelizeDistrict::from_index(from_district_index)
                .ok_or(Error::<T>::InvalidDistrict)?;
            let to_district =
                BelizeDistrict::from_index(to_district_index).ok_or(Error::<T>::InvalidDistrict)?;

            // Validate reason length
            ensure!(reason.len() <= 256, Error::<T>::DescriptionTooLong);
            let bounded_reason =
                BoundedVec::try_from(reason).map_err(|_| Error::<T>::DescriptionTooLong)?;

            // Get source budget
            let mut from_budget = DistrictBudgets::<T>::get(from_district)
                .ok_or(Error::<T>::DistrictBudgetNotFound)?;

            // Check sufficient unspent funds
            let available = from_budget.allocated.saturating_sub(from_budget.spent);
            ensure!(available >= amount, Error::<T>::TransferExceedsSourceBudget);

            // Get or create destination budget
            let mut to_budget = DistrictBudgets::<T>::get(to_district).unwrap_or_else(|| {
                let current_block = <frame_system::Pallet<T>>::block_number();
                DistrictBudget {
                    district: to_district,
                    allocated: Zero::zero(),
                    spent: Zero::zero(),
                    proposals_funded: BoundedVec::default(),
                    fiscal_year_start: current_block,
                    fiscal_year_end: current_block + BLOCKS_PER_YEAR.into(),
                    is_active: true,
                }
            });

            // Transfer funds
            from_budget.allocated = from_budget.allocated.saturating_sub(amount);
            to_budget.allocated = to_budget.allocated.saturating_add(amount);

            DistrictBudgets::<T>::insert(from_district, from_budget);
            DistrictBudgets::<T>::insert(to_district, to_budget);

            Self::deposit_event(Event::DistrictBudgetTransferred {
                from_district_index,
                to_district_index,
                amount,
                reason: bounded_reason,
            });

            Ok(())
        }

        // ===== Emergency Governance Procedures =====

        /// Execute fast-track emergency proposal during JaguarMode
        ///
        /// Enables immediate execution of emergency proposals when:
        /// - JaguarMode is active
        /// - Proposal has achieved super-majority (66%+)
        /// - Proposal has emergency priority
        ///
        /// # Arguments
        /// * `proposal_id` - ID of the emergency proposal to execute
        ///
        /// # Weight
        /// - Reads: 3 (JaguarMode, Proposals, CouncilMembers iteration)
        /// - Writes: 1 (Proposals update)
        #[pallet::call_index(33)]
        #[pallet::weight(T::WeightInfo::execute_emergency_proposal())]
        pub fn execute_emergency_proposal(
            origin: OriginFor<T>,
            proposal_id: u32,
        ) -> DispatchResult {
            // Only Root or Council can execute emergency proposals
            if ensure_root(origin.clone()).is_err() {
                T::CouncilOrigin::ensure_origin(origin).map_err(|_| Error::<T>::Unauthorized)?;
            }

            // Verify JaguarMode is active
            let emergency_status = JaguarMode::<T>::get().ok_or(Error::<T>::NotInEmergencyMode)?;
            ensure!(emergency_status.active, Error::<T>::NotInEmergencyMode);

            // Get proposal
            let mut proposal =
                Proposals::<T>::get(proposal_id).ok_or(Error::<T>::ProposalNotFound)?;

            // Verify proposal has emergency flag
            ensure!(proposal.is_emergency, Error::<T>::NotEmergencyProposal);

            // Verify proposal is still in voting period
            let current_block = frame_system::Pallet::<T>::block_number();
            ensure!(
                current_block <= proposal.voting_end,
                Error::<T>::EmergencyProposalExpired
            );

            // Calculate super-majority threshold (66%)
            // Use vote_tally to check approval
            let total_votes = proposal.vote_tally.ayes + proposal.vote_tally.nays;
            ensure!(total_votes > 0, Error::<T>::InsufficientSuperMajority);

            let approval_percentage = (proposal.vote_tally.ayes * 100) / total_votes;

            // Ensure super-majority achieved (66%+)
            ensure!(
                approval_percentage >= 66,
                Error::<T>::InsufficientSuperMajority
            );

            // Mark as executed
            proposal.executed_at = Some(current_block);
            proposal.status = ProposalStatus::Executed;

            // P0-16 FIX: Actually execute the proposal action (was previously
            // a no-op that only set the status without performing the action).
            if let Some(ref action) = proposal.action {
                Self::execute_action(action, proposal_id)?;
            }

            Proposals::<T>::insert(proposal_id, proposal.clone());
            ExecutedProposals::<T>::insert(proposal_id, current_block);

            // Emit event
            Self::deposit_event(Event::EmergencyProposalExecuted {
                proposal_id,
                emergency_type_index: emergency_status.emergency_type.to_index(),
                approval_percentage,
            });

            Ok(())
        }

        /// Fast-track emergency referendum during JaguarMode
        ///
        /// Reduces voting period to 3 hours (10,800 blocks) for critical decisions.
        /// Requires Root or FSC authority.
        ///
        /// # Arguments
        /// * `referendum_id` - ID of the referendum to fast-track
        ///
        /// # Weight
        /// - Reads: 2 (JaguarMode, Referendums)
        /// - Writes: 1 (Referendums update)
        #[pallet::call_index(34)]
        #[pallet::weight(T::WeightInfo::fast_track_referendum())]
        pub fn fast_track_referendum(origin: OriginFor<T>, referendum_id: u32) -> DispatchResult {
            // Only Root or Council can fast-track
            if ensure_root(origin.clone()).is_err() {
                T::CouncilOrigin::ensure_origin(origin).map_err(|_| Error::<T>::Unauthorized)?;
            }

            // Verify JaguarMode is active
            let emergency_status = JaguarMode::<T>::get().ok_or(Error::<T>::NotInEmergencyMode)?;
            ensure!(emergency_status.active, Error::<T>::NotInEmergencyMode);

            // Get referendum
            let mut referendum =
                Referendums::<T>::get(referendum_id).ok_or(Error::<T>::ReferendumNotFound)?;

            // Verify still active (not already passed/failed/cancelled)
            ensure!(
                referendum.status == ReferendumStatus::Active,
                Error::<T>::ReferendumAlreadyFinalized
            );

            let current_block = frame_system::Pallet::<T>::block_number();

            // Set fast-track deadline (3 hours = 10,800 blocks)
            let fast_track_deadline = current_block + 10_800u32.into();
            let original_deadline = referendum.voting_end;
            referendum.voting_end = fast_track_deadline;

            Referendums::<T>::insert(referendum_id, referendum);

            // Emit event
            Self::deposit_event(Event::ReferendumFastTracked {
                referendum_id,
                original_deadline,
                new_deadline: fast_track_deadline,
                emergency_type_index: emergency_status.emergency_type.to_index(),
            });

            Ok(())
        }

        /// Override proposal result during national emergency
        ///
        /// Allows Root to forcibly execute or reject proposals during crisis situations.
        /// Requires detailed justification. Should only be used in extreme circumstances.
        ///
        /// # Arguments
        /// * `proposal_id` - ID of the proposal to override
        /// * `execute` - true to force execution, false to force rejection
        /// * `justification` - Reason for emergency override
        ///
        /// # Weight
        /// - Reads: 2 (JaguarMode, Proposals)
        /// - Writes: 1 (Proposals update)
        #[pallet::call_index(35)]
        #[pallet::weight(T::WeightInfo::emergency_override_proposal())]
        pub fn emergency_override_proposal(
            origin: OriginFor<T>,
            proposal_id: u32,
            execute: bool,
            justification: Vec<u8>,
        ) -> DispatchResult {
            // Only Root can override
            ensure_root(origin)?;

            // Verify JaguarMode is active
            let emergency_status = JaguarMode::<T>::get().ok_or(Error::<T>::NotInEmergencyMode)?;
            ensure!(emergency_status.active, Error::<T>::NotInEmergencyMode);

            // Validate justification
            let bounded_justification: BoundedVec<u8, ConstU32<512>> = justification
                .try_into()
                .map_err(|_| Error::<T>::TreasuryDescriptionTooLong)?;

            // Get proposal
            let mut proposal =
                Proposals::<T>::get(proposal_id).ok_or(Error::<T>::ProposalNotFound)?;

            // Never override a proposal that has already executed.
            ensure!(proposal.executed_at.is_none(), Error::<T>::AlreadyExecuted);
            ensure!(
                !ExecutedProposals::<T>::contains_key(proposal_id),
                Error::<T>::AlreadyExecuted
            );

            let current_block = frame_system::Pallet::<T>::block_number();

            // Update proposal state based on override decision
            if execute {
                // Force execution must actually run the proposal's action.
                // Marking it Executed without doing so silently discards
                // treasury spends, parameter changes, runtime-upgrade staging
                // and emergency actions.
                let action = proposal.action.clone().ok_or(Error::<T>::NoActionDefined)?;
                Self::execute_action(&action, proposal_id)?;

                proposal.executed_at = Some(current_block);
                proposal.status = ProposalStatus::Executed;
                ExecutedProposals::<T>::insert(proposal_id, current_block);
            } else {
                proposal.status = ProposalStatus::Rejected;
            }

            Proposals::<T>::insert(proposal_id, proposal.clone());

            // Emit event
            Self::deposit_event(Event::ProposalEmergencyOverride {
                proposal_id,
                executed: execute,
                overridden_by: emergency_status.declared_by.unwrap_or([0u8; 32]),
                justification: bounded_justification,
            });

            Ok(())
        }

        /// Update a governance-controlled chain parameter.
        ///
        /// Only callable by Root (i.e., via a successful governance proposal or sudo).
        /// This allows the chain to adjust operational constants — such as term lengths,
        /// delegation limits, or reward percentages — without a full runtime upgrade.
        ///
        /// ## Parameters
        ///
        /// - `origin`: Root origin (governance proposal output)
        /// - `key`: Parameter identifier (max 32 bytes, e.g. `b"blocks_per_yr"`)
        /// - `value`: New u64 value for the parameter
        ///
        /// ## Emits
        ///
        /// - `ChainParameterUpdated`
        #[pallet::call_index(36)]
        #[pallet::weight(T::WeightInfo::update_chain_parameter())]
        pub fn update_chain_parameter(
            origin: OriginFor<T>,
            key: Vec<u8>,
            value: u64,
        ) -> DispatchResult {
            ensure_root(origin)?;

            let bounded_key: BoundedVec<u8, ConstU32<32>> = key
                .try_into()
                .map_err(|_| Error::<T>::ParameterKeyTooLong)?;

            // Phase 6B: Reject if this parameter is constitutionally locked.
            ensure!(
                !LockedParameters::<T>::get(&bounded_key),
                Error::<T>::ParameterConstitutionallyLocked
            );

            let old_value = ChainParameters::<T>::get(&bounded_key);
            ChainParameters::<T>::insert(&bounded_key, value);

            Self::deposit_event(Event::ChainParameterUpdated {
                key: bounded_key,
                old_value,
                new_value: value,
            });

            Ok(())
        }

        // ── AR-13: Commit-Reveal Voting ──────────────────────────────────────
        // These extrinsics are part of the main #[pallet::call] block above.

        /// Commit a blinded vote for a proposal (phase 1 of commit-reveal).
        ///
        /// # Parameters
        /// - `proposal_id`: The proposal to vote on.
        /// - `commitment`: `blake2_256(vote_choice_byte || salt_32_bytes)`.
        ///   `vote_choice_byte` is 0 = Aye, 1 = Nay, 2 = Abstain.
        ///   `salt_32_bytes` is a 32-byte secret chosen by the voter.
        ///
        /// # Errors
        /// - `ProposalNotFound` — unknown proposal.
        /// - `VotingPeriodNotStarted` / `VotingPeriodEnded` — outside commit window.
        /// - `VoteAlreadyCommitted` — caller already committed for this proposal.
        /// - `AlreadyVoted` — caller already revealed (recorded in `Votes`).
        ///
        /// # Events
        /// - `VoteCommitted { proposal_id, voter }`
        #[pallet::weight(T::WeightInfo::commit_vote())]
        #[pallet::call_index(37)]
        pub fn commit_vote(
            origin: OriginFor<T>,
            proposal_id: u32,
            commitment: [u8; 32],
        ) -> DispatchResult {
            let who = ensure_signed(origin)?;

            // Same compliance and behavior-flag gates as `cast_vote`; otherwise
            // a restricted or flagged account could vote via commit-reveal.
            ensure!(
                T::ComplianceProvider::can_participate_in_governance(&who),
                Error::<T>::InsufficientCompliance
            );
            ensure!(
                !T::BehaviorFlags::has_active_flag(&who),
                Error::<T>::BehaviorCooldownActive
            );

            let proposal = Self::proposals(proposal_id).ok_or(Error::<T>::ProposalNotFound)?;
            let current_block = frame_system::Pallet::<T>::block_number();

            ensure!(
                current_block >= proposal.voting_start,
                Error::<T>::VotingPeriodNotStarted
            );
            ensure!(
                current_block <= proposal.voting_end,
                Error::<T>::VotingPeriodEnded
            );

            // Guard: prevent committing if already revealed
            ensure!(
                !Votes::<T>::contains_key(proposal_id, &who),
                Error::<T>::AlreadyVoted
            );
            // Guard: one commitment per account per proposal
            ensure!(
                !VoteCommitments::<T>::contains_key(proposal_id, &who),
                Error::<T>::VoteAlreadyCommitted
            );

            VoteCommitments::<T>::insert(proposal_id, &who, commitment);

            Self::deposit_event(Event::VoteCommitted {
                proposal_id,
                voter: who,
            });
            Ok(())
        }

        /// Reveal a previously committed vote (phase 2 of commit-reveal).
        ///
        /// Verifies `blake2_256([vote_choice_byte] ++ salt) == stored_commitment`,
        /// then records the vote in `Votes` and updates the proposal tally, exactly
        /// as `cast_vote` does.
        ///
        /// # Parameters
        /// - `proposal_id`: The proposal being voted on.
        /// - `vote_choice_index`: 0 = Aye, 1 = Nay, 2 = Abstain.
        /// - `salt`: The 32-byte secret used when committing.
        /// - `conviction`: Conviction level 0–`MAX_CONVICTION`; see `cast_vote`
        ///   for the multiplier, bond and lock table. Values above the ceiling
        ///   are rejected with `InvalidConviction`.
        ///
        /// # Errors
        /// - `ProposalNotFound`, `VotingPeriodEnded`
        /// - `NoCommitmentFound` — no prior commitment exists.
        /// - `CommitmentHashMismatch` — hash does not match.
        /// - `AlreadyVoted` — vote already recorded (double-reveal guard).
        ///
        /// # Events
        /// - `VoteRevealed { proposal_id, voter, vote_index, weight }`
        #[pallet::weight(T::WeightInfo::reveal_vote())]
        #[pallet::call_index(38)]
        pub fn reveal_vote(
            origin: OriginFor<T>,
            proposal_id: u32,
            vote_choice_index: u8,
            salt: [u8; 32],
            conviction: u8,
        ) -> DispatchResult {
            let who = ensure_signed(origin)?;

            // Same compliance and behavior-flag gates as `cast_vote`; otherwise
            // a restricted or flagged account could reveal a committed vote.
            ensure!(
                T::ComplianceProvider::can_participate_in_governance(&who),
                Error::<T>::InsufficientCompliance
            );
            ensure!(
                !T::BehaviorFlags::has_active_flag(&who),
                Error::<T>::BehaviorCooldownActive
            );

            // Load stored commitment — error if none exists
            let stored_commitment = VoteCommitments::<T>::get(proposal_id, &who)
                .ok_or(Error::<T>::NoCommitmentFound)?;

            // Recompute commitment from plaintext; compare
            // Preimage: [vote_choice_byte (1)] ++ [salt (32)] = 33 bytes total
            let mut preimage = [0u8; 33];
            preimage[0] = vote_choice_index;
            preimage[1..].copy_from_slice(&salt);
            let computed = blake2_256(&preimage);
            ensure!(
                computed == stored_commitment,
                Error::<T>::CommitmentHashMismatch
            );

            // Guard against double-reveal
            ensure!(
                !Votes::<T>::contains_key(proposal_id, &who),
                Error::<T>::VoteAlreadyRevealedViaCommit
            );

            // Resolve vote choice
            let vote_choice = match vote_choice_index {
                0 => VoteChoice::Aye,
                1 => VoteChoice::Nay,
                2 => VoteChoice::Abstain,
                _ => return Err(Error::<T>::InvalidThreshold.into()),
            };

            // Same ceiling as cast_vote — a reveal must not buy more weight than
            // an open vote.
            let conviction_multiplier =
                conviction_multiplier(conviction).ok_or(Error::<T>::InvalidConviction)?;

            let mut proposal = Self::proposals(proposal_id).ok_or(Error::<T>::ProposalNotFound)?;
            let current_block = frame_system::Pallet::<T>::block_number();

            // G-1 FIX: Bound reveal window — reveals accepted only while voting is
            // open OR within one VotingPeriod after voting_end (reveal window).
            // This prevents tally mutation after finalization.
            ensure!(
                current_block >= proposal.voting_start,
                Error::<T>::VotingPeriodNotStarted
            );
            let reveal_deadline = proposal.voting_end.saturating_add(T::VotingPeriod::get());
            ensure!(
                current_block <= reveal_deadline,
                Error::<T>::VotingPeriodEnded
            );
            // Reject reveals on already-finalized proposals (accept Pending
            // or Voting — a reveal IS a vote and may be the first one cast)
            ensure!(
                proposal.status == ProposalStatus::Pending
                    || proposal.status == ProposalStatus::Voting,
                Error::<T>::ProposalNotFound
            );

            // G-2 FIX: Use full weight calculation matching cast_vote
            // (QV, stake, MaxVotingUnits, EffectiveVotingMultiplier)
            // Bond first, so the stake component sees the reduced free balance.
            Self::apply_conviction_lock(&who, conviction)?;

            let community_rank = Self::community_ranks(&who);
            let pouw_contribution = Self::pouw_contributions(&who);

            let balance_u128: u128 = T::Currency::free_balance(&who).saturated_into::<u128>();
            let stake_unit_size_u128: u128 = T::StakeUnitSize::get().saturated_into::<u128>();
            let stake_units: u128 = balance_u128.checked_div(stake_unit_size_u128).unwrap_or(0);
            let raw_stake_weight = if T::QuadraticVotingEnabled::get() {
                Self::isqrt(stake_units)
            } else {
                stake_units
            };
            let stake_weight: u32 = raw_stake_weight.min(T::MaxVotingUnits::get() as u128) as u32;

            let base_weight = community_rank
                .saturating_add(pouw_contribution)
                .saturating_add(stake_weight);

            // P1-14 FIX: Include delegated voting power, matching `cast_vote`.
            let delegation_bonus = Self::calculate_voting_power(&who).saturating_sub(1);
            let base_weight = base_weight.saturating_add(delegation_bonus);

            let conviction_weight = base_weight.saturating_mul(conviction_multiplier);

            let multiplier = EffectiveVotingMultiplier::<T>::get(&who);
            let effective_mult = if multiplier == 0 {
                100u32
            } else {
                multiplier as u32
            };
            let final_weight = conviction_weight.saturating_mul(effective_mult) / 100;

            // Track participation for the quarterly audit, matching `cast_vote`.
            AccountVoteParticipation::<T>::mutate(&who, |(eligible, voted)| {
                if *eligible == 0 && *voted == 0 {
                    *eligible = 1;
                }
                *voted = voted.saturating_add(1);
            });

            // Record vote in Votes storage
            let vote = Vote {
                vote: vote_choice.clone(),
                weight: final_weight,
                conviction,
                timestamp: current_block.saturated_into(),
            };
            Votes::<T>::insert(proposal_id, &who, vote);

            // Update tally
            match vote_choice {
                VoteChoice::Aye => {
                    proposal.vote_tally.ayes = proposal.vote_tally.ayes.saturating_add(final_weight)
                }
                VoteChoice::Nay => {
                    proposal.vote_tally.nays = proposal.vote_tally.nays.saturating_add(final_weight)
                }
                VoteChoice::Abstain => {
                    proposal.vote_tally.abstentions =
                        proposal.vote_tally.abstentions.saturating_add(final_weight)
                }
            }
            proposal.vote_tally.total_weight = proposal
                .vote_tally
                .total_weight
                .saturating_add(final_weight);
            proposal.status = ProposalStatus::Voting;
            Proposals::<T>::insert(proposal_id, proposal);

            // Remove commitment (prevent replay)
            VoteCommitments::<T>::remove(proposal_id, &who);

            // Record governance participation
            let _ = T::CommunityParticipation::record_vote_cast(&who);

            Self::deposit_event(Event::VoteRevealed {
                proposal_id,
                voter: who,
                vote_index: vote_choice_index,
                weight: final_weight,
            });
            Ok(())
        }

        // ── AR-14: Apply governance-approved runtime upgrade ─────────────────

        /// Ratify the pending runtime upgrade code hash (H-3).
        ///
        /// Members of either governance house call this to record their house's
        /// ratification of the exact hash stored in `PendingRuntimeUpgrade`. Once
        /// both houses have ratified, `apply_pending_runtime_upgrade` can be
        /// called by `RuntimeUpgradeOrigin` (council supermajority) instead of
        /// requiring `Root`.
        ///
        /// # Errors
        /// - `NotCouncilMember` — caller belongs to neither house.
        /// - `RuntimeUpgradeNotPending` — no pending hash to ratify.
        /// - `RuntimeCodeHashMismatch` — `code_hash` is not the pending hash.
        ///
        /// # Events
        /// - `RuntimeUpgradeRatified { who, code_hash, technical, governance }`
        #[pallet::weight(T::WeightInfo::ratify_runtime_upgrade())]
        #[pallet::call_index(45)]
        pub fn ratify_runtime_upgrade(origin: OriginFor<T>, code_hash: [u8; 32]) -> DispatchResult {
            let who = ensure_signed(origin)?;

            let is_technical = T::DualHouseProvider::is_technical_house_member(&who);
            let is_governance = T::DualHouseProvider::is_governance_house_member(&who);
            ensure!(is_technical || is_governance, Error::<T>::NotCouncilMember);

            // Only the pending hash can be ratified — a house cannot pre-approve
            // an upgrade that governance has not yet passed.
            let approved_hash =
                PendingRuntimeUpgrade::<T>::get().ok_or(Error::<T>::RuntimeUpgradeNotPending)?;
            ensure!(
                code_hash == approved_hash,
                Error::<T>::RuntimeCodeHashMismatch
            );

            RuntimeUpgradeRatifications::<T>::mutate(code_hash, |(technical, governance)| {
                if is_technical {
                    *technical = true;
                }
                if is_governance {
                    *governance = true;
                }
            });

            Self::deposit_event(Event::RuntimeUpgradeRatified {
                who,
                code_hash,
                technical: is_technical,
                governance: is_governance,
            });

            Ok(())
        }

        /// Apply a pending runtime upgrade that was previously approved via governance.
        ///
        /// # Flow
        /// 1. Governance passes a `RuntimeUpgrade { code_hash }` proposal →
        ///    `execute_runtime_upgrade` stores the 32-byte hash in
        ///    `PendingRuntimeUpgrade`.
        /// 2. Both houses ratify that exact hash via `ratify_runtime_upgrade`.
        /// 3. `RuntimeUpgradeOrigin` (council supermajority) calls this extrinsic
        ///    with the actual WASM blob.
        /// 4. `blake2_256(&code)` is verified against `PendingRuntimeUpgrade`.
        /// 5. `frame_system::Pallet::<T>::set_code` is dispatched as root.
        /// 6. `PendingRuntimeUpgrade` and its ratifications are cleared.
        ///
        /// # Authorization (H-3 FIX)
        /// - `RuntimeUpgradeOrigin` — the normal path; additionally requires both
        ///   governance houses to have ratified the pending hash.
        /// - `Root` — bootstrap/emergency path (sudo on testnet); bypasses the
        ///   ratification requirement but still cannot bypass the hash check.
        ///
        /// # Security
        /// - Code hash is verified on-chain before `set_code` — the WASM blob
        ///   must match the governance-approved hash; no bypass is possible.
        ///
        /// # Errors
        /// - `RuntimeUpgradeNotPending` — no governance-approved hash exists.
        /// - `RuntimeUpgradeNotRatified` — a house has not ratified the pending hash.
        /// - `RuntimeCodeHashMismatch` — submitted code does not match approved hash.
        /// - Any error propagated by `frame_system::set_code` (e.g. code too large).
        ///
        /// # Events
        /// - `RuntimeUpgradeApplied { code_hash }`
        // `set_code` is deliberately un-benchmarked by the SDK — its cost is a
        // fixed constant (`SystemWeightInfo::set_code`) — so the benchmark for
        // this pallet skips the call and the fixed cost is declared right here.
        #[pallet::weight(
            T::WeightInfo::apply_pending_runtime_upgrade().saturating_add(
                <T::SystemWeightInfo as frame_system::weights::WeightInfo>::set_code()
            )
        )]
        #[pallet::call_index(39)]
        pub fn apply_pending_runtime_upgrade(
            origin: OriginFor<T>,
            code: Vec<u8>,
        ) -> DispatchResultWithPostInfo {
            let approved_hash =
                PendingRuntimeUpgrade::<T>::get().ok_or(Error::<T>::RuntimeUpgradeNotPending)?;

            // `Root` keeps the bootstrap/emergency path. Every other caller must
            // pass `RuntimeUpgradeOrigin` AND clear the dual-house ratification
            // gate for this exact hash.
            if ensure_root(origin.clone()).is_err() {
                T::RuntimeUpgradeOrigin::ensure_origin(origin)?;
                let (technical, governance) = RuntimeUpgradeRatifications::<T>::get(approved_hash);
                ensure!(
                    technical && governance,
                    Error::<T>::RuntimeUpgradeNotRatified
                );
            }

            // Verify code against governance-approved hash
            let code_hash = blake2_256(&code);
            ensure!(
                code_hash == approved_hash,
                Error::<T>::RuntimeCodeHashMismatch
            );

            // Apply the upgrade. `set_code` takes a root origin internally.
            //
            // `runtime-benchmarks` skips the call (see this extrinsic's weight
            // attribute): the SDK does not benchmark `set_code`, so its cost is
            // declared as a fixed addend instead of being measured here.
            #[cfg(not(feature = "runtime-benchmarks"))]
            frame_system::Pallet::<T>::set_code(frame_system::RawOrigin::Root.into(), code)?;

            // Clear pending upgrade and its ratifications to prevent replay.
            PendingRuntimeUpgrade::<T>::kill();
            RuntimeUpgradeRatifications::<T>::remove(approved_hash);

            Self::deposit_event(Event::RuntimeUpgradeApplied {
                code_hash: approved_hash,
            });

            Ok(Pays::No.into())
        }

        // ── Phase 4C: Exit right ──────────────────────────────────────────────

        /// Generate a chain-signed proof of the caller's current on-chain state.
        ///
        /// This extrinsic is permissionless — any account may call it at any time.
        /// It produces a deterministic `proof_hash = blake2_256(account || free_balance || block)`,
        /// which can be independently verified off-chain to demonstrate the exact state
        /// of the account at exit time.  The proof is valid for `ExitProofValidity` blocks
        /// (~30 days by default).
        ///
        /// ## Consensus Safety
        /// - Purely deterministic: same inputs → same hash on every node.
        /// - No storage writes: only emits an event.
        /// - No side effects on balances or active governance.
        ///
        /// ## Emits
        /// - `ExitProofGenerated { account, proof_hash, valid_until }`
        #[pallet::call_index(40)]
        #[pallet::weight(T::WeightInfo::generate_exit_proof())]
        pub fn generate_exit_proof(origin: OriginFor<T>) -> DispatchResult {
            let account = ensure_signed(origin)?;

            let current_block = frame_system::Pallet::<T>::block_number();
            let valid_until = current_block.saturating_add(T::ExitProofValidity::get());

            // Capture the caller's current free balance as part of the proof payload.
            let balance = T::Currency::free_balance(&account);

            // Deterministic proof: hash( account_bytes ++ encoded_balance ++ encoded_block )
            // Using `Encode` (SCALE) for consistent byte layout across nodes.
            let proof_input = (account.clone(), balance, current_block).encode();
            let proof_hash = blake2_256(&proof_input);

            Self::deposit_event(Event::ExitProofGenerated {
                account,
                proof_hash,
                valid_until,
            });

            Ok(())
        }

        // ── Phase 6A: Constitutional dual-house ratification ──────────────────

        /// Ratify an approved Constitutional proposal on behalf of one governance house.
        ///
        /// After a Constitutional proposal passes public voting (status = Approved),
        /// it must be independently ratified by at least one member of each house
        /// (TechnicalCouncil + GovernanceCouncil) before it can be executed.  This
        /// provides a four-eyes check beyond the democratic vote.
        ///
        /// The caller's house membership is resolved at call time via `DualHouseProvider`.
        /// If both houses have now ratified, `ConstitutionalRatificationComplete` is emitted.
        ///
        /// ## Errors
        /// - `ProposalNotFound` — unknown proposal ID
        /// - `NotConstitutionalProposal` — only Constitutional proposals require dual ratification
        /// - `ProposalNotYetApproved` — proposal must pass the public vote first
        /// - `NotHouseMember` — caller is not a member of either governance house
        /// - `AlreadyRatifiedByHouse` — this house has already submitted its ratification
        #[pallet::call_index(41)]
        #[pallet::weight(T::WeightInfo::ratify_constitutional_proposal())]
        pub fn ratify_constitutional_proposal(
            origin: OriginFor<T>,
            proposal_id: u32,
        ) -> DispatchResult {
            let who = ensure_signed(origin)?;

            let proposal = Proposals::<T>::get(proposal_id).ok_or(Error::<T>::ProposalNotFound)?;

            // Only Constitutional proposals go through dual-house ratification.
            ensure!(
                proposal.proposal_type == ProposalType::Constitutional,
                Error::<T>::NotConstitutionalProposal
            );

            // Proposal must have passed public vote first.
            ensure!(
                proposal.status == ProposalStatus::Approved,
                Error::<T>::ProposalNotYetApproved
            );

            let is_technical = T::DualHouseProvider::is_technical_house_member(&who);
            let is_governance = T::DualHouseProvider::is_governance_house_member(&who);

            // Caller must belong to at least one house.
            ensure!(is_technical || is_governance, Error::<T>::NotHouseMember);

            let (mut tech_approved, mut gov_approved) =
                ConstitutionalRatifications::<T>::get(proposal_id);

            // Determine which house(s) to record — a dual-member counts for both.
            if is_technical {
                ensure!(!tech_approved, Error::<T>::AlreadyRatifiedByHouse);
                tech_approved = true;
            }
            if is_governance {
                ensure!(!gov_approved, Error::<T>::AlreadyRatifiedByHouse);
                gov_approved = true;
            }

            ConstitutionalRatifications::<T>::insert(proposal_id, (tech_approved, gov_approved));

            let house: u8 = match (is_technical, is_governance) {
                (true, false) => 0,
                (false, true) => 1,
                _ => 2, // member of both houses
            };

            Self::deposit_event(Event::ConstitutionalRatificationCast {
                proposal_id,
                ratifier: who,
                house,
                technical_approved: tech_approved,
                governance_approved: gov_approved,
            });

            if tech_approved && gov_approved {
                Self::deposit_event(Event::ConstitutionalRatificationComplete { proposal_id });
            }

            Ok(())
        }

        // ── Phase 6B: Constitutional parameter locks ──────────────────────────

        /// Constitutionally lock a chain parameter against modification.
        ///
        /// Once locked, `update_chain_parameter` will reject any update to this key
        /// until `unlock_chain_parameter` lifts the lock.  Locking should be used
        /// to protect fundamental parameters (e.g., max council size, inflation cap)
        /// that should only change via a fully dual-house-ratified Constitutional proposal.
        ///
        /// Requires `ConstitutionalAdminOrigin`.
        #[pallet::call_index(42)]
        #[pallet::weight(T::WeightInfo::lock_chain_parameter())]
        pub fn lock_chain_parameter(origin: OriginFor<T>, key: Vec<u8>) -> DispatchResult {
            T::ConstitutionalAdminOrigin::ensure_origin(origin)?;

            let bounded_key: BoundedVec<u8, ConstU32<32>> = key
                .try_into()
                .map_err(|_| Error::<T>::ParameterKeyTooLong)?;

            ensure!(
                !LockedParameters::<T>::get(&bounded_key),
                Error::<T>::ParameterAlreadyLocked
            );

            LockedParameters::<T>::insert(&bounded_key, true);

            Self::deposit_event(Event::ParameterLocked { key: bounded_key });
            Ok(())
        }

        /// Lift a constitutional lock on a chain parameter.
        ///
        /// After unlocking, `update_chain_parameter` may modify the key again.
        /// Re-locking requires another call to `lock_chain_parameter`.
        ///
        /// Requires `ConstitutionalAdminOrigin`.
        #[pallet::call_index(43)]
        #[pallet::weight(T::WeightInfo::unlock_chain_parameter())]
        pub fn unlock_chain_parameter(origin: OriginFor<T>, key: Vec<u8>) -> DispatchResult {
            T::ConstitutionalAdminOrigin::ensure_origin(origin)?;

            let bounded_key: BoundedVec<u8, ConstU32<32>> = key
                .try_into()
                .map_err(|_| Error::<T>::ParameterKeyTooLong)?;

            ensure!(
                LockedParameters::<T>::get(&bounded_key),
                Error::<T>::ParameterNotLocked
            );

            LockedParameters::<T>::remove(&bounded_key);

            Self::deposit_event(Event::ParameterUnlocked { key: bounded_key });
            Ok(())
        }

        // ── Conviction locks ─────────────────────────────────────────────────

        /// Release a conviction bond whose lock period has elapsed.
        ///
        /// `cast_vote` and `reveal_vote` reserve the bond for the chosen
        /// conviction level and record when it may be released. This returns it
        /// to free balance once that block has passed. Until then the call is
        /// rejected with `ConvictionStillLocked` — the lock is what makes a
        /// higher conviction multiplier cost something.
        ///
        /// # Errors
        /// - `NoConvictionLock` — nothing is reserved for this account.
        /// - `ConvictionStillLocked` — the unlock block has not been reached.
        ///
        /// # Events
        /// - `ConvictionBondReleased { who, amount }`
        #[pallet::call_index(46)]
        #[pallet::weight(T::WeightInfo::unlock_conviction())]
        pub fn unlock_conviction(origin: OriginFor<T>) -> DispatchResult {
            let who = ensure_signed(origin)?;

            let (bond, unlock_at) =
                ConvictionLocks::<T>::get(&who).ok_or(Error::<T>::NoConvictionLock)?;

            ensure!(
                frame_system::Pallet::<T>::block_number() >= unlock_at,
                Error::<T>::ConvictionStillLocked
            );

            ConvictionLocks::<T>::remove(&who);
            T::Currency::unreserve(&who, bond);

            Self::deposit_event(Event::ConvictionBondReleased { who, amount: bond });
            Ok(())
        }

        // ── Monetary authority: two seats, both must agree ────────────────────

        /// Propose the account that will hold monetary authority. First signature.
        ///
        /// Callable only by a holder of `FSCRepresentative` or
        /// `CentralBankGovernor`. The proposal records **which** seat signed it so
        /// [`Call::approve_monetary_authority`] can demand the other one.
        ///
        /// The intended argument is a 2-of-2 `pallet_multisig` account whose
        /// signatories are the two seat holders. This call does not verify that
        /// (it cannot — see [`MonetaryAuthority`]); it establishes that both
        /// seats agreed on the account.
        ///
        /// Proposing again replaces the pending proposal, so a stale proposal
        /// cannot block a new one. Root may not propose: monetary authority is a
        /// two-seat control, and letting Root bootstrap it would create exactly
        /// the single-point override this design exists to remove.
        #[pallet::call_index(47)]
        #[pallet::weight(T::WeightInfo::add_board_member())]
        pub fn propose_monetary_authority(
            origin: OriginFor<T>,
            authority: T::AccountId,
        ) -> DispatchResult {
            let who = ensure_signed(origin)?;
            let proposer_role = Self::monetary_seat_of(&who)?;

            PendingMonetaryAuthority::<T>::put((authority.clone(), who.clone(), proposer_role));

            Self::deposit_event(Event::MonetaryAuthorityProposed {
                proposed: authority,
                proposer: who,
                proposer_role,
            });
            Ok(())
        }

        /// Approve a pending monetary-authority proposal. Second signature.
        ///
        /// The caller must hold **the other** monetary seat. Approving with the
        /// same seat that proposed is rejected with
        /// [`Error::MustBeComplementarySeat`] — otherwise one seat could do both
        /// halves and the co-signature requirement would be decorative.
        ///
        /// `authority` must equal the pending proposal, so the second seat cannot
        /// redirect the authority to an account the first seat never saw.
        #[pallet::call_index(48)]
        #[pallet::weight(T::WeightInfo::add_board_member())]
        pub fn approve_monetary_authority(
            origin: OriginFor<T>,
            authority: T::AccountId,
        ) -> DispatchResult {
            let who = ensure_signed(origin)?;
            let approver_role = Self::monetary_seat_of(&who)?;

            let (pending, proposer, proposer_role) = PendingMonetaryAuthority::<T>::get()
                .ok_or(Error::<T>::NoPendingMonetaryAuthority)?;

            ensure!(
                approver_role != proposer_role,
                Error::<T>::MustBeComplementarySeat
            );
            ensure!(pending == authority, Error::<T>::MonetaryAuthorityMismatch);

            MonetaryAuthority::<T>::put(authority.clone());
            PendingMonetaryAuthority::<T>::kill();

            // Name both signers explicitly so a reader does not have to resolve
            // roles against historical council state to learn who agreed.
            let (fsc, central_bank) = if proposer_role == BoardRole::FSCRepresentative {
                (proposer, who)
            } else {
                (who, proposer)
            };

            Self::deposit_event(Event::MonetaryAuthoritySet {
                authority,
                fsc,
                central_bank,
            });
            Ok(())
        }

        /// Attach the execution action to a proposal before voting starts.
        ///
        /// `submit_proposal` records the proposal with `action: None`, and nothing
        /// else writes that field. Without this call an approved proposal fails in
        /// `execute_proposal` with `NoActionDefined`, and the runtime-upgrade chain
        /// (`execute_runtime_upgrade` → `PendingRuntimeUpgrade` →
        /// `ratify_runtime_upgrade` → `apply_pending_runtime_upgrade`) cannot be
        /// reached through extrinsics at all.
        ///
        /// Same gate as `amend_proposal`: signed proposer only, before
        /// `voting_start`, so an electorate never votes on an action that can still
        /// be swapped. The action is write-once — a second call is rejected rather
        /// than overwriting the first.
        #[pallet::call_index(49)]
        #[pallet::weight(T::WeightInfo::set_proposal_action())]
        pub fn set_proposal_action(
            origin: OriginFor<T>,
            proposal_id: u32,
            action: ProposalAction<T::AccountId, BalanceOf<T>>,
        ) -> DispatchResult {
            let proposer = ensure_signed(origin)?;

            let mut proposal =
                Proposals::<T>::get(proposal_id).ok_or(Error::<T>::ProposalNotFound)?;

            ensure!(proposal.proposer == proposer, Error::<T>::NotProposalAuthor);

            let current_block = frame_system::Pallet::<T>::block_number();
            ensure!(
                current_block < proposal.voting_start,
                Error::<T>::CannotAmendAfterVoting
            );

            ensure!(
                proposal.action.is_none(),
                Error::<T>::ProposalActionAlreadySet
            );

            proposal.action = Some(action);
            Proposals::<T>::insert(proposal_id, proposal);

            Self::deposit_event(Event::ProposalActionSet {
                proposal_id,
                proposer,
            });
            Ok(())
        }
    }

    impl<T: Config> Pallet<T> {
        /// The monetary seat held by `account`, or an error if it holds neither.
        ///
        /// Reads the stored role rather than an index so a seat re-assignment
        /// takes effect immediately, with no second place to update.
        fn monetary_seat_of(account: &T::AccountId) -> Result<BoardRole, DispatchError> {
            let member = CouncilMembers::<T>::get(account).ok_or(Error::<T>::NotAMonetarySeat)?;
            match member.role {
                role @ (BoardRole::FSCRepresentative | BoardRole::CentralBankGovernor) => Ok(role),
                _ => Err(Error::<T>::NotAMonetarySeat.into()),
            }
        }

        /// Account currently holding `role`, if any.
        ///
        /// Bounded by `MaxCouncilMembers` via `MaxCandidatesPerElection`, the same
        /// bound `total_council_weight` uses.
        #[allow(dead_code)]
        fn monetary_seat_holder(role: BoardRole) -> Option<T::AccountId> {
            let max_council = T::MaxCandidatesPerElection::get() as usize;
            CouncilMembers::<T>::iter()
                .take(max_council)
                .find(|(_, member)| member.role == role)
                .map(|(account, _)| account)
        }

        /// The live monetary authority account, if both seats have agreed one.
        pub fn monetary_authority() -> Option<T::AccountId> {
            MonetaryAuthority::<T>::get()
        }

        /// Calculate total council voting weight
        ///
        /// DOS-018: This helper iterates up to MaxCandidatesPerElection (200) council
        /// members.  Callers must include the iteration cost in their extrinsic weight:
        /// reads(MaxCandidatesPerElection) + O(MaxCandidatesPerElection) ref_time.
        pub fn total_council_weight() -> u32 {
            // SECURITY: Bounded iteration prevents DoS via storage bloat (§1.7)
            // Council size is naturally bounded by MaxCandidatesPerElection;
            // explicit .take() provides defense-in-depth.
            let max_council = T::MaxCandidatesPerElection::get() as usize;
            CouncilMembers::<T>::iter()
                .take(max_council)
                .map(|(_, member)| member.voting_weight)
                .sum()
        }

        /// Query a governance-controlled chain parameter, falling back to `default`
        /// if the key has not been set via `update_chain_parameter`.
        pub fn chain_param(key: &[u8], default: u64) -> u64 {
            let bounded: Result<BoundedVec<u8, ConstU32<32>>, _> = key.to_vec().try_into();
            match bounded {
                Ok(k) => ChainParameters::<T>::get(&k).unwrap_or(default),
                Err(_) => default,
            }
        }

        /// Check if account is council member
        pub fn is_council_member(account: &T::AccountId) -> bool {
            CouncilMembers::<T>::contains_key(account)
        }

        /// Expires one council seat.
        ///
        /// Drops the membership, decrements the role's board-composition counter,
        /// and emits [`Event::CouncilTermAutoExpired`]. Returns `false` when the
        /// account no longer holds a seat.
        ///
        /// Factored out of `on_initialize` so
        /// [`WeightInfo::expire_council_member`] is benchmarked against this exact
        /// code path instead of a copy of it.
        pub fn expire_seat(account: &T::AccountId) -> bool {
            let Some(member) = CouncilMembers::<T>::take(account) else {
                return false;
            };
            let current_count = BoardComposition::<T>::get(member.role);
            if current_count > 0 {
                BoardComposition::<T>::insert(member.role, current_count.saturating_sub(1));
            }
            Self::deposit_event(Event::CouncilTermAutoExpired {
                account: account.clone(),
            });
            true
        }

        // ── Phase 6A: Constitutional ratification helper ──────────────────────

        /// Check whether a Constitutional proposal has been ratified by both houses.
        ///
        /// Returns `(technical_ratified, governance_ratified)`.
        /// A proposal is fully ratified when both values are `true`.
        ///
        /// Invariant: only meaningful for `ProposalType::Constitutional` proposals.
        pub fn is_constitutionally_ratified(proposal_id: u32) -> (bool, bool) {
            ConstitutionalRatifications::<T>::get(proposal_id)
        }

        // ── Phase 2A: Quadratic voting helpers ───────────────────────────────

        /// Integer square-root (floor) using Newton's method.
        ///
        /// Deterministic, no floating-point.  Returns `floor(sqrt(n))`.
        /// Used for quadratic voting weight calculation.
        ///
        /// Invariant: `isqrt(n)^2 <= n < (isqrt(n)+1)^2`
        pub fn isqrt(n: u128) -> u128 {
            isqrt_u128(n)
        }

        // ── Conviction locks ─────────────────────────────────────────────────

        /// Bond that must be held to vote at `conviction`.
        ///
        /// Level 0 returns zero: no conviction, no bond, no lock.
        pub fn conviction_bond(conviction: u8) -> BalanceOf<T> {
            let multiple = CONVICTION_BOND_MULTIPLIERS
                .get(conviction as usize)
                .copied()
                .unwrap_or(0);
            T::ConvictionBondBase::get().saturating_mul(multiple.into())
        }

        /// How long a vote at `conviction` keeps its bond locked.
        pub fn conviction_lock_period(conviction: u8) -> BlockNumberFor<T> {
            match conviction {
                1 => T::ConvictionLockShort::get(),
                2 => T::ConvictionLockMedium::get(),
                3 => T::ConvictionLockLong::get(),
                _ => BlockNumberFor::<T>::default(),
            }
        }

        /// Reserve (or top up) the bond for `conviction` and extend the lock.
        ///
        /// Called before weight is computed, so the reserved amount is already
        /// out of `free_balance` and the stake component reflects it. The bond
        /// is non-additive: a voter already holding enough for this level is not
        /// charged again, and the unlock block only ever moves later.
        fn apply_conviction_lock(who: &T::AccountId, conviction: u8) -> DispatchResult {
            let required = Self::conviction_bond(conviction);
            if required.is_zero() {
                return Ok(());
            }

            let now = frame_system::Pallet::<T>::block_number();
            let zero: BalanceOf<T> = 0u32.into();
            let (held, previous_unlock) = ConvictionLocks::<T>::get(who).unwrap_or((zero, now));

            if required > held {
                T::Currency::reserve(who, required - held)?;
            }

            let total_bond = held.max(required);
            let unlock_at = now
                .saturating_add(Self::conviction_lock_period(conviction))
                .max(previous_unlock);
            ConvictionLocks::<T>::insert(who, (total_bond, unlock_at));

            Self::deposit_event(Event::ConvictionBondReserved {
                who: who.clone(),
                conviction,
                total_bond,
                unlock_at,
            });
            Ok(())
        }

        /// Get council size
        ///
        /// DOS-018: This helper iterates up to MaxCandidatesPerElection (200) council
        /// members.  Callers must include the iteration cost in their extrinsic weight:
        /// reads(MaxCandidatesPerElection) + O(MaxCandidatesPerElection) ref_time.
        pub fn council_size() -> u32 {
            // SECURITY: Bounded iteration prevents DoS via storage bloat (§1.7)
            let max_council = T::MaxCandidatesPerElection::get() as usize;
            CouncilMembers::<T>::iter().take(max_council).count() as u32
        }

        // ===== Phase 4: Board System Helper Functions =====

        /// Get board composition for a role
        pub fn board_composition(role: BoardRole) -> u32 {
            BoardComposition::<T>::get(role)
        }

        /// Get delegate nominee vote count
        pub fn delegate_nominees(account: T::AccountId) -> u32 {
            DelegateNominees::<T>::get(account)
        }

        /// Get current election ID
        pub fn current_election() -> Option<BlockNumberFor<T>> {
            CurrentElection::<T>::get()
        }

        /// Check if account has voted in election
        pub fn has_voted_in_election(
            election_id: BlockNumberFor<T>,
            account: &T::AccountId,
        ) -> bool {
            DelegateVoters::<T>::contains_key(election_id, account)
        }

        // ===== PHASE 5: EXECUTION LAYER HELPER METHODS =====

        /// Execute a proposal action
        fn execute_action(
            action: &ProposalAction<T::AccountId, BalanceOf<T>>,
            proposal_id: u32,
        ) -> DispatchResult {
            match action {
                ProposalAction::TreasurySpend { recipient, amount } => {
                    Self::execute_treasury_spend(recipient, *amount, proposal_id)?;
                }
                ProposalAction::RuntimeUpgrade { code_hash } => {
                    Self::execute_runtime_upgrade(code_hash, proposal_id)?;
                }
                ProposalAction::ParameterChange {
                    parameter,
                    new_value,
                } => {
                    Self::execute_parameter_change(*parameter, *new_value)?;
                }
                ProposalAction::DepartmentAction {
                    department,
                    call_data,
                } => {
                    Self::execute_department_action(*department, call_data, proposal_id)?;
                }
                ProposalAction::EmergencyAction { action_type } => {
                    Self::execute_emergency_action(*action_type, proposal_id)?;
                }
            }
            Ok(())
        }

        /// Execute treasury spending
        fn execute_treasury_spend(
            recipient: &T::AccountId,
            amount: BalanceOf<T>,
            proposal_id: u32,
        ) -> DispatchResult {
            // S5-4: Enforce per-period treasury spend cap
            let current_block = <frame_system::Pallet<T>>::block_number();
            let period_len: u32 = T::TreasurySpendPeriod::get().saturated_into();
            let current_period: u32 = current_block
                .saturated_into::<u32>()
                .checked_div(period_len.max(1))
                .unwrap_or(0);
            let (tracked_period, already_spent) = TreasurySpendTracker::<T>::get();
            let effective_spent = if tracked_period == current_period {
                already_spent
            } else {
                Zero::zero()
            };
            ensure!(
                effective_spent.saturating_add(amount) <= T::MaxTreasurySpendPerPeriod::get(),
                Error::<T>::TreasurySpendCapExceeded
            );
            TreasurySpendTracker::<T>::put((
                current_period,
                effective_spent.saturating_add(amount),
            ));

            // Get treasury account (we'll use pallet's account for now)
            let treasury_account = Self::account_id();

            // Check treasury balance
            let treasury_balance = T::Currency::free_balance(&treasury_account);
            ensure!(
                treasury_balance >= amount,
                Error::<T>::InsufficientTreasuryBalance
            );

            // Transfer funds
            T::Currency::transfer(
                &treasury_account,
                recipient,
                amount,
                ExistenceRequirement::KeepAlive,
            )?;

            Self::deposit_event(Event::TreasurySpendExecuted {
                proposal_id,
                recipient: recipient.clone(),
                amount,
                district_index: None, // Helper function doesn't track district
            });

            Ok(())
        }

        /// Execute runtime upgrade
        fn execute_runtime_upgrade(
            code_hash: &BoundedVec<u8, ConstU32<32>>,
            proposal_id: u32,
        ) -> DispatchResult {
            // Verify code hash length
            ensure!(code_hash.len() == 32, Error::<T>::RuntimeCodeTooLarge);

            // Convert to fixed-size array
            let mut hash_array = [0u8; 32];
            hash_array.copy_from_slice(&code_hash[..]);

            // Note: Actual runtime upgrade would use frame_system::set_code
            // For safety, we store the hash and require manual upgrade
            PendingRuntimeUpgrade::<T>::put(hash_array);

            Self::deposit_event(Event::RuntimeUpgradeExecuted {
                proposal_id,
                code_hash: hash_array,
            });

            Ok(())
        }

        /// Execute governance parameter change
        fn execute_parameter_change(
            parameter: GovernanceParameter,
            new_value: u32,
        ) -> DispatchResult {
            // Validate parameter value ranges
            match parameter {
                GovernanceParameter::VotingPeriod => {
                    ensure!(
                        (3600..=604800).contains(&new_value),
                        Error::<T>::InvalidParameterValue
                    );
                }
                GovernanceParameter::LaunchPeriod => {
                    ensure!(
                        (1800..=86400).contains(&new_value),
                        Error::<T>::InvalidParameterValue
                    );
                }
                GovernanceParameter::MinimumDeposit => {
                    ensure!(
                        (100..=1000000).contains(&new_value),
                        Error::<T>::InvalidParameterValue
                    );
                }
                GovernanceParameter::SupermajorityThreshold => {
                    ensure!(
                        (51..=100).contains(&new_value),
                        Error::<T>::InvalidParameterValue
                    );
                }
                GovernanceParameter::CouncilSize => {
                    ensure!(
                        (MIN_COUNCIL_MEMBERS..=MAX_COUNCIL_MEMBERS).contains(&new_value),
                        Error::<T>::InvalidParameterValue
                    );
                }
                GovernanceParameter::EmergencyTimeout => {
                    ensure!(
                        (3600..=604800).contains(&new_value),
                        Error::<T>::InvalidParameterValue
                    );
                }
            }

            // Get old value
            let old_value = GovernanceParameters::<T>::get(parameter);

            // Update parameter
            GovernanceParameters::<T>::insert(parameter, new_value);

            // Get parameter index for event
            let parameter_index = Self::governance_parameter_index(parameter);

            Self::deposit_event(Event::ParameterChanged {
                parameter_index,
                old_value,
                new_value,
            });

            Ok(())
        }

        /// Execute department-specific action
        ///
        /// AR-8: `call_data` is SCALE-encoded as `DepartmentCall`. Decoded
        /// variants are dispatched deterministically.  Unknown byte sequences
        /// return `InvalidCallData` so no panic can occur.
        fn execute_department_action(
            department: Department,
            call_data: &BoundedVec<u8, ConstU32<1024>>,
            proposal_id: u32,
        ) -> DispatchResult {
            let department_index = Self::department_index(department);

            // Decode SCALE-encoded DepartmentCall from call_data bytes.
            // An unrecognised byte sequence returns InvalidCallData — no panic.
            let action =
                DepartmentCall::<T::AccountId, BalanceOf<T>>::decode(&mut call_data.as_slice())
                    .map_err(|_| Error::<T>::InvalidCallData)?;

            match action {
                DepartmentCall::SpendBudget { recipient, amount } => {
                    // Treasury transfer from the governance pallet account.
                    // Re-uses the same path as execute_treasury_spend.
                    Self::execute_treasury_spend(&recipient, amount, proposal_id)?;
                }
                DepartmentCall::UpdatePolicy {
                    policy_key,
                    policy_value,
                } => {
                    // Store a bounded policy key→value entry on-chain.
                    DepartmentPolicies::<T>::insert((department, &policy_key), policy_value);
                }
                DepartmentCall::NoOp => {
                    // Explicit no-operation: emit event only.
                }
            }

            Self::deposit_event(Event::DepartmentActionExecuted {
                proposal_id,
                department_index,
            });

            Ok(())
        }

        /// Execute emergency action
        fn execute_emergency_action(
            action_type: EmergencyActionType,
            proposal_id: u32,
        ) -> DispatchResult {
            // Check if emergency actions are allowed
            match action_type {
                EmergencyActionType::ActivateEmergency => {
                    // CONS-029: proposal-based emergencies also enter veto window
                    let current_block = frame_system::Pallet::<T>::block_number();
                    let veto_window_ends = current_block + T::EmergencyVetoWindow::get();
                    let emergency = EmergencyStatus {
                        active: false,
                        emergency_type: EmergencyType::Other,
                        description: BoundedVec::try_from(
                            b"Emergency activated via proposal".to_vec(),
                        )
                        .unwrap_or_default(),
                        declared_at: current_block,
                        expires_at: None,
                        declared_by: None,
                        is_pending: true,
                        veto_window_ends_at: Some(veto_window_ends),
                    };
                    JaguarMode::<T>::put(emergency);
                    let _ = EmergencyVetoes::<T>::clear(u32::MAX, None);
                }
                EmergencyActionType::DeactivateEmergency => {
                    JaguarMode::<T>::kill();
                }
                EmergencyActionType::FreezeAccount
                | EmergencyActionType::UnfreezeAccount
                | EmergencyActionType::HaltGovernance
                | EmergencyActionType::ResumeGovernance => {
                    // These would require additional storage and logic
                    // For now, just emit event
                }
            }

            let action_type_index = Self::emergency_action_type_index(action_type);

            Self::deposit_event(Event::EmergencyActionExecuted {
                proposal_id,
                action_type_index,
            });

            Ok(())
        }

        /// Get treasury account ID
        pub fn account_id() -> T::AccountId {
            // Use pallet's module ID as treasury
            const PALLET_ID: frame_support::PalletId = frame_support::PalletId(*b"py/gover");
            PALLET_ID.into_account_truncating()
        }

        /// Get action type index for events
        pub fn get_action_type_index(action: &ProposalAction<T::AccountId, BalanceOf<T>>) -> u8 {
            match action {
                ProposalAction::TreasurySpend { .. } => 0,
                ProposalAction::RuntimeUpgrade { .. } => 1,
                ProposalAction::ParameterChange { .. } => 2,
                ProposalAction::DepartmentAction { .. } => 3,
                ProposalAction::EmergencyAction { .. } => 4,
            }
        }

        /// Get governance parameter value
        pub fn get_parameter(parameter: GovernanceParameter) -> u32 {
            GovernanceParameters::<T>::get(parameter)
        }

        /// Get department treasury balance
        pub fn department_treasury_balance(department: Department) -> BalanceOf<T> {
            DepartmentTreasuryBalances::<T>::get(department)
        }

        /// Allocate funds to department treasury
        pub fn allocate_to_department(
            department: Department,
            amount: BalanceOf<T>,
            proposal_id: u32,
        ) -> DispatchResult {
            // Update department balance
            DepartmentTreasuryBalances::<T>::mutate(department, |balance| {
                *balance = balance.saturating_add(amount);
            });

            let department_index = Self::department_index(department);

            Self::deposit_event(Event::DepartmentFundsAllocated {
                department_index,
                amount,
                from_proposal: proposal_id,
            });

            Ok(())
        }

        /// Get index for Department enum (for events)
        pub fn department_index(department: Department) -> u8 {
            match department {
                Department::Finance => 0,
                Department::Education => 1,
                Department::Health => 2,
                Department::Works => 3,
                Department::Justice => 4,
                Department::Tourism => 5,
                Department::Agriculture => 6,
                Department::Defense => 7,
            }
        }

        /// Get index for GovernanceParameter enum (for events)
        pub fn governance_parameter_index(parameter: GovernanceParameter) -> u8 {
            match parameter {
                GovernanceParameter::VotingPeriod => 0,
                GovernanceParameter::LaunchPeriod => 1,
                GovernanceParameter::MinimumDeposit => 2,
                GovernanceParameter::SupermajorityThreshold => 3,
                GovernanceParameter::CouncilSize => 4,
                GovernanceParameter::EmergencyTimeout => 5,
            }
        }

        /// Get index for EmergencyActionType enum (for events)
        pub fn emergency_action_type_index(action_type: EmergencyActionType) -> u8 {
            match action_type {
                EmergencyActionType::ActivateEmergency => 0,
                EmergencyActionType::DeactivateEmergency => 1,
                EmergencyActionType::FreezeAccount => 2,
                EmergencyActionType::UnfreezeAccount => 3,
                EmergencyActionType::HaltGovernance => 4,
                EmergencyActionType::ResumeGovernance => 5,
            }
        }

        // ===== PHASE 6: ELECTION SYSTEM HELPER FUNCTIONS =====

        /// Mint the next election id, seeded from the current block on first use.
        ///
        /// `ElectionCandidates` and `ElectionVotes` are keyed by election id, so an
        /// id must identify exactly one election. Deriving it from the start block
        /// was not unique: two districts opened in the same block shared an id, and
        /// each saw the other's candidates.
        ///
        /// Seeding from the block keeps this transition safe. Ids minted under the
        /// old rule were block numbers no greater than the current block, so
        /// starting the counter at the current block cannot collide with them.
        fn next_election_id(current_block: BlockNumberFor<T>) -> BlockNumberFor<T> {
            let id = NextElectionId::<T>::get().unwrap_or(current_block);
            NextElectionId::<T>::put(id.saturating_add(BlockNumberFor::<T>::from(1u32)));
            id
        }

        /// Get district election info
        pub fn get_district_election(
            district: BelizeDistrict,
        ) -> Option<Election<BlockNumberFor<T>>> {
            DistrictElections::<T>::get(district)
        }

        /// Which district, if any, a council member represents.
        ///
        /// `CouncilMember` deliberately carries no district: a member is a member,
        /// and the district is a property of the seat, which `DistrictRepresentation`
        /// already holds as the authoritative forward link. Adding a second copy to
        /// `CouncilMember` would mean an encoding change, a migration, and two
        /// records that can disagree — for a lookup that costs six reads.
        ///
        /// Returns the first district whose representation contains `account`. A
        /// member can only be seated by one district at a time: finalize overwrites
        /// that district's list and every other district's list is untouched, so a
        /// member standing in two districts would have to be seated by both, which
        /// the `CitizenDelegate` cap prevents.
        pub fn district_of(account: &T::AccountId) -> Option<BelizeDistrict> {
            const DISTRICTS: [BelizeDistrict; 6] = [
                BelizeDistrict::Belize,
                BelizeDistrict::Cayo,
                BelizeDistrict::Corozal,
                BelizeDistrict::OrangeWalk,
                BelizeDistrict::StannCreek,
                BelizeDistrict::Toledo,
            ];
            DISTRICTS.into_iter().find(|district| {
                DistrictRepresentation::<T>::get(district)
                    .iter()
                    .any(|member| member == account)
            })
        }

        /// Get election candidate info
        pub fn get_election_candidate(
            election_id: BlockNumberFor<T>,
            candidate: T::AccountId,
        ) -> Option<ElectionCandidate<T::AccountId, BlockNumberFor<T>>> {
            ElectionCandidates::<T>::get(election_id, candidate)
        }

        /// Check if account has voted in election
        pub fn has_voted_in_district_election(
            election_id: BlockNumberFor<T>,
            voter: &T::AccountId,
        ) -> bool {
            ElectionVotes::<T>::contains_key(election_id, voter)
        }

        /// Get district representatives
        pub fn get_district_representatives(district: BelizeDistrict) -> Vec<T::AccountId> {
            DistrictRepresentation::<T>::get(district).into_inner()
        }

        /// Get district index for event emission
        pub fn district_index(district: BelizeDistrict) -> u8 {
            match district {
                BelizeDistrict::Belize => 0,
                BelizeDistrict::Cayo => 1,
                BelizeDistrict::Corozal => 2,
                BelizeDistrict::OrangeWalk => 3,
                BelizeDistrict::StannCreek => 4,
                BelizeDistrict::Toledo => 5,
            }
        }

        /// Get election status index
        pub fn election_status_index(status: ElectionStatus) -> u8 {
            match status {
                ElectionStatus::Registration => 0,
                ElectionStatus::Voting => 1,
                ElectionStatus::Finalized => 2,
                ElectionStatus::Cancelled => 3,
            }
        }

        // ===== PHASE 7: ADVANCED FEATURES HELPER METHODS =====

        /// Get delegation info for an account
        pub fn get_delegation_info(
            delegator: &T::AccountId,
        ) -> Option<VoteDelegation<T::AccountId, BlockNumberFor<T>>> {
            VoteDelegations::<T>::get(delegator)
        }

        /// Count active delegators for a delegate
        pub fn count_delegated_votes(delegate: &T::AccountId) -> u32 {
            let delegators = DelegationReceivers::<T>::get(delegate);
            delegators.len() as u32
        }

        /// Check if delegation is active and not expired
        pub fn is_delegation_active(delegator: &T::AccountId) -> bool {
            if let Some(delegation) = VoteDelegations::<T>::get(delegator) {
                let current_block = frame_system::Pallet::<T>::block_number();
                delegation.is_active && current_block < delegation.expires_at
            } else {
                false
            }
        }

        /// Get proposal amendment if exists
        pub fn get_proposal_amendment(
            proposal_id: u32,
        ) -> Option<ProposalAmendment<BlockNumberFor<T>>> {
            ProposalAmendments::<T>::get(proposal_id)
        }

        /// Check if proposal can be amended
        pub fn is_amendment_allowed(proposal_id: u32) -> bool {
            if let Some(proposal) = Proposals::<T>::get(proposal_id) {
                let current_block = frame_system::Pallet::<T>::block_number();
                // Can amend before voting starts and if not finalized
                current_block < proposal.voting_start && proposal.status != ProposalStatus::Executed
            } else {
                false
            }
        }

        /// Get proposals by priority level
        pub fn get_priority_queue(priority: ProposalPriority) -> Vec<u32> {
            ProposalQueue::<T>::get(priority).into_inner()
        }

        /// Get total rewards claimed by account (summed across all types)
        pub fn get_rewards_claimed(account: &T::AccountId) -> BalanceOf<T> {
            let mut total: BalanceOf<T> = Zero::zero();
            for rt in 0u8..=2u8 {
                total = total.saturating_add(RewardsClaimed::<T>::get(account, rt));
            }
            total
        }

        /// Get total rewards distributed
        pub fn get_total_rewards_distributed() -> BalanceOf<T> {
            TotalRewardsDistributed::<T>::get()
        }

        /// Calculate voting power including delegations
        pub fn calculate_voting_power(account: &T::AccountId) -> u32 {
            let mut power = 1u32; // Base voting power

            // Add delegated votes
            let delegators = DelegationReceivers::<T>::get(account);
            for delegator in delegators.iter() {
                if Self::is_delegation_active(delegator) {
                    power = power.saturating_add(1);
                }
            }

            power
        }

        /// Get proposal priority index
        pub fn proposal_priority_index(priority: ProposalPriority) -> u8 {
            priority.to_value()
        }
    }
}

pub use pallet::*;

pub mod weights;

#[cfg(feature = "runtime-benchmarks")]
mod benchmarking;

/// Weight information for pallet extrinsics
pub trait WeightInfo {
    fn submit_proposal() -> Weight;
    fn cast_vote() -> Weight;
    fn finalize_proposal() -> Weight;
    fn update_community_rank() -> Weight;
    fn update_pouw_contribution() -> Weight;
    fn council_override() -> Weight;
    fn update_chain_parameter() -> Weight;
    fn expire_council_member() -> Weight;
    fn ratify_runtime_upgrade() -> Weight;

    // ── Phase 3-7 extrinsics: one entry per `#[pallet::call_index]`, in index
    // order, so a new call index cannot be added without a matching entry here.
    fn set_department_manager() -> Weight;
    fn submit_department_proposal() -> Weight;
    fn approve_cross_department() -> Weight;
    fn add_board_member() -> Weight;
    fn remove_board_member() -> Weight;
    fn nominate_for_delegate() -> Weight;
    fn vote_for_delegate() -> Weight;
    fn execute_proposal() -> Weight;
    fn start_district_election() -> Weight;
    fn register_candidate() -> Weight;
    fn vote_in_district_election() -> Weight;
    fn finalize_district_election() -> Weight;
    fn delegate_vote() -> Weight;
    fn revoke_delegation() -> Weight;
    fn amend_proposal() -> Weight;
    fn claim_participation_reward() -> Weight;
    fn set_proposal_priority() -> Weight;
    fn declare_emergency() -> Weight;
    fn end_emergency() -> Weight;
    fn create_referendum() -> Weight;
    fn vote_on_referendum() -> Weight;
    fn finalize_referendum() -> Weight;
    fn allocate_district_budget() -> Weight;
    fn propose_treasury_spend() -> Weight;
    fn approve_treasury_spend() -> Weight;
    fn execute_treasury_proposal() -> Weight;
    fn transfer_district_budget() -> Weight;
    fn execute_emergency_proposal() -> Weight;
    fn fast_track_referendum() -> Weight;
    fn emergency_override_proposal() -> Weight;
    fn commit_vote() -> Weight;
    fn reveal_vote() -> Weight;
    fn apply_pending_runtime_upgrade() -> Weight;
    fn generate_exit_proof() -> Weight;
    fn ratify_constitutional_proposal() -> Weight;
    fn lock_chain_parameter() -> Weight;
    fn unlock_chain_parameter() -> Weight;
    fn veto_emergency() -> Weight;
    fn unlock_conviction() -> Weight;
    fn set_proposal_action() -> Weight;
}

/// Database-weight fallback for the [`WeightInfo for ()`] implementation.
///
/// `()` carries no runtime `DbWeight`, so the standard Substrate RocksDB figures
/// are used. Production builds use [`weights::SubstrateWeight`], which is
/// regenerated from the benchmark run.
fn fallback_db() -> frame_support::weights::RuntimeDbWeight {
    frame_support::weights::constants::RocksDbWeight::get()
}

impl WeightInfo for () {
    fn submit_proposal() -> Weight {
        Weight::from_parts(15_000_000, 512).saturating_add(Weight::from_parts(0, 2500))
    }
    fn cast_vote() -> Weight {
        Weight::from_parts(10_000_000, 512).saturating_add(Weight::from_parts(0, 1500))
    }
    fn finalize_proposal() -> Weight {
        Weight::from_parts(12_000_000, 512).saturating_add(Weight::from_parts(0, 2000))
    }
    fn update_community_rank() -> Weight {
        Weight::from_parts(5_000_000, 512).saturating_add(Weight::from_parts(0, 500))
    }
    fn update_pouw_contribution() -> Weight {
        Weight::from_parts(5_000_000, 512).saturating_add(Weight::from_parts(0, 500))
    }
    fn council_override() -> Weight {
        Weight::from_parts(8_000_000, 512).saturating_add(Weight::from_parts(0, 1000))
    }
    fn update_chain_parameter() -> Weight {
        Weight::from_parts(10_000_000, 512).saturating_add(Weight::from_parts(0, 500))
    }
    fn expire_council_member() -> Weight {
        Weight::from_parts(10_000_000, 512).saturating_add(Weight::from_parts(0, 1000))
    }
    fn ratify_runtime_upgrade() -> Weight {
        Weight::from_parts(12_000_000, 512).saturating_add(Weight::from_parts(0, 1000))
    }

    // The entries below mirror the values that used to be hard-coded on each
    // call site, so behaviour is unchanged until `scripts/bench_weights.sh`
    // regenerates them. `weights::SubstrateWeight<T>` (used by the runtime) has
    // the same placeholders and is the file the benchmark run rewrites.
    fn set_department_manager() -> Weight {
        Weight::from_parts(10_000_000, 512)
    }
    fn submit_department_proposal() -> Weight {
        Weight::from_parts(20_000_000, 512)
    }
    fn approve_cross_department() -> Weight {
        Weight::from_parts(15_000_000, 512)
    }
    fn add_board_member() -> Weight {
        Weight::from_parts(20_000_000, 512)
    }
    fn remove_board_member() -> Weight {
        Weight::from_parts(15_000_000, 512)
    }
    fn nominate_for_delegate() -> Weight {
        Weight::from_parts(10_000_000, 512)
    }
    fn vote_for_delegate() -> Weight {
        Weight::from_parts(10_000_000, 512)
    }
    fn execute_proposal() -> Weight {
        Weight::from_parts(50_000_000, 2560)
            .saturating_add(fallback_db().reads(5))
            .saturating_add(fallback_db().writes(3))
    }
    fn start_district_election() -> Weight {
        Weight::from_parts(25_000_000, 512)
            .saturating_add(fallback_db().reads(1))
            .saturating_add(fallback_db().writes(1))
    }
    fn register_candidate() -> Weight {
        Weight::from_parts(20_000_000, 1536)
            .saturating_add(fallback_db().reads(3))
            .saturating_add(fallback_db().writes(1))
    }
    fn vote_in_district_election() -> Weight {
        Weight::from_parts(20_000_000, 2048)
            .saturating_add(fallback_db().reads(4))
            .saturating_add(fallback_db().writes(2))
    }
    fn finalize_district_election() -> Weight {
        Weight::from_parts(80_000_000, 10240)
            .saturating_add(fallback_db().reads(210))
            .saturating_add(fallback_db().writes(210))
    }
    fn delegate_vote() -> Weight {
        Weight::from_parts(25_000_000, 1024)
            .saturating_add(fallback_db().reads(2))
            .saturating_add(fallback_db().writes(2))
    }
    fn revoke_delegation() -> Weight {
        Weight::from_parts(20_000_000, 1024)
            .saturating_add(fallback_db().reads(2))
            .saturating_add(fallback_db().writes(2))
    }
    fn amend_proposal() -> Weight {
        Weight::from_parts(30_000_000, 1024)
            .saturating_add(fallback_db().reads(2))
            .saturating_add(fallback_db().writes(1))
    }
    fn claim_participation_reward() -> Weight {
        Weight::from_parts(85_000_000, 4096)
            .saturating_add(fallback_db().reads(53))
            .saturating_add(fallback_db().writes(2))
    }
    fn set_proposal_priority() -> Weight {
        Weight::from_parts(20_000_000, 1024)
            .saturating_add(fallback_db().reads(2))
            .saturating_add(fallback_db().writes(1))
    }
    fn declare_emergency() -> Weight {
        Weight::from_parts(15_000_000, 1024)
            .saturating_add(fallback_db().reads(2))
            .saturating_add(fallback_db().writes(1))
    }
    fn end_emergency() -> Weight {
        Weight::from_parts(10_000_000, 512)
            .saturating_add(fallback_db().reads(1))
            .saturating_add(fallback_db().writes(1))
    }
    fn create_referendum() -> Weight {
        Weight::from_parts(30_000_000, 1536)
            .saturating_add(fallback_db().reads(3))
            .saturating_add(fallback_db().writes(4))
    }
    fn vote_on_referendum() -> Weight {
        Weight::from_parts(20_000_000, 2048)
            .saturating_add(fallback_db().reads(4))
            .saturating_add(fallback_db().writes(2))
    }
    fn finalize_referendum() -> Weight {
        Weight::from_parts(25_000_000, 1024)
            .saturating_add(fallback_db().reads(2))
            .saturating_add(fallback_db().writes(1))
    }
    fn allocate_district_budget() -> Weight {
        Weight::from_parts(25_000_000, 1024)
            .saturating_add(fallback_db().reads(2))
            .saturating_add(fallback_db().writes(2))
    }
    fn propose_treasury_spend() -> Weight {
        Weight::from_parts(30_000_000, 1536)
            .saturating_add(fallback_db().reads(3))
            .saturating_add(fallback_db().writes(2))
    }
    fn approve_treasury_spend() -> Weight {
        Weight::from_parts(20_000_000, 1024)
            .saturating_add(fallback_db().reads(2))
            .saturating_add(fallback_db().writes(1))
    }
    fn execute_treasury_proposal() -> Weight {
        Weight::from_parts(40_000_000, 2048)
            .saturating_add(fallback_db().reads(4))
            .saturating_add(fallback_db().writes(3))
    }
    fn transfer_district_budget() -> Weight {
        Weight::from_parts(30_000_000, 1024)
            .saturating_add(fallback_db().reads(2))
            .saturating_add(fallback_db().writes(2))
    }
    fn execute_emergency_proposal() -> Weight {
        Weight::from_parts(35_000_000, 1536)
            .saturating_add(fallback_db().reads(3))
            .saturating_add(fallback_db().writes(1))
    }
    fn fast_track_referendum() -> Weight {
        Weight::from_parts(20_000_000, 1024)
            .saturating_add(fallback_db().reads(2))
            .saturating_add(fallback_db().writes(1))
    }
    fn emergency_override_proposal() -> Weight {
        Weight::from_parts(60_000_000, 4096)
            .saturating_add(fallback_db().reads(7))
            .saturating_add(fallback_db().writes(5))
    }
    fn commit_vote() -> Weight {
        Weight::from_parts(10_000_000, 1024)
            .saturating_add(fallback_db().reads(2))
            .saturating_add(fallback_db().writes(1))
    }
    fn reveal_vote() -> Weight {
        Weight::from_parts(15_000_000, 1536)
            .saturating_add(fallback_db().reads(3))
            .saturating_add(fallback_db().writes(3))
    }
    fn apply_pending_runtime_upgrade() -> Weight {
        Weight::from_parts(200_000_000, 512)
            .saturating_add(fallback_db().reads(2))
            .saturating_add(fallback_db().writes(2))
    }
    fn generate_exit_proof() -> Weight {
        Weight::from_parts(10_000_000, 512).saturating_add(fallback_db().reads(2))
    }
    fn ratify_constitutional_proposal() -> Weight {
        Weight::from_parts(20_000_000, 1024)
            .saturating_add(fallback_db().reads(3))
            .saturating_add(fallback_db().writes(1))
    }
    fn lock_chain_parameter() -> Weight {
        Weight::from_parts(15_000_000, 512)
            .saturating_add(fallback_db().reads(1))
            .saturating_add(fallback_db().writes(1))
    }
    fn unlock_chain_parameter() -> Weight {
        Weight::from_parts(15_000_000, 512)
            .saturating_add(fallback_db().reads(1))
            .saturating_add(fallback_db().writes(1))
    }
    fn veto_emergency() -> Weight {
        Weight::from_parts(25_000_000, 4096)
            .saturating_add(fallback_db().reads(204))
            .saturating_add(fallback_db().writes(202))
    }
    fn unlock_conviction() -> Weight {
        Weight::from_parts(20_000_000, 3515)
            .saturating_add(fallback_db().reads(1))
            .saturating_add(fallback_db().writes(2))
    }
    fn set_proposal_action() -> Weight {
        Weight::from_parts(30_000_000, 1024)
            .saturating_add(fallback_db().reads(2))
            .saturating_add(fallback_db().writes(1))
    }
}

#[cfg(test)]
mod mock;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod proptests;
