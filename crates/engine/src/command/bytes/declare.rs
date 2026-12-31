//! The stored form of a declaration.

use crate::command::declare::Declare;
use crate::declaration::fact::{FactDeclaration, StatedLimits};
use crate::recorded::fault::Fault;
use crate::refusal::Refusal;
use crate::timed::KindStatement;
use base::codec::{Part, Put, Take};
use base::fact::Need;

// The case number a stored command and its hash write for a declaration: one table, read back by `from_number`.
base::numbered!(data Declare, number, DeclareCase, Fault::CaseUnknown | SentCaseUnknown, Declare::Fact(_) = 1 as Fact, Declare::Measure(_) = 2 as Measure, Declare::Kind(_) = 3 as Kind);

/// The case number a stored command writes for a fact declared with its name, added after the three cases above: a command stored with
/// cases 1 to 3 reads back as it always did, with no name. Only a fact that has a name is written under it (`FactDeclaration::name`).
const NAMED_FACT_CASE: i64 = 4;

impl Part for Declare {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        match self {
            Self::Fact(fact) => {
                match fact.name() {
                    None => put.number(self.number()),
                    Some(_named) => put.number(NAMED_FACT_CASE),
                }
                put.id(fact.attribute());
                put.number(fact.need().number());
                fact.limits().put(put);
                if let Some(name) = fact.name() {
                    put.text(name);
                }
            }
            Self::Measure(measure) => {
                put.number(self.number());
                put.id(*measure);
            }
            Self::Kind(statement) => {
                put.number(self.number());
                statement.put(put);
            }
        }
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        let number = take.number()?;
        if number == NAMED_FACT_CASE {
            let attribute = take.id()?;
            let need = Need::taken::<T>(take.number()?)?;
            let stated = StatedLimits::take(take)?.needing(need);
            return Ok(Self::Fact(FactDeclaration::of(attribute, &stated)?.named(take.text()?)?));
        }
        match DeclareCase::taken::<T>(number)? {
            DeclareCase::Fact => {
                let attribute = take.id()?;
                let need = Need::taken::<T>(take.number()?)?;
                let stated = StatedLimits::take(take)?.needing(need);
                Ok(Self::Fact(FactDeclaration::of(attribute, &stated)?))
            }
            DeclareCase::Measure => Ok(Self::Measure(take.id()?)),
            DeclareCase::Kind => Ok(Self::Kind(KindStatement::take(take)?)),
        }
    }
}
