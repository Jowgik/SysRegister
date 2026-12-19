//! The cell the database reads back for a value sent.

use crate::bind::{Carrying, Param};
use store::stored::{Cell, Kind};

/// The cell the database reads back for a value sent (`Work::cell`), so the unit's own parser reads a row written as it reads a
/// row read back.
impl From<&Param> for Cell {
    fn from(param: &Param) -> Self {
        match param {
            Param::Flag(flag) => Self::Flag(*flag),
            Param::Int(number) => Self::Int(*number),
            Param::Text(text) => Self::Text(text.clone()),
            Param::Bytes(bytes) => Self::Bytes(bytes.clone()),
            Param::Absent(Carrying::Flag) => Self::Absent(Kind::Flag),
            Param::Absent(Carrying::Int) => Self::Absent(Kind::Int),
            Param::Absent(Carrying::Text) => Self::Absent(Kind::Text),
            Param::Absent(Carrying::Bytes) => Self::Absent(Kind::Bytes),
        }
    }
}
