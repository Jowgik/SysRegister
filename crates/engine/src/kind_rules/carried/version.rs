//! Is a kind version as an act carries it.

use crate::kind_rules::carried::act::Act;
use crate::kind_rules::carried::source::Source;
use crate::kind_rules::declaring::Declaring;
use crate::kind_rules::kinds::Held;
use base::id::Uuid;

/// A kind version as an act carries it: whole, with the project that declared it, and with every attribute it names declared (JG056).
/// Its fields are private and its only makers are its doors: `declared` and `moved`, which take the fact declarations that stand for
/// the version's attributes, and `read`, which reads the version an action states and asks the wall's declarations for them. A
/// version that names an attribute no declaration stands for is no `Carried`, so `judge::carry` puts no kind in force past a
/// version that skipped the check, and a program that builds one field by field does not compile
/// (tests/compile-proof/programs/engine/a-carried-version-is-not-built-field-by-field.rs).
///
/// The version is held parsed by its class (`Held`), so its name, version, class and body have one owner.
///
/// What the type holds is that the declarations handed to the door named every attribute. That they are the ones the wall stores,
/// made by an act other than this one and not ended since, is not a type: `read` asks the wall's standing declarations at the act
/// (`Memory::terms`), the one place a standing declaration is known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Carried {
    pub(super) source: Source,
    /// The declaring act a move carries, the project's act that declared the version, or a rollback's declaration, the project's act that
    /// declared the version restored; none for the project's declaration of a new version.
    pub(super) declaring: Option<Declaring>,
    pub(super) project: Uuid,
    pub(super) held: Held,
}

impl Carried {
    /// Which act carries it.
    #[must_use]
    pub const fn act(&self) -> Act {
        self.source.act()
    }

    /// The project that declared the version.
    #[must_use]
    pub const fn project(&self) -> Uuid {
        self.project
    }

    /// Whether this is a wall's move to a version it declared as its own project, which carries no other wall's declaring act.
    /// The judge holds it to the wall being the project it names (`judge::carry`).
    #[must_use]
    pub const fn own(&self) -> bool {
        matches!(self.source, Source::MovedOwn)
    }
}
