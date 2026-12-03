//! # BelizeChain Proximity Pallet
//!
//! Witnessed physical presence, for payments that require both parties to be in
//! Belize at the same time.
//!
//! ## Why this exists
//!
//! "The buyer must be in Belize" cannot be checked from an account id or a KYC
//! level — a foreigner can hold KYC L2. It needs a **witness** that saw the
//! account at a place. This pallet records that witness statement and nothing
//! else; it does not move money, and it does not decide whether presence is
//! enough for a given action. Those decisions belong to the consumer (land, in
//! the first instance).
//!
//! ## The two methods, and what each actually proves
//!
//! | Method | Witness | Proves | Does not prove |
//! |---|---|---|---|
//! | `InPersonTap` | A verified merchant | The account was at that merchant's counter | That the merchant is honest |
//! | `MeshNode` | Owner of a registered Belizean mesh node | The transaction came through a node claiming to be in Belize | That the node's self-reported location is true |
//!
//! Neither is cryptographic proof of geography. `InPersonTap` is the stronger of
//! the two: the merchant has a licensed business and a permanent on-chain record
//! at stake, whereas a mesh node's coordinates are self-reported and only
//! bounded by a box (`pallet_belize_mesh::geo`). Consumers that need the stronger
//! signal should require `InPersonTap` specifically.
//!
//! ## Invariants
//!
//! 1. **A witness cannot attest itself.** Paying yourself in your own shop is not
//!    presence, and allowing it would make every merchant its own bypass.
//! 2. **An attestation is bound to one account.** It cannot be handed to another.
//! 3. **An attestation expires**, and its lifetime is capped by
//!    [`Config::MaxAttestationTtl`] rather than chosen freely by the witness, so a
//!    single tap cannot authorise an action years later.
//! 4. **An attestation is single-use.** [`PresenceProvider::consume`] removes it,
//!    so one tap cannot authorise two transfers.
//! 5. **The witness must be KYC-verified.** There is a real identity behind every
//!    witness statement, which is what makes perjury costly.
//! 6. **The subject must be KYC-verified and unsanctioned**, checked at attest
//!    time so an invalid attestation is never created.
//! 7. **Every attestation and consumption is emitted as an event**, so the full
//!    history is reconstructable from the chain alone.

#![cfg_attr(not(feature = "std"), no_std)]

pub use pallet::*;
pub mod weights;
pub use weights::SubstrateWeight;

#[cfg(test)]
mod mock;
#[cfg(test)]
mod tests;

pub use pallet_belize_mesh::types::BelizeDistrict;

#[frame_support::pallet]
pub mod pallet {
    use super::*;
    use crate::weights::WeightInfo as _;
    use codec::DecodeWithMemTracking;
    use frame_support::pallet_prelude::*;
    use frame_system::pallet_prelude::*;
    use sp_runtime::traits::Saturating as _;

