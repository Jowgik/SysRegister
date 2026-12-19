//! Names stated as a list, each held once.

use crate::refusal::Refusal;
use std::collections::BTreeSet;

/// The states of a kind, named once each.
pub(super) fn named(states: &[&str]) -> Result<BTreeSet<String>, Refusal> {
    if states.is_empty() {
        return Err(Refusal::StatesNone);
    }
    let mut named = BTreeSet::new();
    for state in states {
        if !named.insert(base::text::named(state)?) {
            return Err(Refusal::StateRepeated);
        }
    }
    Ok(named)
}
