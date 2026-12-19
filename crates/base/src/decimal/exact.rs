//! What an exact decimal is.

use super::scale::Scale;
use crate::refusal::Refusal;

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
}
