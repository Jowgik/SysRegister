//! A kind version as the bytes an act declares it by.

use crate::Pinned;
use crate::refusal::Refusal;
use crate::shelf::body::Body;
use crate::shelf::class::Class;
use crate::shelf::version::Version;
use base::codec::Take;

impl<B: Body> Version<B> {
    /// The body as the bytes an act declares it by: the encoding of its type, never text.
    #[must_use]
    pub fn encoded(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.body.put(&mut out);
        out
    }

    /// A version read back from what an act declared: its class number, name, version and body bytes.
    ///
    /// # Errors
    /// `ClassUnknown` or `ClassMismatch` for a class that is not this body's, the version's refusal, or the body's.
    pub(crate) fn stored(class: i64, name: &str, version: i64, body: &[u8]) -> Result<Self, Refusal> {
        if Class::from_number(class)? != B::CLASS {
            return Err(Refusal::ClassMismatch);
        }
        let mut input: &[u8] = body;
        let read = B::get(&mut input)?;
        input.end()?;
        read.satisfiable()?;
        Ok(Self { pinned: Pinned::of(name, version)?, body: read })
    }
}
