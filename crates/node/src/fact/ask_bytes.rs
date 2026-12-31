//! An ask's form in a stored command's bytes.

use super::ask::{Ask, AskCase};
use super::decision::Decision;
use crate::refusal::Refusal;
use base::codec::{Part, Put, Take};
use base::fact::FactValue;

/// An ask as a stored command holds it: its case number, its attribute, then the value or the decision's number.
impl Part for Ask {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.number(self.number());
        put.id(self.attribute());
        match self {
            Self::Fact { attribute: _named_above, value } => value.put(put),
            Self::Approval { attribute: _named_above, decision } => put.number(decision.number()),
        }
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        let case = AskCase::taken::<T>(take.number()?)?;
        let attribute = take.id()?;
        Ok(match case {
            AskCase::Fact => Self::Fact { attribute, value: FactValue::take(take)? },
            AskCase::Approval => Self::Approval { attribute, decision: Decision::taken::<T>(take.number()?)? },
        })
    }
}
