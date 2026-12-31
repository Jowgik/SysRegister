//! A decimal fact (docs/research/decimal-facts.md; founder-rulings.md#atoms-and-units, 2026-11-12, "add number."; design.md
//! principle 5: "The core never computes a business value. The caller states it; the core verifies it."): an exact decimal
//! held as whole units and a scale, the count of digits after the point. 1,450.1234 is 14,501,234 units at scale 4. No float
//! stands anywhere: the units are an i64 and the scale is a closed case of `Scale`, so a value with a scale the engine does
//! not hold cannot be made. The value carries its own scale, so a stored row reads back to the same number with no
//! declaration beside it; that the scale is the one the fact's declaration states is the engine's check (design.md section 6,
//! step 5). The core never adds, multiplies or rounds a decimal: it parses, stores, hashes and compares.

pub mod scale;

use crate::codec::Take;
use crate::refusal::Refusal;
use std::cmp::Ordering;

/// An exact decimal: whole units and a scale. Its fields are private and it is made by `parse`, `from_text` or `decode`, so no
/// decimal holds the lowest i64 or a scale past 18.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Decimal {
    pub(super) units: i64,
    pub(super) scale: Scale,
}

impl Decimal {
    /// Outside or stored units and a scale naming a decimal.
    ///
    /// # Errors
    /// `DecimalScaleTooLarge` for a scale outside 0 to 18; `DecimalOutOfRange` for the lowest i64, which has no negation, as an
    /// amount's minor units have none (`amount::parse_minor`).
    pub const fn parse(units: i64, scale: i64) -> Result<Self, Refusal> {
        let scale = match Scale::from_number(scale) {
            Ok(scale) => scale,
            Err(refusal) => return Err(refusal),
        };
        if units == i64::MIN { Err(Refusal::DecimalOutOfRange) } else { Ok(Self { units, scale }) }
    }

    /// The whole units: 14,501,234 for 1,450.1234.
    #[must_use]
    pub const fn units(&self) -> i64 {
        self.units
    }

    /// The scale.
    #[must_use]
    pub fn scale(&self) -> Scale {
        self.scale.clone()
    }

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
        Self::decode_by::<&[u8]>(bytes)
    }

    /// A decimal read from its 16 bytes, whoever they are from: `T` is their source, which names its own refusal of another length.
    ///
    /// # Errors
    /// `ValueBytesWrongLength` when the store's bytes are not 16, `SentValueBytesWrongLength` when a caller's are not; the refusals of
    /// `parse`.
    pub fn decode_by<'a, T: Take<'a>>(bytes: &[u8]) -> Result<Self, Refusal> {
        let wrong_length = || T::named(Refusal::ValueBytesWrongLength, Refusal::SentValueBytesWrongLength);
        let (units, scale) = bytes.split_at_checked(8).ok_or_else(wrong_length)?;
        let units = <[u8; 8]>::try_from(units).map_err(|_wrong_length| wrong_length())?;
        let scale = <[u8; 8]>::try_from(scale).map_err(|_wrong_length| wrong_length())?;
        Self::parse(i64::from_be_bytes(units), i64::from_be_bytes(scale))
    }

    /// How this decimal stands to another as a number, at any two scales: 1.50 equals 1.5. Exact, with no float, no widening
    /// and no multiplication: the finer decimal's units are cut at the coarser scale by a floor division, and what is left over
    /// settles a tie. This is the order of two values at two scales; two values of one declared scale are compared by their units.
    #[must_use]
    pub fn compare(&self, other: &Self) -> Ordering {
        match self.scale.digits().cmp(&other.scale.digits()) {
            Ordering::Equal => self.units.cmp(&other.units),
            Ordering::Less => Self::coarse_against_fine(self.units, &self.scale, other),
            Ordering::Greater => Self::coarse_against_fine(other.units, &other.scale, self).reverse(),
        }
    }

    /// `coarse` units at `scale` against `fine`, a decimal of a finer scale. With P the ratio of the two scales (ten to the
    /// difference of their digits), fine units = q * P + r with 0 <= r < P. Then coarse * P is below fine units when coarse is
    /// below q, or equal to q with r above 0; equal when coarse is q with r = 0; above when coarse is above q. The fine units are
    /// cut by one floor division by ten for each digit the scales differ by, which gives q, and r is above 0 exactly when a
    /// digit cut is: the digits of a scale are read from `Scale::digits` alone.
    fn coarse_against_fine(coarse: i64, scale: &Scale, fine: &Self) -> Ordering {
        let mut quotient = fine.units;
        let mut tail = Ordering::Equal;
        for _digit in scale.digits()..fine.scale.digits() {
            tail = tail.min(0_i64.cmp(&quotient.rem_euclid(10)));
            quotient = quotient.div_euclid(10);
        }
        match coarse.cmp(&quotient) {
            Ordering::Equal => tail,
            ordered @ (Ordering::Less | Ordering::Greater) => ordered,
        }
    }

    /// Outside text naming a decimal: an optional minus, digits, and optionally a point with digits after it, such as `-0.0825`
    /// or `1450`. The scale is the count of digits after the point, so `1.50` is 150 units at scale 2 and is a different value
    /// from `1.5`: the declaration of the fact says which scale is held. No exponent, no space, no leading plus, no bare point.
    ///
    /// # Errors
    /// `DecimalMalformed` for any other text; `DecimalScaleTooLarge` for more than 18 digits after the point;
    /// `DecimalOutOfRange` when the units do not fit an i64.
    pub fn from_text(stated: &str) -> Result<Self, Refusal> {
        let (negative, body) = match stated.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, stated),
        };
        let (whole, after) = match body.split_once('.') {
            Some((whole, after)) => (whole, after),
            None => (body, ""),
        };
        let has_point = body.contains('.');
        if whole.is_empty() || (has_point && after.is_empty()) {
            return Err(Refusal::DecimalMalformed);
        }
        let mut units: i64 = 0;
        for byte in whole.bytes().chain(after.bytes()) {
            let digit = char::from(byte).to_digit(10).ok_or(Refusal::DecimalMalformed)?;
            units = units.checked_mul(10).and_then(|shifted| shifted.checked_add(i64::from(digit))).ok_or(Refusal::DecimalOutOfRange)?;
        }
        let units = if negative { units.checked_neg().ok_or(Refusal::DecimalOutOfRange)? } else { units };
        let scale = i64::try_from(after.len()).map_err(|_too_long| Refusal::DecimalScaleTooLarge)?;
        Self::parse(units, scale)
    }
}

pub use scale::Scale;
