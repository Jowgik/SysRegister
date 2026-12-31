//! The engine (founder-rulings.md#no-sql-and-strict-code, founder-rulings.md#transaction): the one crate that reaches the
//! database. It executes only what the units build with sea-query, an insert or a select, so no path of it updates or
//! deletes a row (core-rules.md, bar 1). One writer per wall (founder-rulings.md#transaction, "2. W1") applies each
//! command in one database transaction, in arrival order, and the caller gets a typed outcome. Every failure of the
//! database is a typed refusal with its own code (`JG6xx`). No SQL is written by hand: the schema, every insert and every
//! select come from the units' typed builders. The one exception is the four statements of a product's login (`logins`, ADR 0002).

pub mod acts;
pub mod app_refusal;
pub mod attempts;
pub mod bind;
pub mod body;
pub mod cause;
pub mod command;
pub mod declaration;
pub mod declared;
pub mod effect;
pub mod founded;
pub mod grant;
pub mod halt;
pub mod key_meta;
pub mod keyed;
pub mod keys;
pub mod kept;
pub mod kind_rules;
pub mod kinds;
pub mod logins;
pub mod measure;
pub mod memory;
pub mod memberships;
pub mod migrate;
pub mod opening;
pub mod operation;
pub mod origins;
pub mod outcome;
pub mod paged;
pub mod plan;
pub mod pool;
pub mod read;
pub mod recorded;
pub mod refusal;
pub mod refusal_history;
pub mod refusal_units;
pub mod repeat;
pub mod schema;
pub mod sealing;
pub mod seeds;
pub mod sheet;
pub mod store;
pub mod timed;
#[cfg(test)]
mod unit_failure;
pub mod wall_path;
pub mod walls;
pub mod words;
pub mod writer;
