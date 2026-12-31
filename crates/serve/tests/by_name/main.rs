//! The developer layer by name (ADR 0005 section 5; founder, 2026-11-27: "put an agent and build it. portal will need it."): the
//! definitions file read into the engine's kind bodies and fact declarations, the one naming of facts, the deploy and the reads and
//! writes by kind and fact names. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

mod definitions;
mod deploy;
mod harness;
mod names;
mod refusal;
