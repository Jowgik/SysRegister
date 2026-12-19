//! The one hash formula of a leaf.

use super::domain::Domain;
use super::field::Field;
use crate::refusal::Refusal;
use sha2::{Digest, Sha256};

impl Domain {
    /// The leaf of `fields` in this domain: a sha256 digest made by the one formula, held as a plain 32-byte private field by
    /// the unit it belongs to (founder-rulings.md#atoms-and-units, 2026-11-12, "agreed with the recommendation."; ban 17).
    ///
    /// # Errors
    /// `FieldTooLong` when a text or bytes field is longer than 4,294,967,295 bytes.
    pub fn leaf(&self, fields: &[Field<'_>]) -> Result<[u8; 32], Refusal> {
        let mut hash = Sha256::new();
        hash.update([self.tag()]);
        for field in fields {
            field.feed(&mut hash)?;
        }
        Ok(hash.finalize().into())
    }

    const fn tag(&self) -> u8 {
        match self {
            Self::TreeLeaf => 0x00,
            Self::TreeNode => 0x01,
            Self::Record => 0x10,
            Self::Trigger => 0x11,
            Self::Action => 0x12,
            Self::Transaction => 0x13,
            Self::Node => 0x15,
            Self::Block => 0x20,
            Self::Row => 0x30,
            Self::Command => 0x14,
        }
    }
}

impl Field<'_> {
    fn feed(&self, hash: &mut Sha256) -> Result<(), Refusal> {
        match self {
            Self::Id(id) => {
                hash.update([1_u8]);
                hash.update(id.as_bytes());
            }
            Self::Time(time) => {
                hash.update([2_u8]);
                hash.update(time.to_be_bytes());
            }
            Self::Leaf(leaf) => {
                hash.update([3_u8]);
                hash.update(leaf);
            }
            Self::Int(number) => {
                hash.update([4_u8]);
                hash.update(number.to_be_bytes());
            }
            Self::Flag(flag) => {
                hash.update([5_u8, u8::from(*flag)]);
            }
            Self::Text(text) => {
                hash.update([6_u8]);
                Self::sized(hash, text.as_bytes())?;
            }
            Self::Bytes(bytes) => {
                hash.update([7_u8]);
                Self::sized(hash, bytes)?;
            }
            Self::Absent => {
                hash.update([8_u8]);
            }
        }
        Ok(())
    }

    fn sized(hash: &mut Sha256, bytes: &[u8]) -> Result<(), Refusal> {
        let length = u32::try_from(bytes.len()).map_err(|_too_long| Refusal::FieldTooLong)?;
        hash.update(length.to_be_bytes());
        hash.update(bytes);
        Ok(())
    }
}
