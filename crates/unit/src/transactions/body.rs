//! A transaction kind as the body of a kind version.

use crate::records::Sensitivity;
use crate::refusal::Refusal;
use crate::shelf::{Body, Class};
use crate::transactions::atomicity::Atomicity;
use crate::transactions::effect::Effect;
use crate::transactions::kind::Transaction;
use base::codec::{Put, Take};
use base::id::Uuid;

impl Body for Transaction {
    const CLASS: Class = Class::Transaction;

    fn put(&self, out: &mut Vec<u8>) {
        out.number(self.atomicity.number());
        out.count(self.effects.len());
        for effect in &self.effects {
            out.number(effect.number());
        }
        out.count(self.attributes.len());
        for (attribute, mark) in &self.attributes {
            out.id(*attribute);
            out.number(mark.number());
        }
    }

    fn satisfiable(&self) -> Result<(), Refusal> {
        if self.effects.is_empty() { Err(Refusal::EffectsNone) } else { Ok(()) }
    }

    fn get<'a, T: Take<'a>>(input: &mut T) -> Result<Self, Refusal> {
        let atomicity = Atomicity::from_number(input.number()?)?;
        let effects = input.each(|input| Effect::from_number(input.number()?))?;
        let marked = input.each(|input| -> Result<(Uuid, Sensitivity), Refusal> { Ok((input.id()?, Sensitivity::taken::<T>(input.number()?)?)) })?;
        let kind = Self::allowing(&effects, &marked)?;
        if kind.effects.len() == effects.len() && kind.attributes.len() == marked.len() && kind.atomicity == atomicity { Ok(kind) } else { Err(Refusal::BodyMalformed) }
    }
}
