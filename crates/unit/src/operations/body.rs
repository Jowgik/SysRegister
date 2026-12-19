//! An operation kind as the body of a kind version.

use crate::operations::bound::Bound;
use crate::operations::bound_bytes::put_facts;
use crate::operations::kind::Operation;
use crate::operations::node_name::NodeName;
use crate::operations::parameter_type::ParameterType;
use crate::records::Sensitivity;
use crate::refusal::Refusal;
use crate::rules::{Over, Rules};
use crate::shelf::{Body, Class};
use action::operation::Operation as Primitive;
use base::codec::{Put, Take};
use base::fact::FactType;
use transaction::ceiling;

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
            out.number(step.number());
            match step {
                Bound::Start { unit, kind, facts } => {
                    out.text(unit);
                    out.text(kind);
                    put_facts(out, facts);
                }
                Bound::Join { node, kind, members, facts } => {
                    match node {
                        NodeName::Named(name) => out.text(name),
                        NodeName::Unnamed => {}
                    }
                    out.text(kind);
                    out.count(members.len());
                    for member in members {
                        out.text(member);
                    }
                    put_facts(out, facts);
                }
                Bound::Path { measure, amount, from, to } => {
                    out.id(*measure);
                    out.text(amount);
                    out.text(from);
                    out.text(to);
                }
                Bound::State { unit, facts } => {
                    out.text(unit);
                    put_facts(out, facts);
                }
                Bound::Retract { unit, facts } => {
                    out.text(unit);
                    put_facts(out, facts);
                }
                Bound::Leave { unit, node } => {
                    out.text(unit);
                    out.text(node);
                }
            }
        }
        out.count(self.attributes.len());
        for (attribute, mark) in &self.attributes {
            out.id(*attribute);
            out.number(mark.number());
        }
        self.guards.put(out);
    }

    fn satisfiable(&self) -> Result<(), Refusal> {
        let (mut starts, mut facts, mut memberships, mut paths) = (0_usize, 0_usize, 0_usize, 0_usize);
        for step in &self.expansion {
            match step {
                Bound::Start { facts: stated, .. } => {
                    starts = starts.checked_add(1).ok_or(Refusal::Unsatisfiable)?;
                    facts = facts.checked_add(stated.len()).ok_or(Refusal::Unsatisfiable)?;
                }
                Bound::Join { members, facts: stated, .. } => {
                    memberships = memberships.checked_add(members.len()).ok_or(Refusal::Unsatisfiable)?;
                    facts = facts.checked_add(stated.len()).ok_or(Refusal::Unsatisfiable)?;
                }
                Bound::Path { .. } => paths = paths.checked_add(1).ok_or(Refusal::Unsatisfiable)?,
                Bound::State { facts: stated, .. } | Bound::Retract { facts: stated, .. } => facts = facts.checked_add(stated.len()).ok_or(Refusal::Unsatisfiable)?,
                Bound::Leave { .. } => memberships = memberships.checked_add(1).ok_or(Refusal::Unsatisfiable)?,
            }
        }
        // The ceilings' one rule is the transaction unit's (`Within::of`): an expansion over it no act could carry, refused under the
        // ceiling's own code.
        let _within = ceiling::Within::of(paths, facts, memberships, starts)?;
        Ok(())
    }

    fn get(input: &mut &[u8]) -> Result<Self, Refusal> {
        let count = input.count()?;
        let mut parameters = Vec::with_capacity(count);
        for _each in 0..count {
            let name = input.text()?;
            parameters.push((name, ParameterType::Fact(FactType::from_number(input.number()?)?)));
        }
        for _each in 0..input.count()? {
            let name = input.text()?;
            parameters.push((name, ParameterType::Unit(input.text()?.to_owned())));
        }
        let grant = Primitive::from_number(input.number()?)?;
        let steps = input.count()?;
        let mut expansion = Vec::with_capacity(steps);
        for _each in 0..steps {
            expansion.push(Bound::taken(input)?);
        }
        let named = input.count()?;
        let mut marked = Vec::with_capacity(named);
        for _each in 0..named {
            marked.push((input.id()?, Sensitivity::from_number(input.number()?)?));
        }
        let mut operation = Self::declared(&parameters, grant, expansion, &marked)?;
        let mut kept = Rules::none(Over::Time);
        Rules::get(input, |rule| kept.declare(&operation.attributes, rule))?;
        operation.guards = kept;
        Ok(operation)
    }
}
