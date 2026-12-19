//! The record of commands (docs/design.md, section 9; ADR 0004): every command stored whole with the act it made; recovery
//! applies the stored changes and reproduces every hash; the determinism check runs every stored command again at its recorded
//! time and compares the rows and roots with the stored ones, a difference a finding with its act. One test binary with a
//! common of its own. Every check runs against a Postgres 17.11 that `DATABASE_URL` names; each makes a database of its own.

mod common;
mod stored;
