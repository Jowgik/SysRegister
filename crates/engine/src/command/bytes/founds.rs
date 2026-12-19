//! The stored form of what an act is to its wall.

use crate::command::founds::Founds;
use crate::recorded::fault::Fault;
use crate::refusal::Refusal;
use base::codec::{Part, Put, Take};

// The case number a stored command and its hash write for what the act is to its wall: one table, read back by `from_number`.
base::numbered!(data Founds, number, FoundsCase, Fault::CaseUnknown, Founds::Not = 1 as Not, Founds::Wall = 2 as Wall, Founds::Automated(_) = 3 as Automated);

/// What the act is to its wall: its case number, then for a founding act that starts one the automation agent.
impl Part for Founds {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.number(self.number());
        match self {
            Self::Not | Self::Wall => {}
            Self::Automated(agent) => put.id(*agent),
        }
    }

    fn take(take: &mut &[u8]) -> Result<Self, Refusal> {
        Ok(match FoundsCase::from_number(take.number()?)? {
            FoundsCase::Not => Self::Not,
            FoundsCase::Wall => Self::Wall,
            FoundsCase::Automated => Self::Automated(take.id()?),
        })
    }
}
