//! One version of a unit as the dump writes it.

use base::fact::FactValue;
use base::id::Uuid;
use std::collections::BTreeMap;

/// One version of a unit as the dump writes it: its number, its transaction and time, and the facts its chain holds then, each by
/// its attribute. A value may be opened plaintext, so Debug shows the count of facts only.
pub struct Stood {
    pub(super) version: i64,
    pub(super) transaction: Uuid,
    pub(super) time: i64,
    pub(super) facts: BTreeMap<Uuid, FactValue>,
}

impl std::fmt::Debug for Stood {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Stood").field("version", &self.version).field("transaction", &self.transaction).field("time", &self.time).field("facts", &self.facts.len()).finish()
    }
}
