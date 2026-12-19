//! A transaction kind as the body of a kind version.

use crate::records::Sensitivity;
use crate::refusal::Refusal;
use crate::shelf::{Body, Class};
use crate::transactions::atomicity::Atomicity;
use crate::transactions::effect::Effect;
use crate::transactions::kind::Transaction;
use base::codec::{Put, Take};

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

    fn get(input: &mut &[u8]) -> Result<Self, Refusal> {
        let atomicity = Atomicity::from_number(input.number()?)?;
        let count = input.count()?;
        let mut effects = Vec::with_capacity(count);
        for _each in 0..count {
            effects.push(Effect::from_number(input.number()?)?);
        }
        let named = input.count()?;
        let mut marked = Vec::with_capacity(named);
        for _each in 0..named {
            marked.push((input.id()?, Sensitivity::from_number(input.number()?)?));
        }
        let kind = Self::allowing(&effects, &marked)?;
        if kind.effects.len() == count && kind.attributes.len() == named && kind.atomicity == atomicity { Ok(kind) } else { Err(Refusal::BodyMalformed) }
    }
}
