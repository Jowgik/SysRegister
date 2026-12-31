//! The bytes of a kind named at its version.

use super::pinned::Pinned;
use crate::refusal::Refusal;
use base::codec::{Part, Put, Take};

/// A kind named at its version as the bytes that hold it: the name, then the version.
impl Part for Pinned {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.text(&self.name);
        put.number(self.version);
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        Self::of(take.text()?, take.number()?)
    }
}
