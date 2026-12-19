//! A unit's own mod of its kind.

/// A unit's own mod of its kind (founder, 2026-11-16: "a unit can have it's own extension/ mod of kinds"), as its start row holds
/// it: the class number of the kind it modifies and the body the unit is held to instead, as the bytes the one encoding of the kinds
/// writes (`base::codec`). The atom holds a number and bytes and reads neither; the engine reads the body by the class of the kind in
/// force (`judge::carried_mod`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Modded {
    pub(super) class: i64,
    pub(super) body: Vec<u8>,
}

impl Modded {
    /// The mod of class `class` whose body is the bytes `body`.
    ///
    /// # Errors
    /// The abstract unit's `BlobTooLong` for a body longer than a fact's bytes hold.
    pub fn of(class: i64, body: &[u8]) -> Result<Self, base::refusal::Refusal> {
        Ok(Self { class, body: base::blob::parse(body)? })
    }

    /// The class number of the kind modified.
    #[must_use]
    pub const fn class(&self) -> i64 {
        self.class
    }

    /// The body the unit is held to, as its bytes.
    #[must_use]
    pub fn body(&self) -> &[u8] {
        &self.body
    }
}
