//! What a wall's facts are named with.

use base::id::Uuid;
use engine::declaration::fact::FactDeclaration;
use std::collections::BTreeMap;

/// What the answer of a wall's kinds names its facts with: the wall's standing declarations and the names its acts stated.
#[derive(Debug, Clone)]
pub struct Naming<'a> {
    pub(super) declared: &'a BTreeMap<Uuid, FactDeclaration>,
    pub(super) labels: &'a BTreeMap<Uuid, String>,
}

impl<'a> Naming<'a> {
    /// The declarations and the names of one wall.
    #[must_use]
    pub const fn of(declared: &'a BTreeMap<Uuid, FactDeclaration>, labels: &'a BTreeMap<Uuid, String>) -> Self {
        Self { declared, labels }
    }
}
