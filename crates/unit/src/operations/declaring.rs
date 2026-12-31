//! The steps of an operation kind held to its parameters as it is declared.

use crate::operations::bound::Bound;
use crate::operations::nested::Nested;
use crate::operations::node_name::NodeName;
use crate::operations::parameter::Parameter;
use crate::operations::parameter_type::ParameterType;
use crate::operations::step::{Action, Once, Step};
use crate::refusal::Refusal;
use action::operation::Operation as Primitive;
use base::fact::FactType;
use std::collections::{BTreeMap, BTreeSet};

/// When a step, or the unit or node it makes, is there: in every call, or only in one that gives an optional parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reach {
    /// In every call.
    Always,
    /// Only in a call that gives this optional parameter.
    When(String),
}

/// The list whose item a step reads: none, or the one its `each` repeats over.
#[derive(Debug, Clone)]
pub enum Over<'p> {
    /// The step stands in no `each`.
    Nothing,
    /// The step stands in an `each` over the list of this name, whose items have these fields.
    List(&'p str, &'p BTreeMap<String, ParameterType>),
}

/// What a name a step reads is, where the step stands.
#[derive(Debug, Clone)]
pub enum Named<'p> {
    /// The field of the item, of the list and of this type.
    Field(&'p str, &'p ParameterType),
    /// A parameter of the operation.
    Parameter(&'p Parameter),
    /// Nothing the operation declares.
    Nothing,
}

impl<'p> Over<'p> {
    /// What `name` is for a step that stands here, among `parameters`: a field's name is no parameter's (`Operation::varying`), so
    /// the two are never both.
    pub(super) fn named(&self, parameters: &'p BTreeMap<String, Parameter>, name: &str) -> Named<'p> {
        if let Self::List(list, fields) = self
            && let Some(field) = fields.get(name)
        {
            return Named::Field(list, field);
        }
        match parameters.get(name) {
            Some(parameter) => Named::Parameter(parameter),
            None => Named::Nothing,
        }
    }
}

/// The steps read so far: what each used of the parameters, what each made, and the primitives they call.
#[derive(Debug)]
pub struct Declaring<'p> {
    parameters: &'p BTreeMap<String, Parameter>,
    used: BTreeSet<String>,
    fields: BTreeSet<(String, String)>,
    made: BTreeMap<String, Reach>,
    nodes: BTreeMap<String, Reach>,
    called: BTreeSet<Primitive>,
}

impl<'p> Declaring<'p> {
    /// No step read, of an operation with `parameters`.
    pub(super) const fn of(parameters: &'p BTreeMap<String, Parameter>) -> Self {
        Self { parameters, used: BTreeSet::new(), fields: BTreeSet::new(), made: BTreeMap::new(), nodes: BTreeMap::new(), called: BTreeSet::new() }
    }

    /// The primitives the steps read so far call, a nested call's own not among them.
    pub(super) const fn called(&self) -> &BTreeSet<Primitive> {
        &self.called
    }

    /// Every parameter and every field of every list is read by a step.
    ///
    /// # Errors
    /// `ParameterUnused`.
    pub(super) fn all_used(&self) -> Result<(), Refusal> {
        for (name, parameter) in self.parameters {
            let read = self.used.contains(name)
                && match parameter {
                    Parameter::Required(_) | Parameter::Optional(_) => true,
                    Parameter::List(fields) => fields.keys().all(|field| self.fields.contains(&(name.clone(), field.clone()))),
                };
            if !read {
                return Err(Refusal::ParameterUnused);
            }
        }
        Ok(())
    }

