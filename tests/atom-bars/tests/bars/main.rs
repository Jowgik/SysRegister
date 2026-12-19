//! The fourteen bars on each of the five atoms (docs/design/core-rules.md): the checks the crates' own bars leave
//! out, each named by its bar and run through the engine's public typed path against a Postgres 17.11 that `DATABASE_URL`
//! names; each makes a database of its own on it.

mod audited;
mod common;
mod connected;
mod deterministic;
mod enforced;
mod facts;
mod immutable;
mod properties;
