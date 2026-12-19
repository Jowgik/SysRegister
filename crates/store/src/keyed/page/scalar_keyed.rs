//! Places a value among the keys it is compared by.

use crate::keyed::key::Key;
use crate::keyed::page::scalar::Scalar;
use crate::keyed::page::segment::Segment;
use crate::stored::Cell;

impl Scalar {
    /// The value as the statement binds it against its key: its bytes as `FactValue::encode` stores them.
    pub(super) fn cell(&self) -> Cell {
        match self {
            Self::Whole(whole) => Cell::Bytes(whole.to_be_bytes().to_vec()),
            Self::Flag(flag) => Cell::Bytes(vec![u8::from(*flag)]),
            Self::Words(words) => Cell::Bytes(words.clone().into_bytes()),
        }
    }

    /// The key the value is compared by.
    pub(super) const fn key(&self) -> Key {
        match self {
            Self::Whole(_) => Key::Whole,
            Self::Flag(_) => Key::Flag,
            Self::Words(_) => Key::Words,
        }
    }

    /// The segment of the ordered facts the value stands in.
    pub(super) const fn segment(&self) -> Segment {
        match self {
            Self::Whole(whole) if *whole < 0 => Segment::Negative,
            Self::Whole(_) | Self::Flag(_) | Self::Words(_) => Segment::Other,
        }
    }
}
