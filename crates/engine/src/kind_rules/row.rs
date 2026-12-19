//! A kind version a wall carries, as the value the judge and the kinds in memory hold it by (design.md 4.7: "Changing a
//! declaration is itself an act."): the wall, the transaction of the act that carried it, and the kind version itself, parsed once
//! by its class's own body (`Held::stored`), so its name, version and class have one owner, the parsed version. It is no row: no
//! table of the engine holds a kind version (step 51 is retired), and the one made of it is `Carried::row`, read from the six
//! facts of a sealed act.

use crate::kind_rules::carried::Act;
use crate::kind_rules::kinds::{Held, HeldKind};
use base::id::Uuid;
use base::mark::Read;
use std::marker::PhantomData;

/// The project that declared a kind version, as the act that carried it states it: a case of its own, so no Option stands for a
/// version whose project the caller does not name (a test's).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Projected {
    /// The act states no project.
    Unstated,
    /// The project that declared the version.
    By(Uuid),
}

/// Where a kind version came from: the project that declared it and the act that carried it, the project's declaring act or a wall's
/// move. Two origins are equal when they name the same project: the act that carried a version is no part of what the version is, so
/// the project's declaration of a version and a wall's move to it are one version.
#[derive(Debug, Clone, Eq)]
pub struct Origin {
    project: Projected,
    act: Act,
}

impl PartialEq for Origin {
    fn eq(&self, other: &Self) -> bool {
        self.project == other.project
    }
}

/// One kind version carried by the act `tx`, as a read value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaration<M = Read> {
    wall: Uuid,
    tx: Uuid,
    held: Held,
    project: Origin,
    mark: PhantomData<M>,
}

impl Declaration<Read> {
    /// The declaration of `held`, a version its class's own body parsed (`Held::stored`), carried by the act `tx` of `wall`, with no
    /// project named and read as a wall's move, the reading a caller that states no act gets.
    #[must_use]
    pub const fn of(wall: Uuid, tx: Uuid, held: Held) -> Self {
        Self { wall, tx, held, project: Origin { project: Projected::Unstated, act: Act::Moved }, mark: PhantomData }
    }

    /// The declaration declared by `project`, the project the carrying act names.
    #[must_use]
    pub const fn projected(mut self, project: Uuid) -> Self {
        self.project.project = Projected::By(project);
        self
    }

    /// The declaration carried by the act `act`: a project's declaring act or a wall's move.
    #[must_use]
    pub const fn acting(mut self, act: Act) -> Self {
        self.project.act = act;
        self
    }
}

impl<M> Declaration<M> {
    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The transaction of the act that declared the version.
    #[must_use]
    pub const fn tx(&self) -> Uuid {
        self.tx
    }

    /// The kind version, parsed by its class.
    #[must_use]
    pub const fn held(&self) -> &Held {
        &self.held
    }

    /// The project that declared the version, when the carrying act names one.
    #[must_use]
    pub fn project(&self) -> Projected {
        self.project.project.clone()
    }

    /// Which act carried the version: a project's declaring act or a wall's move.
    #[must_use]
    pub fn act(&self) -> Act {
        self.project.act.clone()
    }

    /// The kind's name, as the parsed version holds it.
    #[must_use]
    pub fn name(&self) -> &str {
        self.held.name()
    }

    /// The version this declaration carries, as the parsed version holds it.
    #[must_use]
    pub fn version(&self) -> i64 {
        self.held.version()
    }
}
