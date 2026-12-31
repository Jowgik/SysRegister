//! The order of a page.

use crate::keyed::key::Key;
use crate::keyed::page::direction::Direction;
use crate::keyed::page::unkeyed::Unkeyed;
use base::fact::FactType;
use base::id::Uuid;

/// The order of a page: a fact, by its attribute and the key its type is compared by, and a direction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sort {
    pub(super) attribute: Uuid,
    pub(super) key: Key,
    pub(super) direction: Direction,
}

impl Sort {
    /// The order by the fact `attribute`, of `fact_type`, in `direction`.
    ///
    /// # Errors
    /// `Unkeyed::OrderNotKeyed` for bytes and a decimal, whose values no order names.
    pub fn of(attribute: Uuid, fact_type: &FactType, direction: Direction) -> Result<Self, Unkeyed> {
        let key = Key::of(fact_type).ok_or(Unkeyed::OrderNotKeyed)?;
        Ok(Self { attribute, key, direction })
    }
}
