//! A trigger kind as the body of a kind version.

use crate::records::Sensitivity;
use crate::refusal::Refusal;
use crate::shelf::{Body, Class};
use crate::triggers::kind::Trigger;
use crate::triggers::origin::Origin;
use base::codec::{Put, Take};

impl Body for Trigger {
    const CLASS: Class = Class::Trigger;

    fn put(&self, out: &mut Vec<u8>) {
        self.origin.put(out);
        out.count(self.attributes.len());
        for (attribute, mark) in &self.attributes {
            out.id(*attribute);
            out.number(mark.number());
        }
    }

    fn get<'a, T: Take<'a>>(input: &mut T) -> Result<Self, Refusal> {
        let mut kind = Self::new(Origin::get(input)?);
        let count = input.count()?;
        for _each in 0..count {
            let attribute = input.id()?;
            kind = kind.with(attribute, Sensitivity::taken::<T>(input.number()?)?)?;
        }
        Ok(kind)
    }

    fn satisfiable(&self) -> Result<(), Refusal> {
        Ok(())
    }
}
