//! A run of the ordered facts that Postgres puts in order by their bytes.

/// A run of the ordered facts that Postgres puts in order by their bytes: the negative whole numbers, whose bytes begin at 0x80 or
/// above, and the rest, whose bytes sort below them. A whole number is in order across the two in the order negatives, others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Segment {
    /// The whole numbers below zero.
    Negative,
    /// Every other value: the whole numbers from zero, a yes or no, a text.
    Other,
}

/// The first byte of a negative whole number's 8 bytes, the least: the byte string of one byte holding it is below every negative's
/// 8 bytes and above every other whole number's.
pub(super) const NEGATIVE_FROM: u8 = 0x80;
