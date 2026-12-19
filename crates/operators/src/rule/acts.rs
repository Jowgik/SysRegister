//! What a context holds of the act.

use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};

/// What the writer's memory holds of the act: who acts, which facts of the unit the act states, and who asserted facts before,
/// each held keyed so an operand reads it by its key.
#[derive(Debug, Clone)]
pub enum Acts {
    /// The context was given no act: an operand that reads one is refused with `ActNotGiven`.
    Unknown,
    /// The act of `agent`, stating `stated`, over what `earlier` records.
    Known {
        /// The agent of the act.
        agent: Uuid,
        /// The attributes of the unit the act states.
        stated: BTreeSet<Uuid>,
        /// Who last asserted each fact before the act, keyed by the unit and the fact's attribute.
        earlier: BTreeMap<(Uuid, Uuid), Uuid>,
    },
}
