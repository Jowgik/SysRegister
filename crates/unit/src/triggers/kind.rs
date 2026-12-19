//! What a trigger kind is.

use crate::records::Sensitivity;
use crate::triggers::origin::Origin;
use base::id::Uuid;
use std::collections::BTreeMap;

/// The kind of every trigger unit: the origin its triggers come from and the attributes of the facts a trigger states, each declared
/// sensitive or not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trigger {
    pub(super) attributes: BTreeMap<Uuid, Sensitivity>,
    pub(super) origin: Origin,
}

impl crate::records::Describes for Trigger {
    fn described(&self) -> &BTreeMap<Uuid, Sensitivity> {
        &self.attributes
    }
}

impl Trigger {
    /// A trigger kind of `origin` that states no fact yet.
    #[must_use]
    pub const fn new(origin: Origin) -> Self {
        Self { attributes: BTreeMap::new(), origin }
    }

    /// Where a trigger of the kind comes from.
    #[must_use]
    pub const fn origin(&self) -> &Origin {
        &self.origin
    }
}
