//! The reading of a decimal from outside text.

use super::exact::Decimal;
use crate::refusal::Refusal;

impl Decimal {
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
