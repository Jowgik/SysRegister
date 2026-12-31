//! What the value of a fact is.

use super::fact_type::FactType;
use crate::amount;
use crate::blob;
use crate::codec::Take;
use crate::decimal::Decimal;
use crate::refusal::Refusal;
use crate::text;
use crate::time;

/// The value of a fact: one typed variant, each holding a value made by its own parser. The one definition of a fact's value:
/// stated, checked, stored and read back, it is this type; that it passed its declaration's limits is the engine's check.
/// Every variant is `#[non_exhaustive]`, so outside this crate a value is made only by its constructor, which runs the
/// variant's parser (`time`, `amount`, `text`, `bytes`), and is matched with `..`: no crate holds a fact value no parser made.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FactValue {
    /// A moment, such as an invoice date (a date a record carries is a fact).
    #[non_exhaustive]
    Time(i64),
    /// A quantity in whole minor units.
    #[non_exhaustive]
    Amount(i64),
    /// A yes or no.
    #[non_exhaustive]
    YesNo(bool),
    /// Text.
    #[non_exhaustive]
    Text(String),
    /// Bytes.
    #[non_exhaustive]
    Bytes(Vec<u8>),
    /// A whole number, such as a count; it is no amount and moves no value.
    #[non_exhaustive]
    Number(i64),
    /// An exact decimal, such as a rate of 0.0825 or a price of 12.3456; it is no amount and moves no value.
    #[non_exhaustive]
    Decimal(Decimal),
}

impl FactValue {
    /// A moment, through the one parser of a time.
    ///
    /// # Errors
    /// `TimeBeforeEpoch`.
    pub fn time(at: i64) -> Result<Self, Refusal> {
        Ok(Self::Time(time::parse(at)?))
    }

    /// A quantity in whole minor units, through the one parser of an amount.
    ///
    /// # Errors
    /// `AmountOutOfRange` for the lowest i64.
    pub fn amount(minor: i64) -> Result<Self, Refusal> {
        Ok(Self::Amount(amount::parse_minor(minor)?))
    }

    /// A yes or no: every flag is one.
    #[must_use]
    pub const fn yes_no(flag: bool) -> Self {
        Self::YesNo(flag)
    }

    /// Text, through the one parser of a fact's text.
    ///
    /// # Errors
    /// `TextTooLong`.
    pub fn text(stated: impl AsRef<str>) -> Result<Self, Refusal> {
        Ok(Self::Text(text::parse(stated.as_ref())?))
    }

    /// Bytes, through the one parser of a fact's bytes.
    ///
    /// # Errors
    /// `BlobTooLong`.
    pub fn bytes(stated: impl AsRef<[u8]>) -> Result<Self, Refusal> {
        Ok(Self::Bytes(blob::parse(stated.as_ref())?))
    }

    /// A whole number: every i64 is one.
    #[must_use]
    pub const fn number(number: i64) -> Self {
        Self::Number(number)
    }

    /// An exact decimal, through the one parser of a decimal: its whole units and its scale, the digits after the point.
    ///
    /// # Errors
    /// `DecimalScaleTooLarge` for a scale outside 0 to 18; `DecimalOutOfRange` for the lowest i64.
    pub fn decimal(units: i64, scale: i64) -> Result<Self, Refusal> {
        Ok(Self::Decimal(Decimal::parse(units, scale)?))
    }

    /// An exact decimal from outside text such as `0.0825`, through the one parser of a decimal's text.
    ///
    /// # Errors
    /// `DecimalMalformed`, `DecimalScaleTooLarge` or `DecimalOutOfRange`.
    pub fn decimal_text(stated: impl AsRef<str>) -> Result<Self, Refusal> {
        Ok(Self::Decimal(Decimal::from_text(stated.as_ref())?))
    }

    /// Which type this value is.
    #[must_use]
    pub const fn fact_type(&self) -> FactType {
        match self {
            Self::Time(_) => FactType::Time,
            Self::Amount(_) => FactType::Amount,
            Self::YesNo(_) => FactType::YesNo,
            Self::Text(_) => FactType::Text,
            Self::Bytes(_) => FactType::Bytes,
            Self::Number(_) => FactType::Number,
            Self::Decimal(_) => FactType::Decimal,
        }
    }

    /// The text a text value holds, as its parser made it, or the refusal `refused` the caller names a value of another type with.
    /// With `number_or`, `time_or` and `bytes_or`, the one reader of a value's content, so no caller decodes its bytes again and no
    /// caller reads the other case as an absence.
    ///
    /// # Errors
    /// `refused`, for a value of another type.
    pub fn text_or<R>(&self, refused: R) -> Result<&str, R> {
        match self {
            Self::Text(text) => Ok(text.as_str()),
            Self::Time(_) | Self::Amount(_) | Self::YesNo(_) | Self::Bytes(_) | Self::Number(_) | Self::Decimal(_) => Err(refused),
        }
    }

