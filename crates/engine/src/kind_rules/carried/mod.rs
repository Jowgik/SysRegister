//! A kind version carried by an act, so that it is sealed with the act (probe, question 2 of the founder's ruling of 2026-11-18:
//! "a project holds a developer's kinds once; each wall takes a kind version by its own move act in its own sealed record").
//! Two acts carry one: the project's act that declares the version, and a wall's act that moves to it. Both state the same six
//! facts of their action, under the six attributes below, so the version's bytes are rows of the sealed action facts table and
//! no table of the engine's own holds them. The act is the operation Declare (design.md 4.7: "Changing a declaration is itself
//! an act."), which `Content::called` reads from the first of the six.
//!
//! The six attributes are the engine's own: fixed ids a wall declares once (`Carried::declarations`), as it declares the
//! attributes its units state their pins by.
//!
//! A rollback is the same two acts (design.md 4.7: "a rollback declares the earlier version's body as the next version and moves the walls
//! to it"), each stating too the number of the version it restores (`Restores`); the declaration carries the sealed act that declared that
//! version first, so the wall verifies from it alone that the body is the one it names (`Carried::redeclares`).
//!
//! This file is the index: each duty stands in a file of its own. `version_of` is named here and offered to no one, so that the one
//! read of a version before its declarations are asked stays private to this module.

pub mod act;
pub mod attributes;
mod built_in;
mod declaration;
mod facts;
mod making;
mod marked;
mod moved_trigger;
mod read;
pub mod restored;
pub mod source;
mod stated;
mod stored;
mod tracing;
pub mod version;

pub use act::Act;
pub use attributes::Carrying;
pub use restored::Restored;
pub use source::{Restores, Source};
pub use version::Carried;

use stated::{restores_of, version_of};
pub(in crate::kind_rules) use stated::{given, keyed};
