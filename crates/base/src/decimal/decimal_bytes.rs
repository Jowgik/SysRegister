//! The bytes of a decimal.

use super::exact::Decimal;
use crate::refusal::Refusal;

impl Decimal {
    /// The bytes of the decimal: its units, then its scale, each 8 big-endian. With the fact type, the one form the store and
    /// the leaf take.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut bytes = self.units.to_be_bytes().to_vec();
        bytes.extend_from_slice(&self.scale.digits().to_be_bytes());
        bytes
    }

    /// A stored decimal: its 16 bytes, each part through its own parser.
    ///
    /// # Errors
    /// `ValueBytesWrongLength` when the bytes are not 16; the refusals of `parse`.
    pub fn decode(bytes: &[u8]) -> Result<Self, Refusal> {
        let (units, scale) = bytes.split_at_checked(8).ok_or(Refusal::ValueBytesWrongLength)?;
        let units = <[u8; 8]>::try_from(units).map_err(|_wrong_length| Refusal::ValueBytesWrongLength)?;
        let scale = <[u8; 8]>::try_from(scale).map_err(|_wrong_length| Refusal::ValueBytesWrongLength)?;
        Self::parse(i64::from_be_bytes(units), i64::from_be_bytes(scale))
    }
}
