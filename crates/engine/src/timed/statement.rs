//! A trigger kind as an act of the retired door states it.

use crate::refusal::Refusal as EngineRefusal;
use unit::triggers::Trigger;

/// A trigger kind as an act of the retired door states it (`Declare::Kind`): the name and the generic body. Made only by `new`, which
/// holds the name to the one check of a name; its fields are private. It is read and written by the command's codec and hashed with
/// its command, and nothing takes it into force: no judgment and no `Timed` reads one, so the door cannot be opened again by a call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KindStatement {
    pub(super) name: String,
    pub(super) body: Trigger,
}

impl KindStatement {
    /// The trigger kind named `name`, with the body `body`.
    ///
    /// # Errors
    /// The abstract unit's `TextHoldsNul` or `TextTooLong` (`base::text::named`); `KindNameBlank`; `KindNameTooLong`.
    pub fn new(name: &str, body: Trigger) -> Result<Self, EngineRefusal> {
        Ok(Self { name: Self::named(name)?, body })
    }

    /// The kind's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The generic body of the kind.
    #[must_use]
    pub const fn body(&self) -> &Trigger {
        &self.body
    }
}
