//! The facts of a kind a query may name.

use base::id::Uuid;
use contract::refusal::Refusal;
use std::collections::BTreeMap;
use unit::records::{Describes, Sensitivity};
use unit::shelf::Stored as Held;

/// The marks of the facts a kind version describes.
pub(super) fn described(held: &Held) -> &BTreeMap<Uuid, Sensitivity> {
    match held {
        Held::Agent(kind) => kind.body().described(),
        Held::Entity(kind) => kind.body().described(),
        Held::Membership(kind) => kind.body().described(),
        Held::Operation(kind) => kind.body().described(),
        Held::Transaction(kind) => kind.body().described(),
        Held::Trigger(kind) => kind.body().described(),
    }
}

/// The fact a query names, refused when the kind does not describe it or it is sensitive.
pub(super) fn described_open(marks: &BTreeMap<Uuid, Sensitivity>, attribute: Uuid) -> Result<(), Refusal> {
    match marks.get(&attribute) {
        None => Err(Refusal::QueryFactNotInKind),
        Some(Sensitivity::Sensitive) => Err(Refusal::QueryFactSensitive),
        Some(Sensitivity::NotSensitive) => Ok(()),
    }
}
