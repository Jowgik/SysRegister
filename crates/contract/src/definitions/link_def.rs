//! The links of the definitions file (ADR 0004; founder-rulings.md#place, 2026-12-01, "yes. put an agent on it", to "may the link be
//! declared on the kind in the definitions file (a field naming its target kind and node kind) ..."; founder-rulings.md#place,
//! 2026-11-11, "relation facts. no such thing in a unit. kinds connect by nodes"): an entity kind writes
//! `"links": [{"field": "vehicle", "kind": "Vehicle", "through": "Deal", "required": true}]`, the field a start of it names a unit
//! for, the kind that unit must be, the node kind that joins the two and whether a start must name one. The kind's body is made by
//! the unit crate's own door (`Entity::linked`), so a link is held to the checks the same link made in Rust is held to.
//!
//! The file holds what the kind unit cannot see across kinds, read once before any kind is compiled: the target is an entity or an
//! agent kind of the file, the node kind is a membership kind of the file that names both the kind and the target among its member
//! kinds, and the field is no fact of the kind, since a start names a fact and a link by one name each.

pub mod holding;
pub mod link_file;
mod linking;

pub(crate) use holding::held;
pub use link_file::LinkFile;
