//! The count of a decimal's digits after the point.

use crate::refusal::Refusal;

/// The digits after the point, 0 to 18: the most digits whose whole units still fit an i64 (999,999,999,999,999,999 is 18
/// digits; Yardik's `numeric(18,8)` is within it). Numbered once, here; a number past 18 is no case.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Scale {
    /// No digit after the point.
    S0,
    /// One digit.
    S1,
    /// Two digits.
    S2,
    /// Three digits.
    S3,
    /// Four digits.
    S4,
    /// Five digits.
    S5,
    /// Six digits.
    S6,
    /// Seven digits.
    S7,
    /// Eight digits.
    S8,
    /// Nine digits.
    S9,
    /// Ten digits.
    S10,
    /// Eleven digits.
    S11,
    /// Twelve digits.
    S12,
    /// Thirteen digits.
    S13,
    /// Fourteen digits.
    S14,
    /// Fifteen digits.
    S15,
    /// Sixteen digits.
    S16,
    /// Seventeen digits.
    S17,
    /// Eighteen digits.
    S18,
}

crate::numbered!(
    Scale, digits, Refusal::DecimalScaleTooLarge,
    S0 = 0, S1 = 1, S2 = 2, S3 = 3, S4 = 4, S5 = 5, S6 = 6, S7 = 7, S8 = 8, S9 = 9, S10 = 10, S11 = 11, S12 = 12, S13 = 13,
    S14 = 14, S15 = 15, S16 = 16, S17 = 17, S18 = 18
);
