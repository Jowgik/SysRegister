//! The stored form of a kind of trigger a command declares.

use crate::refusal::Refusal;
use crate::timed::KindStatement;
use base::codec::{Part, Put, Take};

/// A kind of trigger a stored command declares: its name, then its generic body in the one encoding of the body (`unit::shelf::Body`).
impl Part for KindStatement {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        let mut encoded = Vec::new();
        unit::shelf::Body::put(self.body(), &mut encoded);
        put.text(self.name());
        put.bytes(&encoded);
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        let (name, encoded) = (take.text()?, take.bytes()?);
        let mut input = T::over(encoded);
        let body = <unit::triggers::Trigger as unit::shelf::Body>::get(&mut input).map_err(crate::kind_rules::refusal::Rule::Unit)?;
        input.end()?;
        Self::new(name, body)
    }
}
