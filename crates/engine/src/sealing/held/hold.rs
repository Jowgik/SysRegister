//! What a reader of the record asks of the audit.

use super::held_unit::HeldUnit;
use crate::cause::Held;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};

/// What the audit holds out, as the one question a reader of the record asks of it: is this act, or a unit it names, held out. Made
/// only from the sets the audit made (`Hold::of`), so a reader that decides from the record asks the audit and keeps no list of
/// its own (design.md section 11: a writer never decides from a row the audit has not held to its tag and to the seal).
#[derive(Debug, Clone)]
pub struct Hold<'a> {
    units: &'a BTreeMap<Uuid, HeldUnit>,
    acts: &'a BTreeSet<Uuid>,
}

impl<'a> Hold<'a> {
    /// The hold of an audit: the units it holds out and the acts that have a row failing its tag or the seal.
    pub(crate) const fn of(units: &'a BTreeMap<Uuid, HeldUnit>, acts: &'a BTreeSet<Uuid>) -> Self {
        Self { units, acts }
    }

    /// Whether `act` has a row the audit does not vouch for, or one of `named` is a unit held out.
    pub(crate) fn holds(&self, act: Uuid, named: &[Uuid]) -> bool {
        self.acts.contains(&act) || named.iter().any(|unit| self.units.contains_key(unit))
    }

    /// Whether one of `units` is held out: each asked of the held units by its key.
    pub(crate) fn touches(&self, units: &BTreeSet<Uuid>) -> bool {
        self.refusal(units).is_some()
    }

    /// The refusal of the first of `units` held out, by its reason: a store behind the head and one disagreeing with it have
    /// their own codes, and every other failing row the wall's one held code. None when no unit is held.
    pub(crate) fn refusal(&self, units: &BTreeSet<Uuid>) -> Option<Held> {
        // Each unit asked of the held units by its key, in the set's order; the first held answers.
        for unit in units {
            if let Some(held) = self.units.get(unit) {
                return Some(held.why.held());
            }
        }
        None
    }
}
