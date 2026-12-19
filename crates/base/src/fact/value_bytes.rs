//! The bytes of a fact's value.

use super::fact_type::FactType;
use super::value::FactValue;
use crate::amount;
use crate::blob;
use crate::decimal::Decimal;
use crate::refusal::Refusal;
use crate::text;
use crate::time;

impl FactValue {
    /// The value's bytes: a time's, an amount's or a number's 8 big-endian, a decimal's units then its scale, each 8 big-endian, a yes/no's 1, text as UTF-8, bytes as they are.
    /// With `fact_type`, the one form the store and the leaf take.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        match self {
            Self::Time(time) => time.to_be_bytes().to_vec(),
            Self::Amount(amount) => amount.to_be_bytes().to_vec(),
            Self::YesNo(flag) => vec![u8::from(*flag)],
            Self::Text(text) => text.as_str().as_bytes().to_vec(),
            Self::Bytes(blob) => blob.to_vec(),
            Self::Number(number) => number.to_be_bytes().to_vec(),
            Self::Decimal(decimal) => decimal.encode(),
        }
    }

    /// A stored value: its type and its bytes.
    ///
    /// # Errors
    /// `ValueBytesWrongLength`, `ValueFlagInvalid`, `ValueNotUtf8`, `AmountOutOfRange`, `TextTooLong`, `BlobTooLong`, or
    /// `TimeBeforeEpoch`, `DecimalScaleTooLarge` or `DecimalOutOfRange`.
    pub fn decode(fact_type: FactType, bytes: &[u8]) -> Result<Self, Refusal> {
        match fact_type {
            FactType::Time => Ok(Self::Time(time::parse(i64::from_be_bytes(Self::array(bytes)?))?)),
            FactType::Amount => Ok(Self::Amount(amount::parse_minor(i64::from_be_bytes(Self::array(bytes)?))?)),
            FactType::YesNo => Self::flag(bytes),
            FactType::Text => {
                let text = std::str::from_utf8(bytes).map_err(|_not_utf8| Refusal::ValueNotUtf8)?;
                Ok(Self::Text(text::parse(text)?))
            }
            FactType::Bytes => Ok(Self::Bytes(blob::parse(bytes)?)),
            FactType::Number => Ok(Self::Number(i64::from_be_bytes(Self::array(bytes)?))),
            FactType::Decimal => Ok(Self::Decimal(Decimal::decode(bytes)?)),
        }
    }

    fn array<const N: usize>(bytes: &[u8]) -> Result<[u8; N], Refusal> {
        <[u8; N]>::try_from(bytes).map_err(|_wrong_length| Refusal::ValueBytesWrongLength)
    }

    fn flag(bytes: &[u8]) -> Result<Self, Refusal> {
        let [byte] = Self::array::<1>(bytes)?;
        match byte {
            0 => Ok(Self::YesNo(false)),
            1 => Ok(Self::YesNo(true)),
            2..=u8::MAX => Err(Refusal::ValueFlagInvalid),
        }
    }
}
