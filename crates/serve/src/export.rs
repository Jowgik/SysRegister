//! The export of a wall to plain Postgres (way 1; founder, 2026-11-25: "yes. add export to the portal lane.", to "may export to plain
//! Postgres (way 1, each kind a table plus its history table) join the portal lane as the export we owe?"). Nothing of an export is kept:
//! `POST /v1/walls/{wall}/exports` reads the wall's record at its last act and answers the tables a dump through that act holds and the
//! address of the dump; `GET /v1/walls/{wall}/exports/{through}` builds the dump at the moment it is called, from the record through
//! the engine's typed reads (design.md E6: `Walls::select` over a `Read` of one unit's table, never SQL run by the front), and answers
//! it. The front runs no statement of the dump: the dump is text its owner loads into a Postgres of their own.
//!
//! # The format, version 1
//!
//! The dump is the `statements` list of `ExportDumpAnswer`, in order. The file an owner loads is each statement followed by a
//! semicolon and a newline; loaded with `psql --single-transaction --file`, it is one transaction. Every statement is built by
//! sea-query's typed builders (ban 13) and written for Postgres, every value inline as sea-query writes a literal.
//!
//! - `kinds (kind text primary key, table_name text, history_table text)`: one row for each kind with a unit in the dump, its
//!   tables named `kind_<n>` and `kind_<n>_history`, `n` counted from 1 in the order of the kinds' names. A kind's name is any text
//!   of the developer's, so it never names a table.
//! - `facts (table_name text, attribute uuid, name text, primary key (table_name, attribute))`: one row for each column of a fact in
//!   a kind's tables, with the name the wall's declarations state for the attribute, or null when they state none.
//! - `kind_<n> (unit uuid primary key, version bigint, transaction uuid, time bigint, "<attribute>" ...)`: one row for each unit of
//!   the kind, its state at its last version in the dump: the version, the transaction that made it and that transaction's time.
//! - `kind_<n>_history (unit uuid, version bigint, transaction uuid, time bigint, "<attribute>" ..., primary key (unit, version))`:
//!   one row for each version of each unit of the kind, the unit's state at that version.
//!
//! A state is each fact by its last stance in the unit's chain up to that version, as `record::effect::Held` folds it in the order of
//! the version and the line (the order `engine::read::State::rebuilt` reads a chain in): an asserted fact holds its value; a fact
//! never stated or taken back is null. A fact's column is named by its attribute's id. Its type is the Postgres type of its values'
//! one fact type: time, amount and number `bigint` (a time in microseconds since 1970 UTC, an amount in its minor units), yes/no
//! `boolean`, text `text`, bytes `bytea`, decimal `decimal` written from its units and scale. A column whose values are of more
//! than one fact type (a kind whose versions changed the fact's type) is `bytea`, each value the engine's encoding of it
//! (`FactValue::encode`).
//!
//! What a dump holds is what the reader's grant reaches, as every read (design.md 4.5): a unit the grant does not reach and a fact it
//! does not read are not written. A sensitive value is written opened only for the service role, a key of the wall's own (the
//! engine's `Walls::reader`); for every other reader it is the sealed bytes its row holds, a `bytea` column (design.md section 10).
//!
//! A dump is read through one act of the wall's sequence, `through`: every applied act at or before it, none after, so the same
//! address answers the same statements for as long as the wall's record holds, and the tables the export's answer counts are the
//! dump's own.
//!
//! # The format, version 2
//!
//! Asked by the query `format=2`, the dump's address answers format 1's statements and the wall's signed history through the same
//! act; its shape and what it leaves out are documented once, with its type, in `contract::export`.

mod by_unit;
pub mod chain;
mod chain_of;
pub mod column;
mod column_sql;
mod columns;
mod created;
mod export_add;
mod export_dump;
mod exported;
mod history;
mod inserted;
pub mod kind_rows;
mod literal;
mod row;
pub mod sealing;
mod statements;
pub mod stood;
mod table_names;
mod tables;
pub mod through;
pub mod whole;

pub use chain::Chain;
pub use column::Column;
pub use kind_rows::KindRows;
pub use sealing::Sealing;
pub use stood::Stood;
pub use through::Through;
pub use whole::Export;
