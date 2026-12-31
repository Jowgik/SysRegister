//! The steps of an expansion as the bytes of a kind's body.

use crate::operations::bound::{Bound, StepCase};
use crate::operations::nested::Nested;
use crate::operations::node_name::NodeName;
use crate::operations::step::{Action, Once, Step};
use crate::refusal::Refusal;
use base::codec::{Put, Take};
use base::id::Uuid;

/// A step's facts written: a count, then each attribute and parameter.
fn put_facts(out: &mut Vec<u8>, facts: &[(Uuid, String)]) {
    out.count(facts.len());
    for (attribute, parameter) in facts {
        out.id(*attribute);
        out.text(parameter);
    }
}

/// A step's facts read back, as `put_facts` wrote them.
fn take_facts<'a, T: Take<'a>>(input: &mut T) -> Result<Vec<(Uuid, &'a str)>, Refusal> {
    input.each(|input| {
        let attribute = input.id()?;
        Ok((attribute, input.text()?))
    })
}

/// The members of a step that joins units written: a count, then each name.
fn put_members(out: &mut Vec<u8>, members: &[String]) {
    out.count(members.len());
    for member in members {
        out.text(member);
    }
}

/// The members of a step that joins units read back, as `put_members` wrote them.
fn take_members<'a, T: Take<'a>>(input: &mut T) -> Result<Vec<&'a str>, Refusal> {
    Ok(input.each(T::text)?)
}

impl Bound {
    /// The primitive's parts, after its number.
    fn put(&self, out: &mut Vec<u8>) {
        match self {
            Self::Start { unit, kind, facts } => {
                out.text(unit);
                out.text(kind);
                put_facts(out, facts);
            }
            Self::Join { node, kind, members, facts } => {
                match node {
                    NodeName::Named(name) => out.text(name),
                    NodeName::Unnamed => {}
                }
                out.text(kind);
                put_members(out, members);
                put_facts(out, facts);
            }
            Self::JoinInto { node, members } => {
                out.text(node);
                put_members(out, members);
            }
            Self::Path { measure, amount, from, to } => {
                out.id(*measure);
                out.text(amount);
                out.text(from);
                out.text(to);
            }
            Self::State { unit, facts } | Self::Retract { unit, facts } => {
                out.text(unit);
                put_facts(out, facts);
            }
            Self::Leave { unit, node } => {
                out.text(unit);
                out.text(node);
            }
        }
    }
}

impl Nested {
    /// The call's parts, after its number: the kind's name, then each argument's parameter and source.
    fn put(&self, out: &mut Vec<u8>) {
        out.text(self.operation());
        out.count(self.arguments().len());
        for (parameter, source) in self.arguments() {
            out.text(parameter);
            out.text(source);
        }
    }

    /// A call read back, as `put` wrote it.
    fn taken<'a, T: Take<'a>>(input: &mut T) -> Result<Self, Refusal> {
        let operation = input.text()?;
        let arguments = input.each(|input| -> Result<(&'a str, &'a str), Refusal> {
            let parameter = input.text()?;
            Ok((parameter, input.text()?))
        })?;
        Self::of(operation, &arguments)
    }
}

impl Action {
    /// The action's number and parts.
    fn put(&self, out: &mut Vec<u8>) {
        out.number(self.case().number());
        match self {
            Self::Primitive(bound) => bound.put(out),
            Self::Call(nested) => nested.put(out),
        }
    }

