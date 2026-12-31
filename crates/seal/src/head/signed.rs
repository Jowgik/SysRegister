//! A head with the sealer's signature.

use super::unsigned::Head;
use crate::refusal::Refusal;
use crate::sequence;
use base::id::Uuid;
use base::leaf;

/// A head with the sealer's signature, as the head store holds it. Its signature is not trusted until `published` has
/// checked it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedHead {
    pub(super) head: Head,
    pub(super) signature: [u8; 64],
}

impl SignedHead {
    /// A head and the signature the sealer made over its message.
    #[must_use]
    pub const fn signed(head: Head, signature: [u8; 64]) -> Self {
        Self { head, signature }
    }

    /// A signed head as the head store returns it: its number, head and signature are raw values, parsed here.
    ///
    /// # Errors
    /// `SequenceNotPositive` when the number is below 1; the abstract unit's `LeafNotThirtyTwoBytes` when the head is not 32
    /// bytes; `SignatureNotSixtyFourBytes` when the signature is not 64.
    pub fn parse(wall: Uuid, sequence: i64, head: &[u8], signature: &[u8]) -> Result<Self, Refusal> {
        let head = Head { wall, sequence: sequence::parse(sequence)?, block: leaf::parse(head)? };
        let signature = <[u8; 64]>::try_from(signature).map_err(|_length| Refusal::SignatureNotSixtyFourBytes)?;
        Ok(Self { head, signature })
    }

    /// The head signed.
    #[must_use]
    pub const fn head(&self) -> &Head {
        &self.head
    }

    /// The signature's 64 bytes.
    #[must_use]
    pub const fn signature(&self) -> [u8; 64] {
        self.signature
    }
}
