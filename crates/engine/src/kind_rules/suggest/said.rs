//! A state as a suggestion says it.

use crate::kind_rules::kinds::{Held, HeldKind};
use base::id::Uuid;
use unit::records::Sensitivity;

/// A state a unit or a node stands in, as a suggestion says it: the text, or that the fact is sensitive and its value is not said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    /// The state, as the unit states it: its attribute is not sensitive in the version left or in the version moved to.
    Value(String),
    /// The state's attribute is sensitive in the version left or in the version moved to: it is named by its attribute, never by its value.
    Withheld,
}

impl Said {
    /// What `value`, stated under `attribute`, is said as, given the version the wall holds (`left`) and the version it moves to
    /// (`moved`): withheld when either marks the attribute sensitive.
    #[must_use]
    pub fn of(left: &Held, moved: &Held, attribute: Uuid, value: &str) -> Self {
        match (left.mark(attribute), moved.mark(attribute)) {
            (Some(Sensitivity::Sensitive), _left_or_moved) | (_left_or_moved, Some(Sensitivity::Sensitive)) => Self::Withheld,
            (Some(Sensitivity::NotSensitive) | None, Some(Sensitivity::NotSensitive) | None) => Self::Value(value.to_owned()),
        }
    }
}