    /// The next step.
    ///
    /// # Errors
    /// As `Operation::varying`.
    pub(super) fn step(&mut self, step: &Step) -> Result<(), Refusal> {
        match step {
            Step::Once(once) => self.once(once, &Over::Nothing),
            Step::Each { list, steps } => {
                let (name, fields) = match self.parameters.get_key_value(list) {
                    Some((name, Parameter::List(fields))) => (name, fields),
                    Some((_name, Parameter::Required(_) | Parameter::Optional(_))) => return Err(Refusal::EachNotOverList),
                    None => return Err(Refusal::ParameterUnknown),
                };
                if steps.is_empty() {
                    return Err(Refusal::ExpansionEmpty);
                }
                let _seen = self.used.insert(list.clone());
                // What an item's steps make is that item's alone: no step after the `each` can name it.
                let (made, nodes) = (self.made.clone(), self.nodes.clone());
                for once in steps {
                    self.once(once, &Over::List(name, fields))?;
                }
                self.made = made;
                self.nodes = nodes;
                Ok(())
            }
        }
    }

    /// A step that runs at most once where it stands.
    fn once(&mut self, once: &Once, over: &Over<'p>) -> Result<(), Refusal> {
        match once {
            Once::Always(action) => self.action(action, &Reach::Always, over),
            Once::When { parameter, action } => {
                match self.parameters.get(parameter) {
                    Some(Parameter::Optional(_)) => {}
                    Some(Parameter::Required(_) | Parameter::List(_)) => return Err(Refusal::GuardNotOptional),
                    None => return Err(Refusal::ParameterUnknown),
                }
                let _seen = self.used.insert(parameter.clone());
                self.action(action, &Reach::When(parameter.clone()), over)
            }
        }
    }

    /// What a step does.
    fn action(&mut self, action: &Action, at: &Reach, over: &Over<'p>) -> Result<(), Refusal> {
        match action {
            Action::Primitive(bound) => self.primitive(bound, at, over),
            Action::Call(nested) => self.nested(nested, over),
        }
    }

    /// Whether what is there when `made` says is there for a step that runs when `at` says.
    fn reached(made: &Reach, at: &Reach) -> Result<(), Refusal> {
        if *made == Reach::Always || made == at { Ok(()) } else { Err(Refusal::OptionalOutsideGuard) }
    }

