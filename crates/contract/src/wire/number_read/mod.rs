//! Is a signed read that names a number.

mod parsing;

use crate::wire::read::Read;

/// A signed read of the wall's head at a number: the number the path names, and the read that asks for exactly that number.
#[derive(Debug)]
pub struct NumberRead {
    /// The commit's number in the wall, from 1.
    number: i64,
    /// The wall read and its claim.
    read: Read,
}

impl NumberRead {
    /// The commit's number.
    #[must_use]
    pub const fn number(&self) -> i64 {
        self.number
    }

    /// The read: the wall it asks of and its claim.
    #[must_use]
    pub const fn read(&self) -> &Read {
        &self.read
    }
}