    /// The parts of the action of `case` read back.
    fn taken<'a, T: Take<'a>>(case: &StepCase, input: &mut T) -> Result<Self, Refusal> {
        Ok(match case {
            StepCase::Start => {
                let unit = input.text()?;
                let kind = input.text()?;
                let facts = take_facts(input)?;
                Self::Primitive(Bound::start(unit, kind, &facts)?)
            }
            StepCase::Join => {
                let kind = input.text()?;
                let members = take_members(input)?;
                let facts = take_facts(input)?;
                let (first, others) = members.split_first().ok_or(Refusal::BodyMalformed)?;
                Self::Primitive(Bound::join(kind, first, others, &facts)?)
            }
            StepCase::JoinNamed => {
                let node = input.text()?;
                let kind = input.text()?;
                let members = take_members(input)?;
                let facts = take_facts(input)?;
                let (first, others) = members.split_first().ok_or(Refusal::BodyMalformed)?;
                Self::Primitive(Bound::join_named(node, kind, first, others, &facts)?)
            }
            StepCase::JoinInto => {
                let node = input.text()?;
                let members = take_members(input)?;
                let (first, others) = members.split_first().ok_or(Refusal::BodyMalformed)?;
                Self::Primitive(Bound::join_into(node, first, others)?)
            }
            StepCase::State => {
                let unit = input.text()?;
                let facts = take_facts(input)?;
                Self::Primitive(Bound::state(unit, &facts)?)
            }
            StepCase::Retract => {
                let unit = input.text()?;
                let facts = take_facts(input)?;
                Self::Primitive(Bound::retract(unit, &facts)?)
            }
            StepCase::Leave => {
                let unit = input.text()?;
                let node = input.text()?;
                Self::Primitive(Bound::leave(unit, node)?)
            }
            StepCase::Path => {
                let measure = input.id()?;
                let amount = input.text()?;
                let from = input.text()?;
                let to = input.text()?;
                Self::Primitive(Bound::path(measure, amount, from, to)?)
            }
            StepCase::Call => Self::Call(Nested::taken(input)?),
            StepCase::When | StepCase::Each => return Err(Refusal::BodyMalformed),
        })
    }
}

impl Once {
    /// The step's number and parts: an unguarded step is its action's bytes, a guarded one its parameter and then its action's.
    fn put(&self, out: &mut Vec<u8>) {
        match self {
            Self::Always(action) => action.put(out),
            Self::When { parameter, action } => {
                out.number(self.case().number());
                out.text(parameter);
                action.put(out);
            }
        }
    }

    /// The parts of the step of `case` read back.
    fn taken<'a, T: Take<'a>>(case: &StepCase, input: &mut T) -> Result<Self, Refusal> {
        match case {
            StepCase::When => {
                let parameter = input.text()?;
                let guarded = StepCase::from_number(input.number()?)?;
                Self::when(parameter, Action::taken(&guarded, input)?)
            }
            StepCase::Start | StepCase::Join | StepCase::Path | StepCase::State | StepCase::Retract | StepCase::Leave | StepCase::JoinNamed | StepCase::JoinInto | StepCase::Call | StepCase::Each => {
                Ok(Self::Always(Action::taken(case, input)?))
            }
        }
    }
}

impl Step {
    /// The step's number and parts, as `Body::put` writes each: an `each` is its list, the count of its steps and each step.
    pub(super) fn put(&self, out: &mut Vec<u8>) {
        match self {
            Self::Once(once) => once.put(out),
            Self::Each { list, steps } => {
                out.number(self.case().number());
                out.text(list);
                out.count(steps.len());
                for step in steps {
                    step.put(out);
                }
            }
        }
    }

    /// One step read back, as `put` wrote it.
    pub(super) fn taken<'a, T: Take<'a>>(input: &mut T) -> Result<Self, Refusal> {
        let case = StepCase::from_number(input.number()?)?;
        match case {
            StepCase::Each => {
                let list = input.text()?;
                let count = input.count()?;
                let mut steps = Vec::new();
                for _step in 0..count {
                    let inner = StepCase::from_number(input.number()?)?;
                    steps.push(Once::taken(&inner, input)?);
                }
                Self::each(list, steps)
            }
            StepCase::Start | StepCase::Join | StepCase::Path | StepCase::State | StepCase::Retract | StepCase::Leave | StepCase::JoinNamed | StepCase::JoinInto | StepCase::Call | StepCase::When => {
                Ok(Self::Once(Once::taken(&case, input)?))
            }
        }
    }
}
