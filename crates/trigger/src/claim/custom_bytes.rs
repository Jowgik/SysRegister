//! A custom key's form in a stored command's bytes.

use super::custom::{Custom, CustomCase};
use crate::refusal::Refusal;
use base::codec::{Part, Put, Take};

/// A custom key as a stored command holds it: its case number, then for a key its text.
impl Part for Custom {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.number(self.number());
        match self {
            Self::Absent => {}
            Self::Key(key) => put.text(key),
        }
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        Ok(match CustomCase::taken::<T>(take.number()?)? {
            CustomCase::Absent => Self::Absent,
            CustomCase::Key => Self::Key(take.text()?.to_owned()),
        })
    }
}
