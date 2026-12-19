//! Gives a written cell in its read-back form.

use crate::stored::cell::Cell;
use crate::stored::kind::Kind;

impl Cell {
    /// The cell as the store gives it back from its Postgres type: an id and a leaf as bytes (bytea), a time as its micros
    /// (bigint), and an absence as the absence of that stored kind. The one statement of a written cell's read-back form, for
    /// every reader that holds a row's cells outside the database.
    #[must_use]
    pub fn read_back(self) -> Self {
        match self {
            Self::Id(id) => Self::Bytes(id.as_bytes().to_vec()),
            Self::Leaf(leaf) => Self::Bytes(leaf.to_vec()),
            Self::Time(time) => Self::Int(time),
            Self::Absent(Kind::Id | Kind::Bytes | Kind::Leaf) => Self::Absent(Kind::Bytes),
            Self::Absent(Kind::Time | Kind::Int) => Self::Absent(Kind::Int),
            Self::Absent(Kind::Flag) => Self::Absent(Kind::Flag),
            Self::Absent(Kind::Text) => Self::Absent(Kind::Text),
            Self::Int(_) | Self::Flag(_) | Self::Text(_) | Self::Bytes(_) => self,
        }
    }
}
