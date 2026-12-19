//! The walk over a format's bits.

/// Every bit a format's number holds, lowest first: the one walk over the bits, read by `parse` and `every`.
pub(super) fn every_bit() -> impl Iterator<Item = i64> {
    (0..i64::BITS).map(|shift| 1_i64 << shift)
}
