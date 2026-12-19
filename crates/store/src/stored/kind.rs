//! The kinds of value the store holds.

/// The kinds of value the store holds: each maps to one Postgres type and back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// An id: 16 bytes (bytea).
    Id,
    /// A time: microseconds since 1970 (bigint).
    Time,
    /// A whole number (bigint).
    Int,
    /// A yes or no (boolean).
    Flag,
    /// Text (text).
    Text,
    /// Bytes (bytea).
    Bytes,
    /// A leaf: 32 bytes (bytea).
    Leaf,
}
