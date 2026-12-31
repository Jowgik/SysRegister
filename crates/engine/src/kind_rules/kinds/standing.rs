//! Says whether the latest version of a name may start units.

use unit::shelf::Class;

/// Whether the latest version of a name may start units.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    /// A project's declaring act carried it and is not yet written: the act may start units under it.
    Declaring,
    /// A project declared it and no wall moved to it: a definition, no unit starts under it.
    Defined,
    /// A wall moved to it: its units start and change under it.
    Moved,
    /// A project declared an Agent kind: an agent is no business data (founder, 2026-12-07: "how agent is a business data?"), so its
    /// units start and change under it in the project wall too, whether or not a wall moved to it.
    Agent,
}

impl Standing {
    /// The standing of a version a project declares, by the class of its kind: the one place the classes are told apart, matched whole.
    pub(super) const fn declared(class: &Class) -> Self {
        match class {
            Class::Agent => Self::Agent,
            Class::Entity | Class::Membership | Class::Operation | Class::Transaction | Class::Trigger => Self::Declaring,
        }
    }
}
