//! A mod as the bytes an act declares it by.

use crate::mods::unit_mod::Mod;
use crate::refusal::Refusal;
use crate::shelf::{Body, Version};

impl<B: Body> Mod<B> {
    /// The body as the bytes an act declares it by: the encoding of its type, never text.
    #[must_use]
    pub fn encoded(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.body.put(&mut out);
        out
    }

    /// A mod read back from what an act declared: its class number, the kind, the version and the body bytes.
    ///
    /// # Errors
    /// `ClassUnknown` or `ClassMismatch`, the refusal of the name or of the body, or `Unsatisfiable`.
    pub fn stored(class: i64, kind: &str, version: i64, body: &[u8]) -> Result<Self, Refusal> {
        let read = Version::<B>::stored(class, kind, version, body)?;
        Ok(Self { kind: read.pinned().clone(), body: read.body().clone() })
    }
}
