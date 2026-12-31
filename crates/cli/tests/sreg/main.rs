//! The `sreg` binary (ADR 0021) against a console and a front the test scripts, over real HTTP on this machine: what each verb asks, what
//! it keeps, what it prints and how it is refused. The front a deploy really moves is `tests/sreg_front.rs`'s. Tests use no assert macro
//! (clippy.toml): each returns `Result<(), Failure>`.
//!
//! Bars not held here, each with its reason: the console's own routes for projects and keys, which jowgik-console does not hold yet, so
//! the script stands for the shape `crates/cli/src/console/mod.rs` states; mutant, no mutant run covers this crate yet; load and speed,
//! the command makes one call at a time.

mod addresses;
mod deploys;
mod orders;
mod scripted;
mod signs_in;
