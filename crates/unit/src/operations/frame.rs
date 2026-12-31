//! What the names of one operation kind's steps are while a call of it is expanded.

use crate::operations::arguments::{Arguments, Item};
use crate::operations::kind::Operation;
use crate::operations::nested::Nested;
use crate::operations::parameter::Parameter;
use crate::operations::parameter_type::ParameterType;
use crate::operations::place::Place;
use crate::refusal::Refusal;
use base::fact::FactValue;
use base::id::Uuid;
use std::collections::BTreeMap;

/// What the names of one operation kind's steps are while a call of it is expanded: the values the call gives, and the units and nodes
/// its steps have made, each with the scope that made it. An item of an `each` stands on a copy of its own, so what one item's steps
/// make is no other's.
#[derive(Debug, Clone)]
pub struct Frame<'a> {
    facts: BTreeMap<&'a str, &'a FactValue>,
    units: BTreeMap<&'a str, Uuid>,
    lists: BTreeMap<&'a str, &'a [Item]>,
    made: BTreeMap<&'a str, usize>,
    nodes: BTreeMap<&'a str, usize>,
    scope: usize,
}

impl Item {
    /// The item's values are one of each field's type for each of `fields`, and no other.
    ///
    /// # Errors
    /// `ItemTypeWrong`.
    fn is_of(&self, fields: &BTreeMap<String, ParameterType>) -> Result<(), Refusal> {
        let facts: BTreeMap<&str, &FactValue> = self.facts().iter().map(|(name, value)| (name.as_str(), value)).collect();
        let units: BTreeMap<&str, Uuid> = self.units().iter().map(|(name, unit)| (name.as_str(), *unit)).collect();
        // As many values as fields, and one of its own type for each field: no field is left out, given twice or not declared.
        let whole = self.facts().len().checked_add(self.units().len()) == Some(fields.len())
            && fields.iter().all(|(name, field)| match field {
                ParameterType::Fact(fact_type) => facts.get(name.as_str()).is_some_and(|value| value.fact_type() == *fact_type),
                ParameterType::Unit(_kind) => units.contains_key(name.as_str()),
            });
        if whole { Ok(()) } else { Err(Refusal::ItemTypeWrong) }
    }
}

impl<'a> Frame<'a> {
    /// No name known, in the scope `scope`.
    const fn empty(scope: usize) -> Self {
        Self { facts: BTreeMap::new(), units: BTreeMap::new(), lists: BTreeMap::new(), made: BTreeMap::new(), nodes: BTreeMap::new(), scope }
    }

    /// The names of `operation`'s steps in a call that gives `arguments`: one argument of its parameter's type for each parameter every
    /// call gives, at most one for each optional parameter, a list of whole items for each list parameter, and no other.
    ///
    /// # Errors
    /// `ArgumentUnknown` for an argument no parameter declares, one of another shape than its parameter (a unit for a fact, a list for
    /// one value) or one given twice; `ArgumentMissing`; `ArgumentTypeWrong`; `ItemTypeWrong`.
    pub(super) fn root(operation: &'a Operation, arguments: &'a Arguments) -> Result<Self, Refusal> {
        let mut frame = Self::empty(0);
        for (name, value) in arguments.facts() {
            match operation.parameters.get(name) {
                Some(Parameter::Required(ParameterType::Fact(_)) | Parameter::Optional(ParameterType::Fact(_))) => {
                    if frame.facts.insert(name, value).is_some() {
                        return Err(Refusal::ArgumentUnknown);
                    }
                }
                Some(Parameter::Required(ParameterType::Unit(_)) | Parameter::Optional(ParameterType::Unit(_)) | Parameter::List(_)) | None => return Err(Refusal::ArgumentUnknown),
            }
        }
        for (name, unit) in arguments.units() {
            match operation.parameters.get(name) {
                Some(Parameter::Required(ParameterType::Unit(_)) | Parameter::Optional(ParameterType::Unit(_))) => {
                    if frame.units.insert(name, *unit).is_some() {
                        return Err(Refusal::ArgumentUnknown);
                    }
                }
                Some(Parameter::Required(ParameterType::Fact(_)) | Parameter::Optional(ParameterType::Fact(_)) | Parameter::List(_)) | None => return Err(Refusal::ArgumentUnknown),
            }
        }
        for (name, items) in arguments.lists() {
            match operation.parameters.get(name) {
                Some(Parameter::List(_)) => {
                    if frame.lists.insert(name, items).is_some() {
                        return Err(Refusal::ArgumentUnknown);
                    }
                }
                Some(Parameter::Required(_) | Parameter::Optional(_)) | None => return Err(Refusal::ArgumentUnknown),
            }
        }
        for (name, parameter) in &operation.parameters {
            match parameter {
                Parameter::Required(ParameterType::Fact(fact_type)) => {
                    if frame.fact(name)?.fact_type() != *fact_type {
                        return Err(Refusal::ArgumentTypeWrong);
                    }
                }
                Parameter::Required(ParameterType::Unit(_kind)) => {
                    let _given = frame.unit(name)?;
                }
                Parameter::Optional(ParameterType::Fact(fact_type)) => {
                    if frame.facts.get(name.as_str()).is_some_and(|value| value.fact_type() != *fact_type) {
                        return Err(Refusal::ArgumentTypeWrong);
                    }
                }
                Parameter::Optional(ParameterType::Unit(_kind)) => {}
                Parameter::List(fields) => {
                    for item in frame.list(name)? {
                        item.is_of(fields)?;
                    }
                }
            }
        }
        Ok(frame)
    }

