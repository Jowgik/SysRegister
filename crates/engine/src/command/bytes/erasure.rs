//! The stored form of an erasure.

use crate::keys::Erasure;
use crate::refusal::Refusal;
use base::codec::{Part, Put, Take};

/// An erasure as a command of contract 15 stores it (ADR 0012 step 2): its unit, the fact it names first, then the count of the others
/// and each, so stored bytes name at least one fact, as a made erasure does.
impl Part for Erasure {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        let named = self.first_and_rest();
        put.id(self.unit());
        put.id(named.first);
        put.count(named.rest.len());
        for each in named.rest {
            put.id(each);
        }
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        let (unit, first) = (take.id()?, take.id()?);
        let mut rest = Vec::new();
        for _each in 0..take.count()? {
            rest.push(take.id()?);
        }
        Ok(Self::of(unit, first, rest))
    }
}
