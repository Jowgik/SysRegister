//! The store above the atoms (founder-rulings.md#what-jowgik-is, 2026-11-13: "kinds, store and engine above them"): every
//! table, every column name, every insert and select the engine runs, built by sea-query, and the row tag of design.md E4.
//! An atom holds no statement and no column: it gives typed accessors and the parse constructors a row is read back by. The
//! engine reads this crate to write each row and to read it back.

pub mod action;
pub mod authority;
pub mod declaration;
pub mod engine_tables;
pub mod grant;
pub mod held;
pub mod keyed;
pub mod kept;
pub mod node;
pub mod policy;
pub mod record;
pub mod request_log;
pub mod stored;
pub mod table;
pub mod table_source;
pub mod tag;
pub mod transaction;
pub mod trigger;
pub mod wall;

/// A table's one declaration, beside the row type that owns it: its ident, its number, its name, its doc and, when a schema
/// step makes the table, that step. `table_source` reads every marker in `src` and writes the `tables!` block and the
/// create-step block, so adding a table adds this line to the table's own module and edits no list. The marker expands to
/// nothing: the enum, its names and its checks come from `tables!` in `table.rs`, and the step's from `steps!` in
/// `crate::engine::schema`.
macro_rules! schema {
    ($marker:ident = $number:literal => $name:literal => $doc:literal) => {};
    ($marker:ident = $number:literal => $name:literal => $doc:literal ; step $case:ident = $step:literal, $kept:ident, $compat:ident, $description:literal, $($builder:tt)*) => {};
}
pub(crate) use schema;

/// A create step whose table is not a `Table` of `table.rs` (the seal's blocks, held as `Unsealed`): the step part of a
/// `crate::schema!` marker without the table part. `table_source` reads every line under `src`, and the marker expands to
/// nothing; the builder names the engine's row type, which this crate does not resolve.
macro_rules! step {
    ($($tokens:tt)*) => {};
}
pub(crate) use step;
