//! The business date a kind version marks.

use crate::kind_rules::kinds::Held;
use unit::records::{BusinessDate, Stateful};

/// The business date the kind version `held` marks (founder-rulings.md, 2026-11-29, "C1"): an entity's or an agent's facets hold
/// it; a kind of another class marks none, since the marker lives in the record kinds' sealed body and a node marker is not in the
/// model (docs/design/business-date.md, "Left out").
#[must_use]
pub fn marker(held: &Held) -> BusinessDate {
    match held {
        Held::Entity(kind) => kind.body().business_date(),
        Held::Agent(kind) => kind.body().business_date(),
        Held::Membership(_) | Held::Operation(_) | Held::Transaction(_) | Held::Trigger(_) => BusinessDate::Unmarked,
    }
}
