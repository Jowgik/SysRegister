//! The one hash formula of a leaf.

use super::domain::Domain;
use super::field::Field;
use crate::hashed::feed;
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
        feed(&mut hash, &[&[self.tag()]]);
        for field in fields {
            field.fed(&mut hash)?;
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
    fn fed(&self, hash: &mut Sha256) -> Result<(), Refusal> {
        match self {
            Self::Id(id) => feed(hash, &[&[1_u8], id.as_bytes()]),
            Self::Time(time) => feed(hash, &[&[2_u8], &time.to_be_bytes()]),
            Self::Leaf(leaf) => feed(hash, &[&[3_u8], leaf]),
            Self::Int(number) => feed(hash, &[&[4_u8], &number.to_be_bytes()]),
            Self::Flag(flag) => feed(hash, &[&[5_u8, u8::from(*flag)]]),
            Self::Text(text) => feed(hash, &[&[6_u8], &Self::length(text.as_bytes())?, text.as_bytes()]),
            Self::Bytes(bytes) => feed(hash, &[&[7_u8], &Self::length(bytes)?, bytes]),
            Self::Absent => feed(hash, &[&[8_u8]]),
        }
        Ok(())
    }

    /// The length written before text and bytes: 4 bytes, big-endian.
    fn length(bytes: &[u8]) -> Result<[u8; 4], Refusal> {
        u32::try_from(bytes.len()).map(u32::to_be_bytes).map_err(|_too_long| Refusal::FieldTooLong)
    }
}
