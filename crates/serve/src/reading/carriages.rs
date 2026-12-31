//! The kind versions a wall's acts carry.

use super::engine_rule::engine_rule;
use base::id::Uuid;
use contract::refusal::Refusal;
use engine::kind_rules::carried::Act;
use engine::kind_rules::kinds::{Held, WallKinds};
use engine::kind_rules::row::Declaration;
use std::collections::{BTreeMap, BTreeSet};

/// The kind versions the acts of a wall carry: each declaration as its class parsed it, and, by its name and version, the transaction
/// of the act that carried it and how it was carried, with the version it restores for each a rollback made.
#[derive(Debug)]
pub struct Carriages {
    pub(super) declarations: Vec<Declaration>,
    pub(super) ways: BTreeMap<(String, i64), (Uuid, Act)>,
    pub(super) restored: BTreeMap<(String, i64), i64>,
}

impl Carriages {
    /// The version the version `version` of the kind `name` restores, none for one no rollback made.
    pub(crate) fn restored_by(&self, name: &str, version: i64) -> Option<i64> {
        self.restored.get(&(String::from(name), version)).copied()
    }

    /// Every version of the kind `name` the acts carried, none when no act carried it.
    pub(crate) fn held_as<'a>(&'a self, name: &str) -> impl Iterator<Item = &'a Held> {
        self.declarations.iter().filter(move |declaration| declaration.name() == name).map(Declaration::held)
    }

    /// The names of the kinds the acts declared, each once.
    pub(crate) fn names(&self) -> BTreeSet<&str> {
        self.declarations.iter().map(Declaration::name).collect()
    }

    /// The kinds of `wall` at the version in force, as the writer rebuilds them from the wall's carried versions.
    ///
    /// # Errors
    /// The engine's refusal of a version history that does not rebuild.
    pub(crate) fn in_force(&self, wall: Uuid) -> Result<WallKinds, Refusal> {
        WallKinds::restored(wall, &self.declarations).map_err(engine_rule)
    }

    /// Every version of the kind `name` the acts carried, earliest first, each with the transaction of the act that carried it and how.
    ///
    /// # Errors
    /// `KindUnknown` when no act carried the kind.
    pub(crate) fn versions_of(&self, name: &str) -> Result<Vec<(&Declaration, Uuid, Act)>, Refusal> {
        let mut versions = Vec::new();
        for declaration in self.declarations.iter().filter(|declaration| declaration.name() == name) {
            let (transaction, act) = self.ways.get(&(String::from(name), declaration.version())).ok_or(Refusal::KindUnknown)?.clone();
            versions.push((declaration, transaction, act));
        }
        if versions.is_empty() {
            return Err(Refusal::KindUnknown);
        }
        versions.sort_by_key(|(declaration, _transaction, _act)| declaration.version());
        Ok(versions)
    }

    /// The transaction of the act that carried the kind `name` at `version`.
    ///
    /// # Errors
    /// `KindUnknown` when no act carried that version.
    pub(crate) fn transaction_of(&self, name: &str, version: i64) -> Result<Uuid, Refusal> {
        self.ways.get(&(String::from(name), version)).map(|(transaction, _act)| *transaction).ok_or(Refusal::KindUnknown)
    }
}
