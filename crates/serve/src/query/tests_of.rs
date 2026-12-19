//! The making of a query's tests from its conditions.

use super::condition::{Condition, Contained, Tests};
use super::described::{described, described_open};
use super::op::Op;
use super::read::QueryRead;
use super::test::Test;
use crate::Front;
use engine::kind_rules::kinds::HeldFacts;
use base::fact::FactType;
use base::id::Uuid;
use contract::names::Names;
use contract::refusal::Refusal;
use std::collections::{BTreeMap, BTreeSet};
use unit::shelf::Stored as Held;
use unit::unique::Comparison;

/// The fact types a range operator may name.
const fn ranged(fact_type: &FactType) -> bool {
    match fact_type {
        FactType::Time | FactType::Amount | FactType::Number => true,
        FactType::YesNo | FactType::Text | FactType::Bytes | FactType::Decimal => false,
    }
}

impl Front {
    /// The tests of the query's conditions, each by the attribute its name resolves to, refused when the kind lacks the fact, the fact is
    /// sensitive, the value is not of the fact's declared type or the operator is not one its type allows.
    pub(super) fn tests_of(asked: &QueryRead, names: Names, known: &BTreeSet<Uuid>, standing: &BTreeMap<Uuid, engine::declaration::fact::FactDeclaration>, held: &Held) -> Result<Tests, Refusal> {
        let marks = described(held);
        let conditions: &[Condition] = match &asked.body.conditions {
            Some(stated) => stated,
            None => &[],
        };
        let mut tests = Vec::with_capacity(conditions.len());
        let mut contained = Vec::new();
        for condition in conditions {
            let attribute = names.resolve(&condition.fact, known).map_err(Refusal::Definitions)?;
            described_open(marks, attribute)?;
            let declared = standing.get(&attribute).ok_or(Refusal::QueryFactNotInKind)?.limits().fact_type();
            if matches!(condition.op, Op::Contains) && declared != FactType::Text {
                return Err(Refusal::QueryContainsNotText);
            }
            if condition.value.fact_type() != declared {
                return Err(Refusal::QueryValueWrong);
            }
            let value = condition.value.scalar();
            let test = match (&condition.op, &condition.to, &condition.comparison) {
                (Op::Contains, None, Some(named)) => {
                    let comparison = Comparison::named(named).ok_or(Refusal::QueryValueWrong)?.under(held.unique_comparison(attribute).as_ref());
                    contained.push(Contained { attribute, part: condition.value.part()?, comparison });
                    continue;
                }
                (Op::Eq, None, None) => Test::Eq(value),
                (Op::Lt, None, None) if ranged(&declared) => Test::Below(value),
                (Op::Lte, None, None) if ranged(&declared) => Test::AtMost(value),
                (Op::Gt, None, None) if ranged(&declared) => Test::Above(value),
                (Op::Gte, None, None) if ranged(&declared) => Test::AtLeast(value),
                (Op::Between, Some(to), None) if ranged(&declared) && to.fact_type() == declared => Test::Between(value, to.scalar()),
                (Op::Eq | Op::Lt | Op::Lte | Op::Gt | Op::Gte | Op::Between | Op::Contains, _to, _comparison) => return Err(Refusal::QueryValueWrong),
            };
            tests.push((attribute, test));
        }
        Ok(Tests { keyed: tests, contained })
    }
}