    /// How presence was witnessed.
    #[derive(
        Encode,
        Decode,
        DecodeWithMemTracking,
        Clone,
        Copy,
        PartialEq,
        Eq,
        Debug,
        TypeInfo,
        MaxEncodedLen,
    )]
    pub enum PresenceMethod {
        /// A verified merchant confirmed the account was at its counter.
        ///
        /// The stronger signal: the witness is a licensed, KYC-verified business
        /// with a permanent record at stake.
        InPersonTap,
        /// The transaction arrived through a registered Belizean mesh node.
        ///
        /// Weaker: the node's coordinates are self-reported. Bounded by the
        /// Belize box, not proven by it.
        MeshNode,
    }

    /// One witness statement that `subject` was present.
    #[derive(
        Encode, Decode, DecodeWithMemTracking, Clone, PartialEq, Eq, Debug, TypeInfo, MaxEncodedLen,
    )]
    #[scale_info(skip_type_params(T))]
    pub struct PresenceAttestation<T: Config> {
        /// The account that was present.
        pub subject: T::AccountId,
        /// The account that witnessed it. Never equal to `subject`.
        pub witness: T::AccountId,
        /// Which kind of witness this was.
        pub method: PresenceMethod,
        /// Where the witness is, for reporting and for same-district rules.
        pub district: BelizeDistrict,
        /// Block the presence was attested.
        pub attested_at: BlockNumberFor<T>,
        /// Block after which this attestation is worthless.
        pub expires_at: BlockNumberFor<T>,
    }

    /// Why a presence claim was refused.
    ///
    /// A plain enum rather than `DispatchError` so a consumer pallet can map it
    /// to its own error without string-matching.
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum PresenceError {
        /// No unconsumed attestation of the required method exists for this
        /// account.
        NoValidAttestation,
        /// An attestation exists but is older than the consumer allows.
        TooOld,
        /// The account is sanctioned.
        Sanctioned,
    }

    /// What the proximity pallet needs to know about merchants.
    pub trait MerchantRegistry<AccountId> {
        /// Whether `merchant` is a currently-verified merchant.
        ///
        /// Implemented in the runtime against `pallet_belize_oracle`'s merchant
        /// registry, so a merchant whose certification lapsed cannot witness.
        fn is_verified_merchant(merchant: &AccountId) -> bool;
    }

    /// What the proximity pallet needs to know about mesh nodes.
    pub trait MeshRegistry<AccountId> {
        /// Whether `who` owns an active mesh node registered inside Belize's
        /// bounding box.
        fn is_belizean_mesh_witness(who: &AccountId) -> bool;
    }

    /// What the proximity pallet needs to know about identity.
    pub trait IdentityGate<AccountId> {
        /// KYC level as `0..=3`, matching the identity pallet's `KycLevel`.
        fn kyc_level(account: &AccountId) -> u8;
        /// Whether the account is under sanction.
        fn is_sanctioned(account: &AccountId) -> bool;
    }

    /// The interface consumers use.
    ///
    /// Deliberately a *consuming* API: presence is a one-shot token, not a flag.
    /// A consumer that checked presence without consuming it would let one tap
    /// authorise an unbounded number of actions.
    pub trait PresenceProvider<AccountId, BlockNum> {
        /// Consume the newest valid attestation for `subject`.
        ///
        /// `required` narrows the accepted method — pass `Some(InPersonTap)` when
        /// the weaker mesh signal is not good enough.
        ///
        /// `max_age` bounds how old the attestation may be. It is applied in
        /// addition to the attestation's own expiry, so a consumer that needs
        /// fresh presence gets it regardless of what the witness chose.
        fn consume_presence(
            subject: &AccountId,
            required: Option<PresenceMethod>,
            max_age: BlockNum,
        ) -> Result<PresenceMethod, PresenceError>;

        /// Whether `subject` currently has a valid attestation, without
        /// consuming it. For UI and pre-flight checks only — never for
        /// authorisation, because it does not consume.
        fn has_presence(subject: &AccountId, required: Option<PresenceMethod>) -> bool;
    }

    #[pallet::config]
    pub trait Config: frame_system::Config {
        /// Verified merchants, for `InPersonTap`.
        type Merchants: MerchantRegistry<Self::AccountId>;
        /// Mesh node ownership, for `MeshNode`.
        type Mesh: MeshRegistry<Self::AccountId>;
        /// Identity and sanctions, for both witness and subject.
        type Identity: IdentityGate<Self::AccountId>;

        /// Longest lifetime a witness may grant.
        ///
        /// A witness chooses the TTL but cannot exceed this, so "present for land
        /// transfer" is bounded by runtime policy rather than by the merchant.
        #[pallet::constant]
        type MaxAttestationTtl: Get<BlockNumberFor<Self>>;

        /// Minimum KYC level for a witness.
        ///
        /// Non-zero on purpose: an anonymous witness makes perjury free, and the
        /// whole value of an attestation is that a real identity stands behind it.
        #[pallet::constant]
        type MinWitnessKyc: Get<u8>;

        /// Minimum KYC level for a subject.
        #[pallet::constant]
        type MinSubjectKyc: Get<u8>;

        /// How many unconsumed attestations one account may accumulate.
        ///
        /// Bounds storage: without it, an account could be attested to forever and
        /// the nonce list would grow without limit.
        #[pallet::constant]
        type MaxAttestationsPerSubject: Get<u32>;

        type WeightInfo: weights::WeightInfo;
    }

    /// On-chain storage version for this pallet.
    ///
    /// Declared so a future storage change has the same upgrade signal as every
    /// other Belize pallet: bump this and register a migration in the runtime's
    /// `Migrations` tuple, and the `every_belize_pallet_declares_matching_storage_version`
    /// test will notice if only one of the two happens.
    pub const STORAGE_VERSION: frame_support::traits::StorageVersion =
        frame_support::traits::StorageVersion::new(0);

    #[pallet::pallet]
    #[pallet::storage_version(STORAGE_VERSION)]
    pub struct Pallet<T>(_);

    /// Nonce of the next attestation. Global rather than per-subject so an
    /// attestation id is unique across the whole chain, which makes it
    /// unambiguous in events and in a consumer's own records.
    #[pallet::storage]
    #[pallet::getter(fn next_nonce)]
    pub type NextNonce<T: Config> = StorageValue<_, u64, ValueQuery>;

    /// Unconsumed attestation nonces for a subject, oldest first.
    ///
    /// Kept separately from the attestations themselves so a consumer can find
    /// the newest valid one in one read, without walking the nonce space.
    #[pallet::storage]
    pub type AttestationNonces<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        T::AccountId,
        BoundedVec<u64, T::MaxAttestationsPerSubject>,
        ValueQuery,
    >;

    /// Attestation records, keyed by subject and nonce.
    #[pallet::storage]
    pub type Attestations<T: Config> = StorageDoubleMap<
        _,
        Blake2_128Concat,
        T::AccountId,
        Twox64Concat,
        u64,
        PresenceAttestation<T>,
        OptionQuery,
    >;

    /// Attestations a witness has issued, for audit.
    ///
    /// A merchant that issues thousands of attestations is doing something the
    /// registry should surface; without this the only view is per-subject, which
    /// cannot answer "is this merchant a mill?"
    #[pallet::storage]
    #[pallet::getter(fn witnessed_count)]
    pub type WitnessedCount<T: Config> =
        StorageMap<_, Blake2_128Concat, T::AccountId, u32, ValueQuery>;

    #[pallet::event]
    #[pallet::generate_deposit(pub(super) fn deposit_event)]
    pub enum Event<T: Config> {
        /// A witness attested that an account was present.
        PresenceAttested {
            subject: T::AccountId,
            witness: T::AccountId,
            method: PresenceMethod,
            district: BelizeDistrict,
            nonce: u64,
            expires_at: BlockNumberFor<T>,
        },
        /// A consumer used an attestation. It is gone afterwards.
        PresenceConsumed {
            subject: T::AccountId,
            witness: T::AccountId,
            method: PresenceMethod,
            nonce: u64,
        },
        /// A witness withdrew an attestation before anyone used it.
        PresenceRevoked {
            subject: T::AccountId,
            witness: T::AccountId,
            nonce: u64,
        },
    }

    #[pallet::error]
    pub enum Error<T> {
        /// The caller cannot witness this method — not a verified merchant, or
        /// not the owner of a registered Belizean mesh node.
        NotAPermittedWitness,
        /// A witness tried to attest for itself.
        CannotWitnessSelf,
        /// The witness does not meet the KYC floor.
        WitnessKycTooLow,
        /// The subject does not meet the KYC floor.
        SubjectKycTooLow,
        /// The subject is sanctioned.
        SubjectSanctioned,
        /// The requested lifetime exceeds [`Config::MaxAttestationTtl`].
        TtlTooLong,
        /// The requested lifetime is zero, which would create a dead attestation.
        TtlZero,
        /// The subject already holds the maximum unconsumed attestations.
        TooManyPendingAttestations,
        /// No such attestation, or the caller is not its witness.
        AttestationNotFound,
        /// The nonce counter would overflow. Practically unreachable, handled
        /// rather than wrapped.
        NonceOverflow,
    }

    #[pallet::call]
    impl<T: Config> Pallet<T> {
        /// Witness that `subject` is physically present.
        ///
        /// The caller is the witness. `method` decides which registry the caller
        /// must belong to: `InPersonTap` needs a verified merchant, `MeshNode`
        /// needs the owner of an active Belizean mesh node.
        #[pallet::call_index(0)]
        #[pallet::weight(T::WeightInfo::attest_presence())]
        pub fn attest_presence(
            origin: OriginFor<T>,
            subject: T::AccountId,
            method: PresenceMethod,
            district: BelizeDistrict,
            ttl_blocks: BlockNumberFor<T>,
        ) -> DispatchResult {
            let witness = ensure_signed(origin)?;

            // A witness attesting itself is not presence, and would let every
            // merchant bypass the requirement for its own account.
            ensure!(witness != subject, Error::<T>::CannotWitnessSelf);

            let ttl_zero = ttl_blocks.is_zero();
            ensure!(!ttl_zero, Error::<T>::TtlZero);
            ensure!(
                ttl_blocks <= T::MaxAttestationTtl::get(),
                Error::<T>::TtlTooLong
            );

            // The witness must be a real identity. Checked before the registry
            // lookup so a failure cannot be used to probe which accounts are
            // merchants.
            let witness_kyc = T::Identity::kyc_level(&witness);
            ensure!(
                witness_kyc >= T::MinWitnessKyc::get(),
                Error::<T>::WitnessKycTooLow
            );

            let permitted = match method {
                PresenceMethod::InPersonTap => T::Merchants::is_verified_merchant(&witness),
                PresenceMethod::MeshNode => T::Mesh::is_belizean_mesh_witness(&witness),
            };
            ensure!(permitted, Error::<T>::NotAPermittedWitness);

            // The subject is validated at attest time, not at consume time, so an
            // attestation that exists is always one that was valid to create.
            ensure!(
                T::Identity::kyc_level(&subject) >= T::MinSubjectKyc::get(),
                Error::<T>::SubjectKycTooLow
            );
            ensure!(
                !T::Identity::is_sanctioned(&subject),
                Error::<T>::SubjectSanctioned
            );

            let current_block = <frame_system::Pallet<T>>::block_number();

            // Prune before the capacity check, so a subject whose old
            // attestations have all expired is not permanently blocked.
            let mut nonces = AttestationNonces::<T>::get(&subject);
            Self::prune_expired(&subject, &mut nonces, current_block);

            ensure!(
                nonces.try_push(0).is_ok(),
                Error::<T>::TooManyPendingAttestations
            );
            // `try_push` above proved there is room; pop the probe value.
            nonces.pop();

            let nonce = NextNonce::<T>::get();
            let next_nonce = nonce.checked_add(1).ok_or(Error::<T>::NonceOverflow)?;
            NextNonce::<T>::put(next_nonce);

            let expires_at = current_block.saturating_add(ttl_blocks);

            Attestations::<T>::insert(
                &subject,
                nonce,
                PresenceAttestation {
                    subject: subject.clone(),
                    witness: witness.clone(),
                    method,
                    district,
                    attested_at: current_block,
                    expires_at,
                },
            );

            nonces
                .try_push(nonce)
                .map_err(|_| Error::<T>::TooManyPendingAttestations)?;
            AttestationNonces::<T>::insert(&subject, nonces);

            WitnessedCount::<T>::mutate(&witness, |count| *count = count.saturating_add(1));

            Self::deposit_event(Event::PresenceAttested {
                subject,
                witness,
                method,
                district,
                nonce,
                expires_at,
            });

            Ok(())
        }

        /// Withdraw an attestation before anyone consumes it.
        ///
        /// Only the original witness may revoke. A subject cannot revoke its own
        /// presence claim, because that would let it clear a record — and the
        /// record is the point.
        #[pallet::call_index(1)]
        #[pallet::weight(T::WeightInfo::revoke_presence())]
        pub fn revoke_presence(
            origin: OriginFor<T>,
            subject: T::AccountId,
            nonce: u64,
        ) -> DispatchResult {
            let who = ensure_signed(origin)?;

            Attestations::<T>::try_mutate_exists(&subject, nonce, |maybe| -> DispatchResult {
                let attestation = maybe.as_ref().ok_or(Error::<T>::AttestationNotFound)?;
                ensure!(attestation.witness == who, Error::<T>::AttestationNotFound);

                *maybe = None;

                let mut nonces = AttestationNonces::<T>::get(&subject);
                nonces.retain(|n| *n != nonce);
                AttestationNonces::<T>::insert(&subject, nonces);

                Self::deposit_event(Event::PresenceRevoked {
                    subject: subject.clone(),
                    witness: who.clone(),
                    nonce,
                });

                Ok(())
            })
        }
    }

    impl<T: Config> Pallet<T> {
        /// Drop nonces whose attestations have expired or vanished.
        fn prune_expired(
            subject: &T::AccountId,
            nonces: &mut BoundedVec<u64, T::MaxAttestationsPerSubject>,
            current_block: BlockNumberFor<T>,
        ) {
            nonces.retain(|nonce| match Attestations::<T>::get(subject, nonce) {
                Some(attestation) => attestation.expires_at > current_block,
                None => false,
            });
        }
    }

    impl<T: Config> PresenceProvider<T::AccountId, BlockNumberFor<T>> for Pallet<T> {
        fn consume_presence(
            subject: &T::AccountId,
            required: Option<PresenceMethod>,
            max_age: BlockNumberFor<T>,
        ) -> Result<PresenceMethod, PresenceError> {
            if T::Identity::is_sanctioned(subject) {
                return Err(PresenceError::Sanctioned);
            }

            let current_block = <frame_system::Pallet<T>>::block_number();
            let mut nonces = AttestationNonces::<T>::get(subject);

            // Newest first: the freshest attestation is the most defensible one,
            // and consuming it leaves older ones available if this attempt fails.
            let mut chosen: Option<(u64, PresenceMethod)> = None;
            let mut saw_too_old = false;

            for &nonce in nonces.iter().rev() {
                let Some(attestation) = Attestations::<T>::get(subject, nonce) else {
                    continue;
                };
                if attestation.expires_at <= current_block {
                    continue;
                }
                if let Some(want) = required {
                    if attestation.method != want {
                        continue;
                    }
                }
                // A consumer may demand fresher presence than the witness granted.
                let age = current_block.saturating_sub(attestation.attested_at);
                if age > max_age {
                    saw_too_old = true;
                    continue;
                }
                chosen = Some((nonce, attestation.method));
                break;
            }

            let Some((nonce, method)) = chosen else {
                return Err(if saw_too_old {
                    PresenceError::TooOld
                } else {
                    PresenceError::NoValidAttestation
                });
            };

            // Consume: remove the record and drop its nonce. Both must happen or
            // the same tap could authorise a second action.
            let witness = Attestations::<T>::take(subject, nonce)
                .map(|attestation| attestation.witness)
                .ok_or(PresenceError::NoValidAttestation)?;

            nonces.retain(|n| *n != nonce);
            AttestationNonces::<T>::insert(subject, nonces);

            Self::deposit_event(Event::PresenceConsumed {
                subject: subject.clone(),
                witness,
                method,
                nonce,
            });

            Ok(method)
        }

        fn has_presence(subject: &T::AccountId, required: Option<PresenceMethod>) -> bool {
            if T::Identity::is_sanctioned(subject) {
                return false;
            }

            let current_block = <frame_system::Pallet<T>>::block_number();
            AttestationNonces::<T>::get(subject)
                .iter()
                .rev()
                .any(|nonce| match Attestations::<T>::get(subject, nonce) {
                    Some(attestation) => {
                        attestation.expires_at > current_block
                            && required.is_none_or(|want| attestation.method == want)
                    }
                    None => false,
                })
        }
    }
}
