//! The parts of a bound step as the bytes of a kind's body.

use crate::operations::bound::{Bound, StepCase};
use crate::refusal::Refusal;
use base::codec::{Put, Take};
use base::id::Uuid;

/// A step's facts written: a count, then each attribute and parameter.
pub(super) fn put_facts(out: &mut Vec<u8>, facts: &[(Uuid, String)]) {
    out.count(facts.len());
    for (attribute, parameter) in facts {
        out.id(*attribute);
        out.text(parameter);
    }
}

/// A step's facts read back, as `put_facts` wrote them.
fn take_facts<'a>(input: &mut &'a [u8]) -> Result<Vec<(Uuid, &'a str)>, Refusal> {
    let count = input.count()?;
    let mut facts = Vec::with_capacity(count);
    for _fact in 0..count {
        let attribute = input.id()?;
        facts.push((attribute, input.text()?));
    }
    Ok(facts)
}

impl Bound {
    /// One step read back, as `Body::put` wrote it.
    pub(super) fn taken(input: &mut &[u8]) -> Result<Self, Refusal> {
        match StepCase::from_number(input.number()?)? {
            StepCase::Start => {
                let unit = input.text()?;
                let kind = input.text()?;
                let facts = take_facts(input)?;
                Bound::start(unit, kind, &facts)
            }
            StepCase::Join => {
                let kind = input.text()?;
                let members = take_members(input)?;
                let facts = take_facts(input)?;
                let (first, others) = members.split_first().ok_or(Refusal::BodyMalformed)?;
                Bound::join(kind, first, others, &facts)
            }
            StepCase::JoinNamed => {
                let node = input.text()?;
                let kind = input.text()?;
                let members = take_members(input)?;
                let facts = take_facts(input)?;
                let (first, others) = members.split_first().ok_or(Refusal::BodyMalformed)?;
                Bound::join_named(node, kind, first, others, &facts)
            }
            StepCase::State => {
                let unit = input.text()?;
                let facts = take_facts(input)?;
                Bound::state(unit, &facts)
            }
            StepCase::Retract => {
                let unit = input.text()?;
                let facts = take_facts(input)?;
                Bound::retract(unit, &facts)
            }
            StepCase::Leave => {
                let unit = input.text()?;
                let node = input.text()?;
                Bound::leave(unit, node)
            }
            StepCase::Path => {
                let measure = input.id()?;
                let amount = input.text()?;
                let from = input.text()?;
                let to = input.text()?;
                Bound::path(measure, amount, from, to)
            }
        }
    }
}

/// The members of a Join step read back, as `Body::put` wrote them after its kind.
fn take_members<'a>(input: &mut &'a [u8]) -> Result<Vec<&'a str>, Refusal> {
    let count = input.count()?;
    let mut members = Vec::with_capacity(count);
    for _member in 0..count {
        members.push(input.text()?);
    }
    Ok(members)
}
