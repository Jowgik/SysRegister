//! A fact folded over the members of a node.

use super::context::Context;
use super::filter::Filter;
use super::fold::Fold;
use super::keyed::held;
use crate::refusal::Refusal;
use crate::value::Value;
use base::fact::{FactType, FactValue};
use base::id::Uuid;

impl Context<'_> {
    /// The sum, the lowest or the highest of the fact `attribute` of the members `filter` takes: a member that lacks the fact
    /// refuses the whole; a sum is in checked arithmetic and over no member is 0; the lowest and the highest over none refuse.
    pub(super) fn fold(&self, function: Fold, attribute: Uuid, fact_type: FactType, filter: &Filter) -> Result<Value, Refusal> {
        let mut values = Vec::new();
        for member in self.members()?.iter().filter(|member| filter.takes(member)) {
            let value = Self::value_of(held(&member.facts, attribute)?, fact_type.clone())?;
            values.push(*value.int()?);
        }
        let folded = match function {
            Fold::Distinct => {
                let mut seen: Vec<i64> = values;
                seen.sort_unstable();
                seen.dedup();
                return Ok(Value::Fact(FactValue::number(i64::try_from(seen.len()).map_err(|_over| Refusal::CountOverflows)?)));
            }
            Fold::Sum => values.iter().try_fold(0_i64, |total, next| total.checked_add(*next)).ok_or(Refusal::SumOverflows)?,
            Fold::Minimum => values.iter().min().copied().ok_or(Refusal::NoMembers)?,
            Fold::Maximum => values.iter().max().copied().ok_or(Refusal::NoMembers)?,
        };
        match fact_type {
            FactType::Time => Ok(Value::Fact(FactValue::time(folded).map_err(Refusal::Unit)?)),
            FactType::Amount => Ok(Value::Fact(FactValue::amount(folded).map_err(Refusal::Unit)?)),
            FactType::Number => Ok(Value::Fact(FactValue::number(folded))),
            FactType::YesNo | FactType::Text | FactType::Bytes | FactType::Decimal => Err(Refusal::FoldNotForType),
        }
    }
}
