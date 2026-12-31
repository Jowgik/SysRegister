//! The developer layer over real HTTP, past the deploy (ADR 0005 section 5; founder, 2026-11-27: "put an agent and build it. portal will
//! need it."): a product made through the platform routes has its live and sandbox walls founded under its project, so a deploy of a
//! definitions file moves them; units are started, changed, listed and read by kind and fact names. Tests use no assert macro
//! (clippy.toml): each returns `Result<(), Failure>`.

mod harness;
mod named;
mod product;
mod speed;