    /// The type of the parameter or field `name`, now read, when it is one value: an optional one only under its own guard. Nothing
    /// for a list or a name not declared.
    fn value(&mut self, name: &str, at: &Reach, over: &Over<'p>) -> Result<Option<&'p ParameterType>, Refusal> {
        match over.named(self.parameters, name) {
            Named::Field(list, field) => {
                let _seen = self.fields.insert((list.to_owned(), name.to_owned()));
                Ok(Some(field))
            }
            Named::Parameter(Parameter::Required(required)) => {
                let _seen = self.used.insert(name.to_owned());
                Ok(Some(required))
            }
            Named::Parameter(Parameter::Optional(optional)) => {
                Self::reached(&Reach::When(name.to_owned()), at)?;
                let _seen = self.used.insert(name.to_owned());
                Ok(Some(optional))
            }
            Named::Parameter(Parameter::List(_)) | Named::Nothing => Ok(None),
        }
    }

    /// The fact type of the value a step reads as `name`.
    fn fact(&mut self, name: &str, at: &Reach, over: &Over<'p>) -> Result<&'p FactType, Refusal> {
        match self.value(name, at, over)? {
            Some(ParameterType::Fact(fact_type)) => Ok(fact_type),
            Some(ParameterType::Unit(_)) | None => Err(Refusal::ParameterUnknown),
        }
    }

    /// The unit a step names, whichever step names it: an existing unit, a unit parameter's or a unit field's, or one an earlier step
    /// makes. Read in the order `Frame::place` reads it, so what is taken here is what a call resolves.
    fn placed(&mut self, name: &str, at: &Reach, over: &Over<'p>) -> Result<(), Refusal> {
        match over.named(self.parameters, name) {
            Named::Field(_, ParameterType::Unit(_)) | Named::Parameter(Parameter::Required(ParameterType::Unit(_)) | Parameter::Optional(ParameterType::Unit(_))) => {
                let _read = self.value(name, at, over)?;
                Ok(())
            }
            Named::Field(_, ParameterType::Fact(_))
            | Named::Parameter(Parameter::Required(ParameterType::Fact(_)) | Parameter::Optional(ParameterType::Fact(_)) | Parameter::List(_))
            | Named::Nothing => Self::reached(self.made.get(name).ok_or(Refusal::UnitUnknown)?, at),
        }
    }

    /// A unit primitive.
    fn primitive(&mut self, bound: &Bound, at: &Reach, over: &Over<'p>) -> Result<(), Refusal> {
        let _first_of_its_primitive = self.called.insert(bound.operation());
        for name in bound.uses() {
            let _typed = self.fact(name, at, over)?;
        }
        match bound {
            Bound::Start { unit, .. } => {
                match over.named(self.parameters, unit) {
                    Named::Nothing | Named::Parameter(Parameter::Required(ParameterType::Fact(_))) => {}
                    Named::Field(..) | Named::Parameter(Parameter::Required(ParameterType::Unit(_)) | Parameter::Optional(_) | Parameter::List(_)) => return Err(Refusal::UnitRepeated),
                }
                if self.made.insert(unit.clone(), at.clone()).is_some() {
                    return Err(Refusal::UnitRepeated);
                }
            }
            Bound::Join { node, members, facts, .. } => {
                for member in members {
                    self.placed(member, at, over)?;
                }
                if facts.is_empty() {
                    return Err(Refusal::JoinHoldsNoState);
                }
                if let NodeName::Named(node) = node
                    && self.nodes.insert(node.clone(), at.clone()).is_some()
                {
                    return Err(Refusal::UnitRepeated);
                }
            }
            // The node is an existing one, so only a unit parameter or a unit field gives it: a unit a step makes is no node that stands.
            // Whether its kind is a membership kind is judged where the kinds are held (`Naming::expand`).
            Bound::JoinInto { node, members } => {
                match self.value(node, at, over)? {
                    Some(ParameterType::Unit(_)) => {}
                    Some(ParameterType::Fact(_)) | None => return Err(Refusal::UnitUnknown),
                }
                for member in members {
                    self.placed(member, at, over)?;
                }
            }
            Bound::Path { amount, from, to, .. } => {
                self.placed(from, at, over)?;
                self.placed(to, at, over)?;
                if *self.fact(amount, at, over)? != FactType::Amount {
                    return Err(Refusal::AmountNotAnAmount);
                }
            }
            Bound::State { unit, facts } | Bound::Retract { unit, facts } => {
                if facts.is_empty() {
                    return Err(Refusal::StepStatesNothing);
                }
                self.placed(unit, at, over)?;
            }
            Bound::Leave { unit, node } => {
                self.placed(unit, at, over)?;
                Self::reached(self.nodes.get(node).ok_or(Refusal::UnitUnknown)?, at)?;
            }
        }
        Ok(())
    }

    /// A call of another kind: each argument is a parameter or a field, now read. Whether it is what the called kind's parameter takes
    /// is `Chain::of`'s to judge, where the called kind is held.
    fn nested(&mut self, nested: &Nested, over: &Over<'p>) -> Result<(), Refusal> {
        for source in nested.arguments().values() {
            match over.named(self.parameters, source) {
                Named::Field(list, _field) => {
                    let _seen = self.fields.insert((list.to_owned(), source.clone()));
                }
                Named::Parameter(Parameter::Required(_) | Parameter::Optional(_)) => {
                    let _seen = self.used.insert(source.clone());
                }
                Named::Parameter(Parameter::List(fields)) => {
                    let _seen = self.used.insert(source.clone());
                    self.fields.extend(fields.keys().map(|field| (source.clone(), field.clone())));
                }
                Named::Nothing => return Err(Refusal::ParameterUnknown),
            }
        }
        Ok(())
    }
}
