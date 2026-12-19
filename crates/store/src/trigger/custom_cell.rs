//! Writes a custom key as its cell.

use crate::stored::{Cell, Kind};
use trigger::claim::Custom;

/// A custom key's cell: text, or absent where the claim has none. The one form of the key in every table that holds it.
impl From<&Custom> for Cell {
    fn from(custom: &Custom) -> Self {
        match custom {
            Custom::Absent => Self::Absent(Kind::Text),
            Custom::Key(key) => Self::Text(key.clone()),
        }
    }
}
