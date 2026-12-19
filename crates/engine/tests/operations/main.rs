//! An act that calls a developer's operation kind (docs/design.md 4.1, 4.2 and 4.5), each check named by its bar. One test binary; it holds a `common` and `split` copied from the act tests, pruned to what it uses.
//! Every check runs against a Postgres 17.11 that `DATABASE_URL` names; each makes a database of its own on it.

mod common;

mod kind;
