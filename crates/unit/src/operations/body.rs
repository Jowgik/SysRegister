//! An operation kind as the body of a kind version.

use crate::operations::asks::Asks;
use crate::operations::kind::Operation;
use crate::operations::parameter::Parameter;
use crate::operations::parameter_type::{ParameterType, TypeCase};
use crate::operations::step::{Action, Step};
use crate::records::Sensitivity;
use crate::refusal::Refusal;
use crate::rules::Rules;
use crate::shelf::{Body, Class};
use action::operation::Operation as Primitive;
use base::codec::{Put, Take};
use base::fact::FactType;
use base::id::Uuid;
use std::collections::BTreeMap;

impl ParameterType {
    /// The type's number and what it names.
    fn put(&self, out: &mut Vec<u8>) {
        match self {
            Self::Fact(fact_type) => {
                out.number(TypeCase::Fact.number());
                out.number(fact_type.number());
            }
            Self::Unit(kind) => {
                out.number(TypeCase::Unit.number());
                out.text(kind);
            }
        }
    }

    /// The type read back, as `put` wrote it.
    fn taken<'a, T: Take<'a>>(input: &mut T) -> Result<Self, Refusal> {
        Ok(match TypeCase::from_number(input.number()?)? {
            TypeCase::Fact => Self::Fact(FactType::from_number(input.number()?)?),
            TypeCase::Unit => Self::Unit(input.text()?.to_owned()),
        })
    }
}

/// The trailer of a kind with optional or list parameters read back: each with its name. A body that ends before it declares neither,
/// as every body stored before ADR 0018 does; one that holds a trailer names at least one, so a kind has one body.
fn take_varying<'a, T: Take<'a>>(input: &mut T) -> Result<Vec<(&'a str, Parameter)>, Refusal> {
    if input.ended() {
        return Ok(Vec::new());
    }
    let mut varying = Vec::new();
    for _optional in 0..input.count()? {
        let name = input.text()?;
        varying.push((name, Parameter::Optional(ParameterType::taken(input)?)));
    }
    for _list in 0..input.count()? {
        let name = input.text()?;
        let mut fields = BTreeMap::new();
        for _field in 0..input.count()? {
            let field = input.text()?.to_owned();
            if fields.insert(field, ParameterType::taken(input)?).is_some() {
                return Err(Refusal::ParameterRepeated);
            }
        }
        varying.push((name, Parameter::List(fields)));
    }
    if varying.is_empty() { Err(Refusal::BodyMalformed) } else { Ok(varying) }
}

impl Body for Operation {
    const CLASS: Class = Class::Operation;

    fn put(&self, out: &mut Vec<u8>) {
        let (facts, units): (Vec<_>, Vec<_>) = (self.parameters().collect(), self.unit_parameters().collect());
        out.count(facts.len());
        for (name, fact_type) in facts {
            out.text(name);
            out.number(fact_type.number());
        }
        out.count(units.len());
        for (name, kind) in units {
            out.text(name);
            out.text(kind);
        }
        out.number(self.grant.number());
        out.count(self.expansion.len());
        for step in &self.expansion {
            step.put(out);
        }
        out.count(self.attributes.len());
        for (attribute, mark) in &self.attributes {
            out.id(*attribute);
            out.number(mark.number());
        }
        self.guards.put(out);
        // Last, and only for a kind that declares one: a kind stored before ADR 0018 ends here, as its bytes always did.
        let (optional, lists): (Vec<_>, Vec<_>) = (self.optional_parameters().collect(), self.list_parameters().collect());
        if !optional.is_empty() || !lists.is_empty() {
            out.count(optional.len());
            for (name, typed) in optional {
                out.text(name);
                typed.put(out);
            }
            out.count(lists.len());
            for (name, fields) in lists {
                out.text(name);
                out.count(fields.len());
                for (field, typed) in fields {
                    out.text(field);
                    typed.put(out);
                }
            }
        }
    }

    /// Every step at once, each guard's parameter given and one item in each list, fits one act: the largest single expansion the kind
    /// writes out. A nested call's own steps are counted where the kind it calls is held (`Chain::of`).
    fn satisfiable(&self) -> Result<(), Refusal> {
        let mut asked = Asks::NOTHING;
        for once in self.expansion.iter().flat_map(Step::inner) {
            match once.action() {
                Action::Primitive(bound) => asked = asked.plus(&Asks::of(bound))?,
                Action::Call(_judged_with_its_chain) => {}
            }
        }
        // The ceilings' one rule is the transaction unit's (`Within::of`): an expansion over it no act could carry, refused under the
        // ceiling's own code.
        let _within = asked.within()?;
        Ok(())
    }

    fn get<'a, T: Take<'a>>(input: &mut T) -> Result<Self, Refusal> {
        let mut parameters = input.each(|input| -> Result<(&'a str, Parameter), Refusal> {
            let name = input.text()?;
            Ok((name, Parameter::Required(ParameterType::Fact(FactType::from_number(input.number()?)?))))
        })?;
        for _each in 0..input.count()? {
            let name = input.text()?;
            parameters.push((name, Parameter::Required(ParameterType::Unit(input.text()?.to_owned()))));
        }
        let grant = Primitive::taken::<T>(input.number()?)?;
        let expansion = input.each(Step::taken)?;
        let marked = input.each(|input| -> Result<(Uuid, Sensitivity), Refusal> { Ok((input.id()?, Sensitivity::taken::<T>(input.number()?)?)) })?;
        let mut guards = Vec::new();
        Rules::get(input, |rule| {
            guards.push(rule);
            Ok(())
        })?;
        parameters.extend(take_varying(input)?);
        // Each guard passes the kind's own door (`timed`), as a declared one does.
        guards.into_iter().try_fold(Self::varying(&parameters, grant, expansion, &marked)?, Self::timed)
    }
}
