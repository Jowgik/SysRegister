//! Says whether a kind property stands under the version in force of its kind.

use crate::kind_rules::refusal::Rule;
use record::start::Under;

/// Whether the kind property `under` stands under a kind whose version in force is `in_force`: a version from the first up to the
/// one in force. The one rule of a pin in force, for the wall's kinds (`WallKinds::resolved`) and its trigger kinds
/// (`timed::Timed::trigger_kind`) alike.
///
/// # Errors
/// `UnitOfNoKindInForce` for a version past the one in force (a version below the first is no `Under`).
pub(crate) const fn within(under: &Under, in_force: i64) -> Result<(), Rule> {
    if under.version() <= in_force { Ok(()) } else { Err(Rule::UnitOfNoKindInForce) }
}
