//! A unit's fact of one attribute, stated or not.

use super::id_stated::id_stated;
use base::fact::FactValue;
use base::id::Uuid;
use contract::refusal::Refusal;
use std::collections::BTreeMap;

/// A unit's fact of one attribute: stated, with its value, or not stated, which is no value.
#[derive(Debug, Clone)]
pub enum Stated<'a> {
    /// The current value.
    Value(&'a FactValue),
    /// The unit states no current fact of the attribute.
    Unstated,
}

impl<'a> Stated<'a> {
    /// The fact of `attribute` among `facts`, by one keyed read.
    pub(crate) fn of(facts: &'a BTreeMap<Uuid, FactValue>, attribute: Uuid) -> Self {
        match facts.get(&attribute) {
            Some(value) => Self::Value(value),
            None => Self::Unstated,
        }
    }

    /// The id the fact states, when it is stated.
    ///
    /// # Errors
    /// As `id_stated`.
    pub(super) fn id(self) -> Result<Option<Uuid>, Refusal> {
        match self {
            Self::Value(value) => id_stated(value).map(Some),
            Self::Unstated => Ok(None),
        }
    }
}
