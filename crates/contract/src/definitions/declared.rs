//! Is a kind version as the engine's carried version takes it.

use base::id::Uuid;
use unit::shelf::Class as KindClass;

/// A kind version as the engine's carried version takes it: its class, its name and its body bytes, with the fact names its body names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declared {
    pub(super) class: KindClass,
    pub(super) name: String,
    pub(super) body: Vec<u8>,
    pub(super) facts: Vec<String>,
    /// The ids of the measures the kind holds value in.
    pub(super) measures: Vec<Uuid>,
}

impl Declared {
    /// The ids of the measures the kind holds value in, in the order the file writes them.
    #[must_use]
    pub fn measures(&self) -> &[Uuid] {
        &self.measures
    }

    /// The kind's class.
    #[must_use]
    pub fn class(&self) -> KindClass {
        self.class.clone()
    }

    /// The kind's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The kind's body, as the class's codec writes it.
    #[must_use]
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// The names of the facts the kind lists, in the order the file lists them.
    #[must_use]
    pub fn facts(&self) -> &[String] {
        &self.facts
    }
}
