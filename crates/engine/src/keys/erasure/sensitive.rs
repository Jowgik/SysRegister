//! Holds an erasure to the facts marked sensitive.

use crate::keys::erasure::Erasure;
use crate::keys::identity::owner::Owner;
use crate::keys::refusal::EraseRefusal;
use crate::refusal::Refusal;
use base::id::Uuid;
use std::collections::BTreeSet;

impl Erasure {
    /// The erasure held to `marked`, the attributes the wall's kinds in force mark sensitive: every fact it names must be one
    /// (ADR 0012, Enforcement), or the whole erasure is refused and no key is destroyed.
    ///
    /// # Errors
    /// `EraseNotSensitive` when a fact named is not marked sensitive.
    pub(crate) fn sensitive(self, marked: &BTreeSet<Uuid>) -> Result<SensitiveErasure, Refusal> {
        self.held_to(marked).ok_or(Refusal::EraseNotSensitive)
    }

    /// The erasure of an act held to `marked`, as `sensitive` holds a caller's (ADR 0012 step 2): the same check, refused with the
    /// cause an act's refusal is recorded with, so the refused act stands in the wall's history with it.
    ///
    /// # Errors
    /// `EraseRefusal::NotSensitive` (JG814) when a fact named is not marked sensitive.
    pub(crate) fn judged(&self, marked: &BTreeSet<Uuid>) -> Result<SensitiveErasure, EraseRefusal> {
        self.clone().held_to(marked).ok_or(EraseRefusal::NotSensitive)
    }

    /// The erasure of an act the record holds as applied: the writer held it to the kinds in force when the act applied (`judged`), and
    /// the record is the proof of it, so a kind that no longer marks the fact does not stop the destruction the act ordered. Only
    /// `ErasureAct::recorded` calls it, for a read row whose outcome is applied.
    pub(in crate::keys) fn recorded(&self) -> SensitiveErasure {
        SensitiveErasure { unit: self.unit, facts: self.facts.clone() }
    }

    /// The one check of an erasure: every fact it names is among `marked`, or there is no sensitive erasure of it.
    fn held_to(self, marked: &BTreeSet<Uuid>) -> Option<SensitiveErasure> {
        if self.facts.is_subset(marked) { Some(SensitiveErasure { unit: self.unit, facts: self.facts }) } else { None }
    }
}

/// An erasure whose every fact the wall's kinds in force marked sensitive when it was asked: made only by the one check
/// (`Erasure::held_to`) or from an act the record holds as applied, which passed it (`Erasure::recorded`), and the only thing the
/// writer destroys keys for. Its fields are private and it has no public maker, so no caller builds one past the check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SensitiveErasure {
    unit: Uuid,
    facts: BTreeSet<Uuid>,
}

impl SensitiveErasure {
    /// The unit the erased facts are of.
    #[must_use]
    pub const fn unit(&self) -> Uuid {
        self.unit
    }

    /// The facts named, each marked sensitive.
    #[must_use]
    pub const fn facts(&self) -> &BTreeSet<Uuid> {
        &self.facts
    }

    /// The owner of every value the erasure names in `wall`: each fact as its unit or node holds it, and as the wall holds it for an
    /// act's own trigger, action or transaction (`ValueId::command_fact`).
    pub(crate) fn owners(&self, wall: Uuid) -> impl Iterator<Item = Owner> + '_ {
        self.facts.iter().flat_map(move |fact| [Owner::of(self.unit, *fact), Owner::of(wall, *fact)])
    }
}
