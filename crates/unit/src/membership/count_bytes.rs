//! A count as the bytes of a kind's body.

use crate::membership::count::Count;
use crate::membership::top::{Top, TopCase};
use crate::refusal::Refusal;
use base::codec::{Put, Take};

impl Count {
    pub(super) fn put(&self, out: &mut Vec<u8>) {
        out.count(self.low);
        out.number(self.high.number());
        match self.high {
            Top::Unbounded => {}
            Top::AtMost(high) => out.count(high),
        }
    }

    pub(super) fn get<'a, T: Take<'a>>(input: &mut T) -> Result<Self, Refusal> {
        let low = input.count()?;
        match TopCase::from_number(input.number()?)? {
            TopCase::AtMost => Self::between(low, input.count()?),
            TopCase::Unbounded => Ok(Self::at_least(low)),
        }
    }
}
