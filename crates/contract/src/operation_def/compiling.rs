//! Makes the body of the operation kind the file writes.

use crate::definitions::{Fault, Refused};
use crate::names::Names;
use crate::operation_def::operation_file::{BindFile, OperationFile, ParameterFile, StepWord};
use base::fact::FactType;
use base::id::Uuid;
use std::collections::BTreeMap;
use unit::operations::{Action, Bound, Nested, Once, Operation, Parameter, Step};
use unit::records::Sensitivity;
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::{Body, Class};

impl OperationFile {
    /// The facts a step binds, each fact's name turned to its attribute id.
    fn bound(names: &Names, binds: &[BindFile]) -> Result<Vec<(Uuid, String)>, Fault> {
        let mut bound = Vec::with_capacity(binds.len());
        for bind in binds {
            bound.push((names.attribute(&bind.fact).map_err(|refused| refused.fault())?, bind.parameter.clone()));
        }
        Ok(bound)
    }

    /// The parameter as the engine's door makes it.
    fn parameter(parameter: &ParameterFile) -> Result<Parameter, Fault> {
        if parameter.optional() && parameter.list.is_some() {
            return Err(Fault::ShapeWrong);
        }
        if let Some(fields) = &parameter.list {
            if parameter.kind.is_some() {
                return Err(Fault::ShapeWrong);
            }
            let mut typed = BTreeMap::new();
            for field in fields {
                if typed.insert(field.name.clone(), field.kind.parameter()).is_some() {
                    return Err(Fault::Kind(KindRefusal::ParameterRepeated));
                }
            }
            return Ok(Parameter::List(typed));
        }
        let kind = parameter.kind.as_ref().ok_or(Fault::ShapeWrong)?;
        let typed = kind.parameter();
        Ok(if parameter.optional() { Parameter::Optional(typed) } else { Parameter::Required(typed) })
    }

    /// The primitive a step names, as the engine's door makes it.
    fn primitive(names: &Names, step: &StepWord) -> Result<Bound, Fault> {
        let pairs = |binds: &[BindFile]| -> Result<Vec<(Uuid, String)>, Fault> { Self::bound(names, binds) };
        let made = match step {
            StepWord::Start { unit, kind, facts } => {
                let facts = pairs(facts)?;
                Bound::start(unit, kind, &facts.iter().map(|(attribute, parameter)| (*attribute, parameter.as_str())).collect::<Vec<_>>())
            }
            StepWord::Join { kind, first, others, facts } => {
                let facts = pairs(facts)?;
                let others: Vec<&str> = others.iter().map(String::as_str).collect();
                Bound::join(kind, first, &others, &facts.iter().map(|(attribute, parameter)| (*attribute, parameter.as_str())).collect::<Vec<_>>())
            }
            StepWord::JoinNamed { node, kind, first, others, facts } => {
                let facts = pairs(facts)?;
                let others: Vec<&str> = others.iter().map(String::as_str).collect();
                Bound::join_named(node, kind, first, &others, &facts.iter().map(|(attribute, parameter)| (*attribute, parameter.as_str())).collect::<Vec<_>>())
            }
            StepWord::State { unit, facts } => {
                let facts = pairs(facts)?;
                Bound::state(unit, &facts.iter().map(|(attribute, parameter)| (*attribute, parameter.as_str())).collect::<Vec<_>>())
            }
            StepWord::Retract { unit, facts } => {
                let facts = pairs(facts)?;
                Bound::retract(unit, &facts.iter().map(|(attribute, parameter)| (*attribute, parameter.as_str())).collect::<Vec<_>>())
            }
            StepWord::Leave { unit, node } => Bound::leave(unit, node),
            StepWord::Transfer { from, to, currency, amount } => {
                let measure = names.measure(currency).map_err(|refused| refused.fault())?;
                Bound::path(measure, amount, from, to)
            }
            StepWord::JoinInto { node, first, others } => Bound::join_into(node, first, &others.iter().map(String::as_str).collect::<Vec<_>>()),
            StepWord::When { .. } | StepWord::Each { .. } | StepWord::Call { .. } => return Err(Fault::ShapeWrong),
        };
        made.map_err(Fault::Kind)
    }

    /// What a step that runs at most once does.
    fn action(names: &Names, step: &StepWord) -> Result<Action, Fault> {
        match step {
            StepWord::Call { operation, arguments } => {
                let pairs: Vec<(&str, &str)> = arguments.iter().map(|(parameter, source)| (parameter.as_str(), source.as_str())).collect();
                Nested::of(operation, &pairs).map(Action::Call).map_err(Fault::Kind)
            }
            StepWord::When { .. } | StepWord::Each { .. } => Err(Fault::ShapeWrong),
            StepWord::Start { .. }
            | StepWord::Join { .. }
            | StepWord::JoinNamed { .. }
            | StepWord::State { .. }
            | StepWord::Retract { .. }
            | StepWord::Leave { .. }
            | StepWord::Transfer { .. }
            | StepWord::JoinInto { .. } => Self::primitive(names, step).map(Action::Primitive),
        }
    }

