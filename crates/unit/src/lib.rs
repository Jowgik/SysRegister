//! The unit level (founder, 2026-11-17, on one crate per level starting with `unit` above the atoms and below the store: "yes.
//! crates. that also matches rust."). A kind is a generic description, and a unit is an atom realized with its kind's
//! properties (founder, 2026-11-16: "kinds are generic description. unit is a realized atom with kinds properties. a unit can
//! have it's own extension/ mod of kinds."). A kind is at every level above the atoms and at none of theirs ("kind is for all
//! layers except atoms."; "atoms are immutable."), so this crate names the atom crates and no atom crate names it. A unit is
//! made only by its kind version (`shelf::Version::realize`, the one door): no unit stands without the kind it was realized with.

pub mod access;
pub mod agent;
pub mod links;
pub mod membership;
pub mod mods;
pub mod operations;
pub mod records;
pub mod refusal;
pub mod rules;
pub mod shelf;
pub mod transactions;
pub mod triggers;
pub mod unique;

/// A kind named at one of its versions: its one home is the record atom's, where a unit's start holds it in what the unit is
/// realized under (`record::start::Under`).
pub use record::start::Pinned;

/// A unit: the atom `A` as its own crate made it, realized with the properties of its kind: the kind's name and the version of
/// the kind it was realized under. Made only by `shelf::Version::realize`, its fields private, so no unit is built without its kind
/// (tests/compile-proof/programs/unit/unit-without-its-kind.rs).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit<A> {
    atom: A,
    kind: Pinned,
}

impl<A> Unit<A> {
    /// The atom, as its own crate made it.
    #[must_use]
    pub const fn atom(&self) -> &A {
        &self.atom
    }

    /// The name of the unit's kind.
    #[must_use]
    pub fn kind(&self) -> &str {
        self.kind.name()
    }

    /// The version of the kind the unit was realized under.
    #[must_use]
    pub const fn version(&self) -> i64 {
        self.kind.version()
    }
}
