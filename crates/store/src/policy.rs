//! The wall a database transaction serves (design.md E6: "a fixed set of statement shapes written once in the store, Postgres row-level
//! security under the walls among them"; founder, 2026-12-17: "ok. store can hold. we don't handout rls commands. dev declare it though
//! the kinds"): a setting of that transaction alone, and the one home of its name, its value and the statement that begins a
//! transaction held to its wall.
//!
//! PostgreSQL 17, 9.28.1 (`set_config`): "If is_local is true, the new value will only apply during the current transaction." A two-part
//! name is a custom option, accepted "for any two-part parameter name" (19.16), so no extension is needed.

//!
//! The policies that hold each table's rows to that wall are here too (`secured`). A table's owner is held to them only when they are
//! forced (PostgreSQL 17, 5.9, `FORCE ROW LEVEL SECURITY`), and a product's login owns its tables, so they are forced.

use crate::stored::shared;
use base::id::Uuid;

/// What a statement sent with no wall set reads of a table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reads {
    /// Nothing: a statement reads and writes the rows of its transaction's wall alone.
    OfTheWall,
    /// Every row, while a write is held to the wall as every table's is: the list of the walls a record founded, which holds two ids, a
    /// wall's and its founding act's, and nothing else.
    WithNoWall,
}

/// The statements that hold the rows of `table` to the wall of the transaction, forced on the table's owner. With no wall set the
/// setting is absent or empty, which equals no wall, so nothing is read and a write is refused (42501). The table's name is one the
/// schema's own steps state, quoted here, so no outside text enters one.
#[must_use]
pub fn secured(table: &str, reads: &Reads) -> String {
    let quoted = format!("\"{}\"", table.replace('"', "\"\""));
    let wall = format!("\"{}\" = decode(current_setting('{SETTING}', true), 'hex')", shared::WALL);
    let held = format!(
        "ALTER TABLE {quoted} ENABLE ROW LEVEL SECURITY; ALTER TABLE {quoted} FORCE ROW LEVEL SECURITY; CREATE POLICY of_the_wall ON {quoted} USING ({wall}) WITH CHECK ({wall})"
    );
    match reads {
        Reads::OfTheWall => held,
        Reads::WithNoWall => format!("{held}; CREATE POLICY listed ON {quoted} FOR SELECT USING (true)"),
    }
}

/// The setting that names the wall a database transaction serves: its one home.
pub const SETTING: &str = "jowgik.wall";

/// What a database transaction sees of the commits made while it runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sees {
    /// None of them: every select reads one snapshot, so a read of several tables never sees one table after a commit and another
    /// before it.
    Snapshot,
    /// Each from its own commit on, Postgres's default: the transaction of a batch, which only inserts.
    Commits,
}

impl Sees {
    /// The statement's own words for beginning such a transaction.
    const fn begins(&self) -> &'static str {
        match self {
            Self::Snapshot => "BEGIN ISOLATION LEVEL REPEATABLE READ",
            Self::Commits => "BEGIN",
        }
    }
}

/// The wall as the setting holds it: the hexadecimal digits of its 16 bytes, the bytes the wall columns hold.
#[must_use]
pub fn value(wall: Uuid) -> String {
    wall.simple().to_string()
}

/// The one statement that begins a database transaction held to `wall`: the transaction begun and its setting made together, in one
/// round trip, so none is begun without its wall. Its names are this file's own and its value is an id's digits, so no outside text
/// enters it.
#[must_use]
pub fn held_to(sees: &Sees, wall: Uuid) -> String {
    format!("{}; SELECT set_config('{SETTING}', '{}', true)", sees.begins(), value(wall))
}

/// The statement that reads the setting back where it is sent: the wall of the transaction, and outside one no wall, which PostgreSQL 17
/// (9.28.1, `current_setting` with `missing_ok`) reads as absent on a connection that never held one, and as no text on one that did.
#[must_use]
pub fn serving() -> String {
    format!("SELECT current_setting('{SETTING}', true)")
}
