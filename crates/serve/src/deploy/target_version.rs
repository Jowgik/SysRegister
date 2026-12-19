//! The version a deploy brings a kind to.

use contract::refusal::Refusal;
use engine::kind_rules::kinds::{Held, HeldKind};
use unit::shelf::Class as KindClass;

/// The version the project holds a kind at after this deploy: the version in force when it already carries the same class and body,
/// else the next one the project declares. A trigger's call pins to this, the version the deploy declares or holds.
///
/// # Errors
/// The record unit's `VersionOverflow` for a version in force at the highest a number holds.
pub(super) fn target_version(held: Option<&Held>, class: KindClass, body: &[u8]) -> Result<i64, Refusal> {
    match held {
        Some(each) if each.class() == class && each.encoded() == body => Ok(each.version()),
        Some(each) => record::version::next_after(Some(each.version())).map_err(Refusal::from),
        None => record::version::next_after(None).map_err(Refusal::from),
    }
}
