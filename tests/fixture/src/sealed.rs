//! The sealed acts by which a project declared kind versions, kept once for every engine test folder that moves a wall to a version.

use crate::outcome::applied;
use base::id::Uuid;
use engine::command::Command;
use engine::walls::Walls;
use engine::writer::Writer;
use std::sync::Arc;
use support::failure::Failure;
use support::project::sealer_of;

/// The sealed acts by which a project declared kind versions, by the kind's name and version: what a wall's move to a version carries
/// (design.md 4.7), made once when the project's act is applied (`support::declared_by`) and read when the wall moves.
#[derive(Debug, Clone)]
pub struct Sealed {
    held: Arc<std::sync::Mutex<std::collections::BTreeMap<(String, i64), engine::kind_rules::declaring::Declaring>>>,
}

impl Sealed {
    /// No act sealed yet.
    #[must_use]
    pub fn new() -> Self {
        Self { held: Arc::new(std::sync::Mutex::new(std::collections::BTreeMap::new())) }
    }

    /// The project `project` applies `command`, its act declaring `version`; the act is sealed and kept.
    ///
    /// # Errors
    /// The act's refusal, or the seal's.
    pub async fn declared<B: unit::shelf::Body>(&self, walls: &Walls, project: &Writer, command: impl Into<Command>, version: &unit::shelf::Version<B>, what: &str) -> Result<(), Failure> {
        let done = applied(project.apply(command.into()).await, what)?;
        self.sealed(walls, project, done.transaction(), version).await
    }

    /// The act of the project's transaction `declared`, which declared `version`, is sealed and kept.
    ///
    /// # Errors
    /// The seal's refusal.
    pub async fn sealed<B: unit::shelf::Body>(&self, walls: &Walls, project: &Writer, declared: Uuid, version: &unit::shelf::Version<B>) -> Result<(), Failure> {
        let sealed = support::declared_by(walls, project, declared, &sealer_of(project.wall())).await?;
        let _replaced = self.held.lock()?.insert((version.name().to_owned(), version.version()), sealed);
        Ok(())
    }

    /// The sealed act that declared `version`.
    ///
    /// # Errors
    /// When the project declared no such version.
    pub fn of<B: unit::shelf::Body>(&self, version: &unit::shelf::Version<B>) -> Result<engine::kind_rules::declaring::Declaring, Failure> {
        self.held.lock()?.get(&(version.name().to_owned(), version.version())).cloned().ok_or_else(|| Failure::missing("sealed act that declares this version", &(version.name(), version.version())))
    }
}

impl Default for Sealed {
    fn default() -> Self {
        Self::new()
    }
}
