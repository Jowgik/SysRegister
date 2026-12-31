//! Is a signed read that names a kind.

mod parsing;

use crate::wire::read::Read;

/// A signed read of the units of a kind: the kind the query names, and the read that asks for exactly that name.
#[derive(Debug)]
pub struct KindRead {
    /// The kind's name, as the query named it.
    kind: String,
    /// The wall read and its claim.
    read: Read,
}

impl KindRead {
    /// The kind's name.
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// The read: the wall it asks of and its claim.
    #[must_use]
    pub const fn read(&self) -> &Read {
        &self.read
    }
}
