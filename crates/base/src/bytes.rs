//! Byte units: one owner for binary sizes used by limits and policy terms.

/// Bytes in one KiB.
pub const KIB: u64 = 1024;
/// Bytes in one MiB.
pub const MIB: u64 = KIB * KIB;
/// Bytes in one GiB.
pub const GIB: u64 = KIB * MIB;
/// KiB in one GiB.
pub const KIB_PER_GIB: u64 = GIB / KIB;
