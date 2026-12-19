//! Is a trigger kind made.

use unit::shelf::Class;
use unit::triggers::Trigger;

/// A trigger kind made: its class, its body bytes as the class's codec writes them, and the fact names it lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Made {
    pub(super) body: Trigger,
    pub(super) bytes: Vec<u8>,
    pub(super) facts: Vec<String>,
}

impl Made {
    /// The class, always the trigger class.
    #[must_use]
    pub const fn class(&self) -> Class {
        Class::Trigger
    }

    /// The body.
    #[must_use]
    pub const fn body(&self) -> &Trigger {
        &self.body
    }

    /// The body's bytes.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The fact names the kind lists, in the file's order.
    #[must_use]
    pub fn facts(&self) -> &[String] {
        &self.facts
    }
}
