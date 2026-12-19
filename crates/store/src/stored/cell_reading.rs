//! Reads a decoded cell as the kind its column holds.

use crate::stored::cell::Cell;
use crate::stored::kind::Kind;
use base::id::{self, Uuid};
use base::refusal::Refusal;

/// How a cell of a decoded row reads itself.
impl Cell {
    /// The cell as one that holds a value: an absence, of any kind, is `StoredNull`.
    pub(super) fn present(&self) -> Result<&Self, Refusal> {
        match self {
            Self::Absent(_stated) => Err(Refusal::StoredNull),
            Self::Id(_) | Self::Time(_) | Self::Int(_) | Self::Flag(_) | Self::Text(_) | Self::Bytes(_) | Self::Leaf(_) => Ok(self),
        }
    }

    /// The cell's value, or `None` where the row states it absent as a column of `kind`; an absence of another kind is
    /// `StoredKindMismatch`.
    pub(super) fn held(&self, kind: Kind) -> Result<Option<&Self>, Refusal> {
        match self {
            Self::Absent(stated) => if *stated == kind { Ok(None) } else { Err(Refusal::StoredKindMismatch) },
            Self::Id(_) | Self::Time(_) | Self::Int(_) | Self::Flag(_) | Self::Text(_) | Self::Bytes(_) | Self::Leaf(_) => Ok(Some(self)),
        }
    }

    pub(super) fn id(&self) -> Result<Uuid, Refusal> {
        let sixteen = <[u8; 16]>::try_from(self.bytes()?).map_err(|_wrong_length| Refusal::StoredIdNotSixteenBytes)?;
        id::from_bytes(sixteen)
    }

    pub(super) fn int(&self) -> Result<i64, Refusal> {
        match self {
            Self::Int(number) => Ok(*number),
            Self::Id(_) | Self::Time(_) | Self::Flag(_) | Self::Text(_) | Self::Bytes(_) | Self::Leaf(_) | Self::Absent(_) => {
                Err(Refusal::StoredKindMismatch)
            }
        }
    }

    pub(super) fn flag(&self) -> Result<bool, Refusal> {
        match self {
            Self::Flag(flag) => Ok(*flag),
            Self::Id(_) | Self::Time(_) | Self::Int(_) | Self::Text(_) | Self::Bytes(_) | Self::Leaf(_) | Self::Absent(_) => {
                Err(Refusal::StoredKindMismatch)
            }
        }
    }

    pub(super) fn text(&self) -> Result<&str, Refusal> {
        match self {
            Self::Text(text) => Ok(text.as_str()),
            Self::Id(_) | Self::Time(_) | Self::Int(_) | Self::Flag(_) | Self::Bytes(_) | Self::Leaf(_) | Self::Absent(_) => {
                Err(Refusal::StoredKindMismatch)
            }
        }
    }

    pub(super) fn bytes(&self) -> Result<&[u8], Refusal> {
        match self {
            Self::Bytes(bytes) => Ok(bytes.as_slice()),
            Self::Id(_) | Self::Time(_) | Self::Int(_) | Self::Flag(_) | Self::Text(_) | Self::Leaf(_) | Self::Absent(_) => {
                Err(Refusal::StoredKindMismatch)
            }
        }
    }
}
