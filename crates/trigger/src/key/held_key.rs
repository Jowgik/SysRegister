//! One key of a set.

use super::key_end::KeyEnd;
use super::key_meta::KeyMeta;
use super::length::KEY_BYTES;
use super::public_key::PublicKey;
use super::validity::Validity;
use crate::refusal::Refusal;
use base::id::Uuid;
use ed25519_dalek::Signature;
use std::borrow::Borrow;
use std::cmp::Ordering;

/// A public key and when it is valid: one key of a set. It compares and orders by its id alone.
#[derive(Debug, Clone)]
pub struct HeldKey {
    public: PublicKey,
    valid: Validity,
    meta: Option<KeyMeta>,
}

impl HeldKey {
    /// A public key valid from `start` until `end`.
    ///
    /// # Errors
    /// `KeyEndsBeforeStart` when it ends at or before the time it starts.
    pub fn new(public: PublicKey, start: i64, end: KeyEnd) -> Result<Self, Refusal> {
        Ok(Self { public, valid: Validity::parse(start, end)?, meta: None })
    }

    /// The same key with the metadata its begin act recorded.
    #[must_use]
    pub fn with_meta(mut self, meta: Option<KeyMeta>) -> Self {
        self.meta = meta;
        self
    }

    /// The metadata its begin act recorded, none for a key begun before keys carried metadata.
    #[must_use]
    pub const fn meta(&self) -> Option<&KeyMeta> {
        self.meta.as_ref()
    }

    /// The origin the key proves for.
    #[must_use]
    pub const fn origin(&self) -> Uuid {
        self.public.origin
    }

    /// The key's id.
    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.public.id
    }

    /// The agent the key belongs to: the only agent a claim it proves may name.
    #[must_use]
    pub const fn agent(&self) -> Uuid {
        self.public.agent
    }

    /// The public key's 32 bytes.
    #[must_use]
    pub fn bytes(&self) -> [u8; KEY_BYTES] {
        self.public.bytes()
    }

    /// When the key is valid.
    #[must_use]
    pub fn validity(&self) -> Validity {
        self.valid.clone()
    }

    /// Whether the key is valid at a time.
    ///
    /// # Errors
    /// `KeyNotYetValid` before its start; `KeyEnded` at or after its end.
    pub fn valid_at(&self, at: i64) -> Result<(), Refusal> {
        self.valid.holds(at)
    }

    /// Whether `signature` is the signature of `message` under this key, by the strict check of RFC 8032 (a malleable or
    /// small-order signature is refused).
    pub(crate) fn verify(&self, message: &[u8; 32], signature: &[u8; 64]) -> Result<(), Refusal> {
        self.public.key.verify_strict(message, &Signature::from_bytes(signature)).map_err(|_differs| Refusal::ProofDoesNotMatch)
    }
}

/// A key is the same key as another by its id alone.
impl PartialEq for HeldKey {
    fn eq(&self, other: &Self) -> bool {
        self.public.id == other.public.id
    }
}

impl Eq for HeldKey {}

impl PartialOrd for HeldKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Keys order by their ids, so a set of keys is found by a key id.
impl Ord for HeldKey {
    fn cmp(&self, other: &Self) -> Ordering {
        self.public.id.cmp(&other.public.id)
    }
}

/// A key is found in a set by the id it holds: its equality and order are its id's.
impl Borrow<Uuid> for HeldKey {
    fn borrow(&self) -> &Uuid {
        &self.public.id
    }
}
