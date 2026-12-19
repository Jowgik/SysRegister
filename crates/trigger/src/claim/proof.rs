//! The proof of a claim.

use crate::refusal::Refusal;
use base::id::Uuid;

/// The proof of a claim: the key that made it and the Ed25519 signature it came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proof {
    pub(super) key: Uuid,
    pub(super) signature: [u8; 64],
}

impl Proof {
    /// Bytes naming a proof: a delivery's or a stored row's (`Received::restored`).
    ///
    /// # Errors
    /// `ProofNotSixtyFourBytes` when they are not 64.
    pub(super) fn parse(key: Uuid, signature: &[u8]) -> Result<Self, Refusal> {
        let signature = <[u8; 64]>::try_from(signature).map_err(|_wrong_length| Refusal::ProofNotSixtyFourBytes)?;
        Ok(Self { key, signature })
    }

    /// The key that made the proof.
    #[must_use]
    pub const fn key(&self) -> Uuid {
        self.key
    }

    /// The proof's 64 bytes.
    #[must_use]
    pub const fn signature(&self) -> &[u8; 64] {
        &self.signature
    }
}
