//! G15, a stale write refused (docs/design.md section 2: "an act names what it reads and writes"), each check named by its bar. One test
//! binary with a `common` copied from the operations tests. Every check runs against a Postgres 17.11 that `DATABASE_URL` names;
//! each makes a database of its own on it.

mod common;

mod stale;
mod scope;
mod programs;
