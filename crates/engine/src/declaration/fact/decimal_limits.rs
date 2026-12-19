//! The limits of a decimal.

use super::span::Span;
use base::decimal::Scale;

/// The limits of a decimal: the digits after the point every value of the fact holds (a value of another scale is refused), and
/// the least and the most whole units a value may be at that scale, both admitted. At one scale the units order the values, so
/// the range is a comparison of whole numbers and no decimal is multiplied or rounded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecimalLimits {
    pub(super) scale: Scale,
    pub(super) units: Span,
}

impl DecimalLimits {
    /// The scale every value holds.
    #[must_use]
    pub fn scale(&self) -> Scale {
        self.scale.clone()
    }

    /// The least and the most whole units.
    #[must_use]
    pub fn units(&self) -> Span {
        self.units.clone()
    }
}
