//! Makes the body of the operation kind the file writes.

use crate::definitions::{Fault, Refused};
use crate::names::Names;
use crate::operation_def::operation_file::{BindFile, OperationFile, StepWord};
use base::id::Uuid;
use unit::operations::{Bound, Operation, ParameterType};
use unit::records::Sensitivity;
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

    /// The step as the engine's door makes it.
    fn step(names: &Names, step: &StepWord) -> Result<Bound, Fault> {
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
        };
        made.map_err(Fault::Kind)
    }

    /// The operation kind's class and body bytes, made by the engine's own door (`Operation::declared`) and held to its checks
    /// (`satisfiable`), as the same kind made in Rust. `text` is the file's text, which the refusals take their lines from.
    ///
    /// # Errors
    /// `FactNameMalformed` for a fact's name; the kind unit's refusal, passed whole (a parameter no step reads, a step that names a
    /// unit no earlier step makes, a grant the expansion does not call, an expansion over a ceiling), each on the line of the kind's
    /// name and the field it names.
    pub fn compile(&self, names: &Names, text: &str) -> Result<(Class, Vec<u8>), Refused> {
        let at = |fault: Fault, field: &str| Refused::new(fault, 1, &format!("kinds.{}.{field}", self.name)).lined(text, &[&self.name, field]);
        let parameters: Vec<(&str, ParameterType)> = self.parameters.iter().map(|parameter| (parameter.name.as_str(), parameter.kind.parameter())).collect();
        let mut expansion = Vec::with_capacity(self.steps.len());
        for step in &self.steps {
            expansion.push(Self::step(names, step).map_err(|fault| at(fault, "steps"))?);
        }
        let mut attributes = Vec::with_capacity(self.attributes.len());
        for attribute in &self.attributes {
            let id = names.attribute(&attribute.name).map_err(|refused| at(refused.fault(), "attributes"))?;
            attributes.push((id, if attribute.sensitive { Sensitivity::Sensitive } else { Sensitivity::NotSensitive }));
        }
        let body = Operation::declared(&parameters, self.grant.primitive(), expansion, &attributes).map_err(|refusal| at(Fault::Kind(refusal), "steps"))?;
        body.satisfiable().map_err(|refusal| at(Fault::Kind(refusal), "steps"))?;
        let mut bytes = Vec::new();
        body.put(&mut bytes);
        Ok((Class::Operation, bytes))
    }
}
