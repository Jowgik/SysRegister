//! A member's form in a stored command's bytes.

use super::atom::Atom;
use super::meets::Member;
use crate::refusal::Refusal;
use base::codec::{Part, Put, Take};

/// A member as a stored command holds it: its atom's number, then its id.
impl Part for Member {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.number(self.atom().number());
        put.id(self.id());
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        let atom = Atom::taken::<T>(take.number()?)?;
        Ok(Self::of(&atom, take.id()?))
    }
}