    /// The number a number value holds, or the caller's refusal `refused`.
    ///
    /// # Errors
    /// `refused`, for a value of another type.
    pub fn number_or<R>(&self, refused: R) -> Result<i64, R> {
        match self {
            Self::Number(number) => Ok(*number),
            Self::Time(_) | Self::Amount(_) | Self::YesNo(_) | Self::Text(_) | Self::Bytes(_) | Self::Decimal(_) => Err(refused),
        }
    }

    /// The moment a time value holds, or the caller's refusal `refused`.
    ///
    /// # Errors
    /// `refused`, for a value of another type.
    pub fn time_or<R>(&self, refused: R) -> Result<i64, R> {
        match self {
            Self::Time(at) => Ok(*at),
            Self::Amount(_) | Self::YesNo(_) | Self::Text(_) | Self::Bytes(_) | Self::Number(_) | Self::Decimal(_) => Err(refused),
        }
    }

    /// The bytes a bytes value holds, or the caller's refusal `refused`.
    ///
    /// # Errors
    /// `refused`, for a value of another type.
    pub fn bytes_or<R>(&self, refused: R) -> Result<&[u8], R> {
        match self {
            Self::Bytes(bytes) => Ok(bytes.as_slice()),
            Self::Time(_) | Self::Amount(_) | Self::YesNo(_) | Self::Text(_) | Self::Number(_) | Self::Decimal(_) => Err(refused),
        }
    }

    /// The value's bytes: a time's, an amount's or a number's 8 big-endian, a decimal's units then its scale, each 8 big-endian, a yes/no's 1, text as UTF-8, bytes as they are.
    /// With `fact_type`, the one form the store and the leaf take.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        match self {
            Self::Time(time) => time.to_be_bytes().to_vec(),
            Self::Amount(amount) => amount.to_be_bytes().to_vec(),
            Self::YesNo(flag) => vec![u8::from(*flag)],
            Self::Text(text) => text.as_str().as_bytes().to_vec(),
            Self::Bytes(blob) => blob.clone(),
            Self::Number(number) => number.to_be_bytes().to_vec(),
            Self::Decimal(decimal) => decimal.encode(),
        }
    }

    /// A stored value: its type and its bytes.
    ///
    /// # Errors
    /// `ValueBytesWrongLength`, `ValueFlagInvalid`, `ValueNotUtf8`, `AmountOutOfRange`, `TextTooLong`, `BlobTooLong`, or
    /// `TimeBeforeEpoch`, `DecimalScaleTooLarge` or `DecimalOutOfRange`.
    pub fn decode(fact_type: &FactType, bytes: &[u8]) -> Result<Self, Refusal> {
        Self::decode_by::<&[u8]>(fact_type, bytes)
    }

    /// A value read from its type and its bytes, whoever they are from: `T` is their source, which names its own refusal of bytes that
    /// are no value of the type.
    ///
    /// # Errors
    /// As `decode` for the store's bytes; for a caller's, `SentValueBytesWrongLength`, `SentValueFlagInvalid` and `SentValueNotUtf8` in
    /// place of the first three.
    pub fn decode_by<'a, T: Take<'a>>(fact_type: &FactType, bytes: &'a [u8]) -> Result<Self, Refusal> {
        match fact_type {
            FactType::Time => Ok(Self::Time(time::parse(Self::whole::<T>(bytes)?)?)),
            FactType::Amount => Ok(Self::Amount(amount::parse_minor(Self::whole::<T>(bytes)?)?)),
            FactType::YesNo => Self::flag::<T>(bytes),
            FactType::Text => {
                let text = std::str::from_utf8(bytes).map_err(|_not_utf8| T::named(Refusal::ValueNotUtf8, Refusal::SentValueNotUtf8))?;
                Ok(Self::Text(text::parse(text)?))
            }
            FactType::Bytes => Ok(Self::Bytes(blob::parse(bytes)?)),
            FactType::Number => Ok(Self::Number(Self::whole::<T>(bytes)?)),
            FactType::Decimal => Ok(Self::Decimal(Decimal::decode_by::<T>(bytes)?)),
        }
    }

    /// The 64-bit number a time, an amount or a number is held as.
    fn whole<'a, T: Take<'a>>(bytes: &[u8]) -> Result<i64, Refusal> {
        let held = <[u8; 8]>::try_from(bytes).map_err(|_wrong_length| T::named(Refusal::ValueBytesWrongLength, Refusal::SentValueBytesWrongLength))?;
        Ok(i64::from_be_bytes(held))
    }

    fn flag<'a, T: Take<'a>>(bytes: &[u8]) -> Result<Self, Refusal> {
        let [byte] = <[u8; 1]>::try_from(bytes).map_err(|_wrong_length| T::named(Refusal::ValueBytesWrongLength, Refusal::SentValueBytesWrongLength))?;
        match byte {
            0 => Ok(Self::YesNo(false)),
            1 => Ok(Self::YesNo(true)),
            2..=u8::MAX => Err(T::named(Refusal::ValueFlagInvalid, Refusal::SentValueFlagInvalid)),
        }
    }
}