    /// The names of `callee`'s steps in the call `nested` makes of it from here, in the scope `scope`: each argument is the value its
    /// source has here, and an optional parameter given an absent one is absent there too.
    ///
    /// # Errors
    /// `ArgumentMissing` for a parameter every call gives with no value here, which `Chain::of` refuses first.
    pub(super) fn below(&self, callee: &'a Operation, nested: &'a Nested, scope: usize) -> Result<Self, Refusal> {
        let mut frame = Self::empty(scope);
        for (name, parameter) in &callee.parameters {
            let source = nested.arguments().get(name);
            match parameter {
                Parameter::Required(ParameterType::Fact(_)) => {
                    let _first = frame.facts.insert(name, self.fact(source.ok_or(Refusal::ArgumentMissing)?)?);
                }
                Parameter::Required(ParameterType::Unit(_)) => {
                    let _first = frame.units.insert(name, self.unit(source.ok_or(Refusal::ArgumentMissing)?)?);
                }
                Parameter::Optional(ParameterType::Fact(_)) => {
                    if let Some(value) = source.and_then(|source| self.facts.get(source.as_str())) {
                        let _first = frame.facts.insert(name, value);
                    }
                }
                Parameter::Optional(ParameterType::Unit(_)) => {
                    if let Some(unit) = source.and_then(|source| self.units.get(source.as_str())) {
                        let _first = frame.units.insert(name, *unit);
                    }
                }
                Parameter::List(_) => {
                    let _first = frame.lists.insert(name, self.list(source.ok_or(Refusal::ArgumentMissing)?)?);
                }
            }
        }
        Ok(frame)
    }

    /// These names and the fields of `item`, in the scope `scope`.
    pub(super) fn on(&self, item: &'a Item, scope: usize) -> Self {
        let mut frame = self.clone();
        frame.scope = scope;
        frame.facts.extend(item.facts().iter().map(|(name, value)| (name.as_str(), value)));
        frame.units.extend(item.units().iter().map(|(name, unit)| (name.as_str(), *unit)));
        frame
    }

    /// Whether the call gives the optional parameter `name`: the one thing a guard asks.
    pub(super) fn gives(&self, name: &str) -> bool {
        self.facts.contains_key(name) || self.units.contains_key(name)
    }

    /// The scope the steps make their units and nodes in.
    pub(super) const fn scope(&self) -> usize {
        self.scope
    }

    /// The unit `name` made here.
    pub(super) fn makes(&mut self, name: &'a str) {
        let _first = self.made.insert(name, self.scope);
    }

    /// The node `name` begun here.
    pub(super) fn begins(&mut self, name: &'a str) {
        let _first = self.nodes.insert(name, self.scope);
    }

    /// The scope that began the node `name`.
    ///
    /// # Errors
    /// `UnitUnknown` for a node no earlier step names.
    pub(super) fn node(&self, name: &str) -> Result<usize, Refusal> {
        self.nodes.get(name).copied().ok_or(Refusal::UnitUnknown)
    }

    /// Where the unit a step names is: the existing unit a call gives, or the unit a step makes, as `Declaring::placed` reads the name.
    /// A step names a unit and a fact in different places, so a fact of the same name is not read here.
    ///
    /// # Errors
    /// `UnitUnknown` for a name that is neither.
    pub(super) fn place(&self, name: &str) -> Result<Place, Refusal> {
        match (self.units.get(name), self.made.get(name)) {
            (Some(unit), Some(_) | None) => Ok(Place::Held(*unit)),
            (None, Some(scope)) => Ok(Place::Made { scope: *scope, name: name.to_owned() }),
            (None, None) => Err(Refusal::UnitUnknown),
        }
    }

    /// The unit given as `name`: one keyed read.
    ///
    /// # Errors
    /// `ArgumentMissing`.
    pub(super) fn unit(&self, name: &str) -> Result<Uuid, Refusal> {
        self.units.get(name).copied().ok_or(Refusal::ArgumentMissing)
    }

    /// The value given as `name`: one keyed read.
    ///
    /// # Errors
    /// `ArgumentMissing`.
    pub(super) fn fact(&self, name: &str) -> Result<&'a FactValue, Refusal> {
        self.facts.get(name).copied().ok_or(Refusal::ArgumentMissing)
    }

    /// The items given for the list `name`: one keyed read.
    ///
    /// # Errors
    /// `ArgumentMissing`.
    pub(super) fn list(&self, name: &str) -> Result<&'a [Item], Refusal> {
        self.lists.get(name).copied().ok_or(Refusal::ArgumentMissing)
    }

    /// Each fact of a step with the value given for its parameter.
    ///
    /// # Errors
    /// `ArgumentMissing`.
    pub(super) fn stated(&self, facts: &[(Uuid, String)]) -> Result<Vec<(Uuid, FactValue)>, Refusal> {
        facts.iter().map(|(attribute, parameter)| Ok((*attribute, self.fact(parameter)?.clone()))).collect()
    }

    /// The whole minor units of the amount given as `name`.
    ///
    /// # Errors
    /// `ArgumentMissing`; `ArgumentTypeWrong` for a value that is no amount.
    pub(super) fn minor(&self, name: &str) -> Result<i64, Refusal> {
        match self.fact(name)? {
            FactValue::Amount { 0: minor, .. } => Ok(*minor),
            FactValue::Time { .. } | FactValue::YesNo { .. } | FactValue::Text { .. } | FactValue::Bytes { .. } | FactValue::Number { .. } | FactValue::Decimal { .. } => {
                Err(Refusal::ArgumentTypeWrong)
            }
        }
    }
}
