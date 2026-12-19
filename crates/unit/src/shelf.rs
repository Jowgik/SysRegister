//! The versions of the kinds of one wall, whatever the class of the kind (founder, 2026-11-17: "bulid the kinds first."). A
//! kind is its class's body under a name and a version. A body is made only by its own class and read back only by it
//! (`Body`); a wall holds one version in force per kind name (`Shelf`), each version numbered from 1 by `record::version`,
//! the one home of a version count, as the one in force plus one and never chosen by a caller. A kind version is declared by
//! an act (the engine's `kinds` module writes its class, name, version and body as the facts of a unit) and is read back
//! from the facts of that act alone (`Shelf::restored`), so the kind in force is what its history rebuilds.

pub mod body;
mod ceilings;
pub mod class;
mod declaring;
pub mod in_force;
mod realizing;
mod restoring;
pub mod startable;
pub mod stored;
pub mod version;
mod version_bytes;

pub use body::Body;
pub use class::Class;
pub use in_force::Shelf;
pub use startable::Startable;
pub use stored::Stored;
pub use version::Version;
