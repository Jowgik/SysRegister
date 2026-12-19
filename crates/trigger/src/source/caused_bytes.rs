//! A cause's form in a stored command's bytes.

use super::by::By;
use super::caused::Caused;
use super::origin::{Source, SourceCase};
use crate::refusal::Refusal;
use base::codec::{Part, Put, Take};
use record::start::Pinned;

/// A cause as a stored command holds it: the kind at its version (`Pinned`), the case of its source (`SourceCase`), then what the
/// case holds.
impl Part for Caused {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        self.kind.put(put);
        // The case's number is the one `numbered!` gives the source this cause is, never paired with its case here again.
        put.number(Source::Caused(self.clone()).number());
        match self.by {
            By::Time(due) => put.number(due),
            By::Act(act) => put.id(act),
            By::TimeOn { due, node } => {
                put.number(due);
                put.id(node);
            }
            By::ActOn { act, unit } => {
                put.id(act);
                put.id(unit);
            }
        }
    }

    fn take(take: &mut &[u8]) -> Result<Self, Refusal> {
        let kind = Pinned::take(take)?;
        let by = match SourceCase::from_number(take.number()?)? {
            SourceCase::Signed => return Err(Refusal::CauseSigned),
            SourceCase::Time => By::Time(take.number()?),
            SourceCase::Act => By::Act(take.id()?),
            SourceCase::TimeOn => By::TimeOn { due: take.number()?, node: take.id()? },
            SourceCase::ActOn => By::ActOn { act: take.id()?, unit: take.id()? },
        };
        Self::new(kind.name(), kind.version(), by)
    }
}
