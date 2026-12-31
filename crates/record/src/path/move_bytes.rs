//! A move's form in a stored command's bytes.

use super::moving::Move;
use crate::refusal::Refusal;
use base::codec::{Part, Put, Take};

/// A move as a stored command holds it: the measure, the amount, the unit it leaves and the unit it reaches.
impl Part for Move {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.id(self.measure);
        put.number(self.amount);
        put.id(self.from);
        put.id(self.to);
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        Self::declared(take.id()?, take.number()?, take.id()?, take.id()?)
    }
}
