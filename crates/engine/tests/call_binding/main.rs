//! The call, bound (docs/design.md 4.1: "An operation has typed parameters, a required grant, and an expansion into operations of the
//! level below"; 4.2: "the wall writer expands the operation to its primitives from the declaration version it holds, so the change
//! set is the operation's own expansion and the entry level and grant are checked against it. One operation at any level is one act").
//! Each step of an expansion names, for each part it needs, where the part comes from: a parameter of the operation, a unit an earlier
//! step makes, or the declaration. The writer builds the change set of a call from its arguments and the held kind's steps alone, and
//! a caller hands in no change set for a call. Each check is named by its bar (docs/design/core-rules.md). Bar 12 (compatibility) is
//! N/A before a first release; bar 13 (mutant) and bar 15 (privacy) are out by the founder's word ("keep mutation nd privacy").
//! No assert macro (clippy.toml): each check returns `Result<(), Failure>`.

mod bars;
mod common;
mod programs;
mod replay;
mod scene;
mod unit_param;
