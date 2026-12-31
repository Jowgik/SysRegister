//! What the window's acts realized under each kind.

use super::checked::Checked;
use super::used::Used;
use base::mark::Read as Marked;
use engine::kind_rules::kinds::{Held, HeldKind, WallKinds};
use engine::kind_rules::row::Declaration;
use std::collections::BTreeSet;

/// The apps of the window under each kind: starts, nodes begun, actions, transactions and triggers.
#[derive(Debug)]
pub struct Realized {
    pub(super) starts: Vec<record::start::Under>,
    pub(super) nodes: Vec<record::start::Under>,
    pub(super) actions: Vec<record::start::Under>,
    pub(super) transactions: Vec<record::start::Under>,
    pub(super) triggers: Vec<record::start::Under>,
}

impl Realized {
    pub(super) fn used(&self, held: &Held) -> Used {
        let family = match held {
            Held::Agent(_version) => &self.starts,
            Held::Entity(_version) => &self.starts,
            Held::Membership(_version) => &self.nodes,
            Held::Operation(_version) => &self.actions,
            Held::Transaction(_version) => &self.transactions,
            Held::Trigger(_version) => &self.triggers,
        };
        let name = held.name();
        let version = held.version();
        let mut used = false;
        for under in family {
            if under.name() == name && under.version() == version {
                used = true;
            }
        }
        Used { name: String::from(name), used }
    }

    /// Check 3: whether every kind of the build `held` in force at `version` had an act of the window under it, and the check's words. No
    /// kind at the version, or no build, is a failed check.
    pub(super) fn kinds_measured(&self, held: Option<&(Vec<Declaration<Marked>>, WallKinds)>, version: i64) -> Checked {
        let mut used = Vec::new();
        if let Some((rows, kinds)) = held {
            let names: BTreeSet<&str> = rows.iter().map(Declaration::<Marked>::name).collect();
            for name in names {
                if let Some(one) = kinds.in_force(name) && one.version() == version {
                    used.push(self.used(one));
                }
            }
        }
        if used.is_empty() {
            return Checked::Failed(format!("The wall holds no kind at version {version}, so no kind could be measured."));
        }
        let unused: Vec<&str> = used.iter().filter(|kind| !kind.used).map(|kind| kind.name.as_str()).collect();
        if unused.is_empty() {
            Checked::Passed(format!("Every kind at version {version} had a unit started and every operation was called."))
        } else {
            Checked::Failed(format!("Kinds not used at version {version}: {}.", unused.join(", ")))
        }
    }
}
