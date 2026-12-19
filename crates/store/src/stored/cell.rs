//! One value of a row.

use crate::stored::kind::Kind;
use base::id::Uuid;

/// One value a unit writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cell {
    /// An id.
    Id(Uuid),
    /// A time.
    Time(i64),
    /// A whole number.
    Int(i64),
    /// A yes or no.
    Flag(bool),
    /// Text.
    Text(String),
    /// Bytes.
    Bytes(Vec<u8>),
    /// A leaf.
    Leaf([u8; 32]),
    /// A value the row states as absent, of the kind its column holds.
    Absent(Kind),
}