    /// A step that runs at most once: guarded by a parameter's presence, or always.
    fn once(names: &Names, step: &StepWord) -> Result<Once, Fault> {
        match step {
            StepWord::When { parameter, step } => {
                let action = Self::action(names, step)?;
                Once::when(parameter, action).map_err(Fault::Kind)
            }
            StepWord::Each { .. } => Err(Fault::ShapeWrong),
            StepWord::Call { .. }
            | StepWord::Start { .. }
            | StepWord::Join { .. }
            | StepWord::JoinNamed { .. }
            | StepWord::State { .. }
            | StepWord::Retract { .. }
            | StepWord::Leave { .. }
            | StepWord::Transfer { .. }
            | StepWord::JoinInto { .. } => Ok(Once::Always(Self::action(names, step)?)),
        }
    }

    /// One step of an expansion: once, or once for each item of a list.
    fn step(names: &Names, step: &StepWord) -> Result<Step, Fault> {
        match step {
            StepWord::Each { list, steps } => {
                let mut inner = Vec::with_capacity(steps.len());
                for step in steps {
                    inner.push(Self::once(names, step)?);
                }
                Step::each(list, inner).map_err(Fault::Kind)
            }
            StepWord::When { .. }
            | StepWord::Call { .. }
            | StepWord::Start { .. }
            | StepWord::Join { .. }
            | StepWord::JoinNamed { .. }
            | StepWord::State { .. }
            | StepWord::Retract { .. }
            | StepWord::Leave { .. }
            | StepWord::Transfer { .. }
            | StepWord::JoinInto { .. } => Ok(Step::Once(Self::once(names, step)?)),
        }
    }

    /// The operation kind's class and body bytes, made by the engine's own door (`Operation::varying`) and held to its checks
    /// (`satisfiable`), as the same kind made in Rust. `text` is the file's text, which the refusals take their lines from.
    ///
    /// # Errors
    /// `FactNameMalformed` for a fact's name; the kind unit's refusal, passed whole (a parameter no step reads, a step that names a
    /// unit no earlier step makes, a grant the expansion does not call, an expansion over a ceiling), each on the line of the kind's
    /// name and the field it names.
    pub fn compile(&self, names: &Names, text: &str) -> Result<(Class, Vec<u8>), Refused> {
        self.compile_with(names, text, &BTreeMap::new())
    }

    /// As `compile`, with the fact types the file's kinds declare, so a guard rule can name the facts of the units its act touches.
    pub(crate) fn compile_with(&self, names: &Names, text: &str, facts: &BTreeMap<&str, FactType>) -> Result<(Class, Vec<u8>), Refused> {
        let at = |fault: Fault, field: &str| Refused::new(fault, 1, &format!("kinds.{}.{field}", self.name)).lined(text, &[&self.name, field]);
        let mut parameters: Vec<(&str, Parameter)> = Vec::with_capacity(self.parameters.len());
        for parameter in &self.parameters {
            let made = Self::parameter(parameter).map_err(|fault| at(fault, "parameters"))?;
            parameters.push((parameter.name.as_str(), made));
        }
        let mut expansion = Vec::with_capacity(self.steps.len());
        for step in &self.steps {
            expansion.push(Self::step(names, step).map_err(|fault| at(fault, "steps"))?);
        }
        let mut attributes = Vec::with_capacity(self.attributes.len());
        for attribute in &self.attributes {
            let id = names.attribute(&attribute.name).map_err(|refused| at(refused.fault(), "attributes"))?;
            attributes.push((id, if attribute.sensitive { Sensitivity::Sensitive } else { Sensitivity::NotSensitive }));
        }
        let mut body = Operation::varying(&parameters, self.grant.primitive(), expansion, &attributes).map_err(|refusal| at(Fault::Kind(refusal), "steps"))?;
        for guard in self.guards.iter().flatten() {
            let rule = guard.rule(facts, names).map_err(|fault| at(fault, "guards"))?;
            body = body.timed(rule).map_err(|refusal| at(Fault::Kind(refusal), "guards"))?;
        }
        body.satisfiable().map_err(|refusal| at(Fault::Kind(refusal), "steps"))?;
        let mut bytes = Vec::new();
        body.put(&mut bytes);
        Ok((Class::Operation, bytes))
    }
}
