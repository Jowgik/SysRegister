//! The version of a kind a deploy brings a wall to.

use crate::reading::Carriages;
use contract::definitions::Declared;
use contract::refusal::Refusal;
use engine::kind_rules::kinds::{Held, HeldKind, WallKinds};

/// The version of a kind a deploy brings a wall to. A trigger's call pins to its number, the version the deploy declares or holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TargetVersion<'a> {
    /// The project declared the file's class and body as this version, and the wall holds it or may move to it.
    Declared(&'a Held),
    /// The project holds no version the wall may take with the file's class and body, and declares it next, under this number.
    Next(i64),
}

impl<'a> TargetVersion<'a> {
    /// The version of `kind`, the file's, a deploy brings a wall to, `project` the versions the project's acts carry and `wall` the kinds the
    /// wall holds: the newest version of the project with the file's class and body that is not below the wall's own. A project declares a
    /// version once and each wall takes it by its own move (design.md 4.7), so a wall behind another takes the version already declared. A
    /// version below the wall's own is not one it may take ("A wall never moves back"), so its body is declared again as the next.
    ///
    /// # Errors
    /// The record unit's `VersionOverflow` for a newest version at the highest a number holds.
    pub(super) fn of(project: &'a Carriages, wall: &WallKinds, kind: &Declared) -> Result<Self, Refusal> {
        let stands = wall.in_force(kind.name()).map(HeldKind::version);
        let same = project.held_as(kind.name()).filter(|held| held.class() == kind.class() && held.encoded() == kind.body());
        match same.filter(|held| Some(held.version()) >= stands).max_by_key(|held| held.version()) {
            Some(held) => Ok(Self::Declared(held)),
            None => Ok(Self::Next(record::version::next_after(project.held_as(kind.name()).map(HeldKind::version).max())?)),
        }
    }

    /// The version's number.
    pub(super) fn version(&self) -> i64 {
        match self {
            Self::Declared(held) => held.version(),
            Self::Next(version) => *version,
        }
    }
}
