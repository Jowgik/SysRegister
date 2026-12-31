//! A trigger's call as the bytes of a kind's body.

use crate::Pinned;
use crate::refusal::Refusal;
use crate::triggers::call::Call;
use base::codec::{Part, Put, Take};

impl Call {
    pub(super) fn put(&self, out: &mut Vec<u8>) {
        self.operation.put(out);
        out.id(self.target);
        out.text(&self.stated);
        out.count(self.sources.len());
        for (parameter, attribute) in &self.sources {
            out.text(parameter);
            out.id(*attribute);
        }
    }

    pub(super) fn get<'a, T: Take<'a>>(input: &mut T) -> Result<Self, Refusal> {
        let operation = Pinned::take(input)?;
        let target = input.id()?;
        let stated = input.text()?;
        let count = input.count()?;
        let mut sources = Vec::new();
        for _each in 0..count {
            sources.push((input.text()?, input.id()?));
        }
        Self::new(operation.name(), operation.version(), target, stated, &sources)
    }
}
