//! A due time as the bytes of a kind's body.

use crate::refusal::Refusal;
use crate::triggers::due::{Due, DueCase};
use base::codec::{Put, Take};

impl Due {
    pub(super) fn put(&self, out: &mut Vec<u8>) {
        match self {
            Self::Period { first, period } => {
                out.number(self.number());
                out.number(*first);
                out.number(*period);
            }
            Self::Fact { attribute } => {
                out.number(self.number());
                out.id(*attribute);
            }
        }
    }

    pub(super) fn get<'a, T: Take<'a>>(input: &mut T) -> Result<Self, Refusal> {
        match DueCase::from_number(input.number()?)? {
            DueCase::Period => {
                let first = input.number()?;
                Self::period(first, input.number()?)
            }
            DueCase::Fact => Ok(Self::fact(input.id()?)),
        }
    }
}
