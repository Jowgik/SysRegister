//! The stored form of an end of a declaration.

use crate::command::end::End;
use crate::declaration::end::Ending;
use crate::recorded::fault::Fault;
use crate::refusal::Refusal;
use base::codec::{Part, Put, Take};

// The case number a stored command and its hash write for an end: one table, read back by `from_number`.
base::numbered!(data End, number, EndCase, Fault::CaseUnknown | SentCaseUnknown, End::Fact(_) = 1 as Fact, End::Measure(_) = 2 as Measure);

impl Part for End {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        let (Self::Fact(ending) | Self::Measure(ending)) = self;
        put.number(self.number());
        put.id(ending.tx());
        put.number(ending.line());
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        let case = take.number()?;
        let ending = Ending::stored(take.id()?, take.number()?)?;
        match EndCase::taken::<T>(case)? {
            EndCase::Fact => Ok(Self::Fact(ending)),
            EndCase::Measure => Ok(Self::Measure(ending)),
        }
    }
}
