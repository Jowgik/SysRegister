//! One field of a leaf's input.

use crate::id::Uuid;
use crate::refusal::Refusal;
use std::borrow::Cow;

/// One field of a leaf's input. Text and bytes are lent by the value the leaf is of, and owned only when made for the
/// leaf alone (an encoding, a joined list): the leaf only reads them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Field<'a> {
    /// An id.
    Id(Uuid),
    /// A time.
    Time(i64),
    /// Another leaf: the one before, or a child in the tree.
    Leaf([u8; 32]),
    /// A whole number.
    Int(i64),
    /// A yes or no.
    Flag(bool),
    /// Text, as UTF-8.
    Text(Cow<'a, str>),
    /// Bytes.
    Bytes(Cow<'a, [u8]>),
    /// A field the row does not carry, named as absent so it cannot be read as another field.
    Absent,
}

impl Field<'static> {
    /// The field that counts a list of `length` entries, put before the list so two lists side by side in one leaf's input cannot
    /// run into each other: the one home of a list's count.
    ///
    /// # Errors
    /// `FieldTooLong` when the length does not fit 64 bits.
    pub fn count(length: usize) -> Result<Self, Refusal> {
        i64::try_from(length).map(Field::Int).map_err(|_too_long| Refusal::FieldTooLong)
    }
}
