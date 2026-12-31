//! An origin as the bytes of a kind's body.

use crate::refusal::Refusal;
use crate::triggers::call::Call;
use crate::triggers::due::Due;
use crate::triggers::origin::{Origin, OriginCase};
use base::codec::{Put, Take};

impl Origin {
    pub(super) fn put(&self, out: &mut Vec<u8>) {
        match self {
            Self::Signed => out.number(self.number()),
            Self::Scheduled { follows, due, calls } => {
                out.number(self.number());
                out.text(follows);
                due.put(out);
                calls.put(out);
            }
            Self::Reacting { follows, calls } => {
                out.number(self.number());
                out.text(follows);
                calls.put(out);
            }
        }
    }

    pub(super) fn get<'a, T: Take<'a>>(input: &mut T) -> Result<Self, Refusal> {
        match OriginCase::from_number(input.number()?)? {
            OriginCase::Signed => Ok(Self::Signed),
            OriginCase::Scheduled => {
                let follows = input.text()?;
                let due = Due::get(input)?;
                Self::scheduled(follows, due, Call::get(input)?)
            }
            OriginCase::Reacting => {
                let follows = input.text()?;
                Self::reacting(follows, Call::get(input)?)
            }
        }
    }
}
