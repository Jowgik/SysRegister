//! The two sides' form in a stored command's bytes.

use super::permit::Permit;
use super::sides::Sides;
use crate::refusal::Refusal;
use base::codec::{Part, Put, Take};

/// The two sides as a stored command holds them: the number of the owe side, then of the hold side.
impl Part for Sides {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.number(self.owe.number());
        put.number(self.hold.number());
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        Ok(Self::declare(Permit::from_number(take.number()?)?, Permit::from_number(take.number()?)?))
    }
}
