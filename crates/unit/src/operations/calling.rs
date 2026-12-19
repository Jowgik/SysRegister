//! A call of an operation kind expanded to its parts.

use crate::operations::bound::Bound;
use crate::operations::kind::Operation;
use crate::operations::parameter_type::ParameterType;
use crate::operations::part::Part;
use crate::operations::place::Place;
use crate::refusal::Refusal;
use base::fact::FactValue;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};

impl Operation {
    /// A call with no unit argument: `call_with` of none, so an operation with a unit parameter is refused it as `ArgumentMissing`.
    ///
    /// # Errors
    /// As `call_with`.
    pub fn call(&self, arguments: &[(&str, FactValue)]) -> Result<Vec<Part>, Refusal> {
        self.call_with(arguments, &[])
    }

    /// A call: one argument of its parameter's type for each fact parameter, one unit's id for each unit parameter, and no other,
    /// expanded to its parts: each step's parts with its parameters replaced by the call's arguments, in the order of the steps. Nothing
    /// else enters an expansion. A unit's id is only named here; that it is a unit of the wall, of its kind and the caller's to act for
    /// is the writer's to check.
    ///
    /// # Errors
    /// `ArgumentUnknown` for an argument no parameter declares or one given twice, `ArgumentMissing`, `ArgumentTypeWrong`.
    pub fn call_with(&self, arguments: &[(&str, FactValue)], units: &[(&str, Uuid)]) -> Result<Vec<Part>, Refusal> {
        let mut given: BTreeMap<&str, &FactValue> = BTreeMap::new();
        for (name, value) in arguments {
            match self.parameters.get(*name) {
                Some(ParameterType::Fact(_fact_type)) => {
                    if given.insert(*name, value).is_some() {
                        return Err(Refusal::ArgumentUnknown);
                    }
                }
                Some(ParameterType::Unit(..)) | None => return Err(Refusal::ArgumentUnknown),
            }
        }
        let mut held: BTreeMap<&str, Uuid> = BTreeMap::new();
        for (name, unit) in units {
            match self.parameters.get(*name) {
                Some(ParameterType::Unit(_kind)) => {
                    if held.insert(*name, *unit).is_some() {
                        return Err(Refusal::ArgumentUnknown);
                    }
                }
                Some(ParameterType::Fact(..)) | None => return Err(Refusal::ArgumentUnknown),
            }
        }
        for (name, parameter) in &self.parameters {
            match parameter {
                ParameterType::Fact(fact_type) => {
                    if Self::argument(&given, name)?.fact_type() != *fact_type {
                        return Err(Refusal::ArgumentTypeWrong);
                    }
                }
                ParameterType::Unit(_kind) => {
                    let _given = Self::unit(&held, name)?;
                }
            }
        }
        let made: BTreeSet<&str> = self
            .expansion
            .iter()
            .filter_map(|step| match step {
                Bound::Start { unit, .. } => Some(unit.as_str()),
                Bound::Join { .. } | Bound::Path { .. } | Bound::State { .. } | Bound::Retract { .. } | Bound::Leave { .. } => None,
            })
            .collect();
        let mut parts = Vec::with_capacity(self.expansion.len());
        for step in &self.expansion {
            parts.push(match step {
                Bound::Start { unit, kind, facts } => Part::Start { unit: unit.clone(), kind: kind.clone(), facts: Self::stated(&given, facts)? },
                Bound::Join { node, kind, members, facts } => {
                    let mut placed = Vec::with_capacity(members.len());
                    for member in members {
                        placed.push(self.placed_at(&held, &made, member)?);
                    }
                    Part::Join { node: node.clone(), kind: kind.clone(), members: placed, facts: Self::stated(&given, facts)? }
                }
                Bound::Path { measure, amount, from, to } => Part::Path { measure: *measure, minor: Self::minor(Self::argument(&given, amount)?)?, from: self.placed_at(&held, &made, from)?, to: self.placed_at(&held, &made, to)? },
                Bound::State { unit, facts } => Part::State { unit: Self::unit(&held, unit)?, facts: Self::stated(&given, facts)? },
                Bound::Retract { unit, facts } => Part::Retract { unit: Self::unit(&held, unit)?, facts: Self::stated(&given, facts)? },
                Bound::Leave { unit, node } => Part::Leave { unit: Self::unit(&held, unit)?, node: node.clone() },
            });
        }
        Ok(parts)
    }

    /// Where the unit a step names is: the existing unit a unit parameter's argument names, or the unit a step makes (`made`).
    ///
    /// # Errors
    /// `ArgumentMissing` for a unit parameter with no unit given; `UnitUnknown` for a name that is neither.
    fn placed_at(&self, held: &BTreeMap<&str, Uuid>, made: &BTreeSet<&str>, name: &str) -> Result<Place, Refusal> {
        match (self.parameters.get(name), made.contains(name)) {
            (Some(ParameterType::Unit(_kind)), true | false) => Ok(Place::Held(Self::unit(held, name)?)),
            (None, true) => Ok(Place::Made(name.to_owned())),
            (Some(ParameterType::Fact(..)), true | false) | (None, false) => Err(Refusal::UnitUnknown),
        }
    }

    /// The unit given for the unit parameter `name`: one keyed read of the call's units.
    fn unit(held: &BTreeMap<&str, Uuid>, name: &str) -> Result<Uuid, Refusal> {
        held.get(name).copied().ok_or(Refusal::ArgumentMissing)
    }

    /// The argument given for the parameter `name`: one keyed read of the call's arguments.
    fn argument<'v>(given: &BTreeMap<&str, &'v FactValue>, name: &str) -> Result<&'v FactValue, Refusal> {
        given.get(name).copied().ok_or(Refusal::ArgumentMissing)
    }

    /// Each fact of a step with the argument of its parameter.
    fn stated(given: &BTreeMap<&str, &FactValue>, facts: &[(Uuid, String)]) -> Result<Vec<(Uuid, FactValue)>, Refusal> {
        let mut stated = Vec::with_capacity(facts.len());
        for (attribute, parameter) in facts {
            stated.push((*attribute, Self::argument(given, parameter)?.clone()));
        }
        Ok(stated)
    }

    /// The whole minor units of an amount argument.
    fn minor(value: &FactValue) -> Result<i64, Refusal> {
        match value {
            FactValue::Amount { 0: minor, .. } => Ok(*minor),
            FactValue::Time { .. } | FactValue::YesNo { .. } | FactValue::Text { .. } | FactValue::Bytes { .. } | FactValue::Number { .. } | FactValue::Decimal { .. } => {
                Err(Refusal::ArgumentTypeWrong)
            }
        }
    }
}
