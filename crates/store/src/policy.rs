//! The wall a database transaction serves (design.md E6: "a fixed set of statement shapes written once in the store, Postgres row-level
//! security under the walls among them"; founder, 2026-12-17: "ok. store can hold. we don't handout rls commands. dev declare it though
//! the kinds"): a setting of that transaction alone, and the one home of its name, its value and the statement that begins a
//! transaction held to its wall.
//!
//! PostgreSQL 17, 9.28.1 (`set_config`): "If `is_local` is true, the new value will only apply during the current transaction." A two-part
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

/// The fixed statements of the protected tables' roles (design.md E6; `crate::authority`): the store's one place for their text, as
/// `secured` and `held_to` are for the row security. Every name in a statement is built from a product's id, a table of the protected
/// set or a closed word; the verification queries carry their closed names in the text and no outside value.
#[must_use]
pub fn authority(statement: &crate::authority::Statement) -> String {
    use crate::authority::Statement;
    match statement {
        Statement::CreateRole { product, role } => {
            format!("CREATE ROLE {} WITH NOLOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE", quoted_identifier(&role.name(*product)))
        }
        Statement::DropRole { product, role } => format!("DROP ROLE {}", quoted_identifier(&role.name(*product))),
        Statement::RevokeTable { table, product, role } => {
            format!("REVOKE ALL ON TABLE {} FROM {}", quoted_identifier(table), quoted_identifier(&role.name(*product)))
        }
        Statement::GrantRead { table, product, role } => {
            format!("GRANT SELECT ON TABLE {} TO {}", quoted_identifier(table), quoted_identifier(&role.name(*product)))
        }
        Statement::RevokeDefault { product, role } => format!(
            "ALTER DEFAULT PRIVILEGES FOR ROLE {} IN SCHEMA public REVOKE ALL ON TABLES FROM {}",
            quoted_identifier(&crate::authority::owner(*product)),
            quoted_identifier(&role.name(*product))
        ),
        Statement::GrantReadDefault { product, role } => format!(
            "ALTER DEFAULT PRIVILEGES FOR ROLE {} IN SCHEMA public GRANT SELECT ON TABLES TO {}",
            quoted_identifier(&crate::authority::owner(*product)),
            quoted_identifier(&role.name(*product))
        ),
        Statement::PublicTables => String::from("SELECT tablename FROM pg_tables WHERE schemaname = 'public' ORDER BY tablename"),
        Statement::RoleExists { product, role } => format!(
            "SELECT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = '{}')",
            quoted_literal(&role.name(*product))
        ),
        Statement::RoleHolds { product, role, table, privilege } => {
            format!(
                "SELECT has_table_privilege('{}', '{}', '{}')",
                quoted_literal(&role.name(*product)),
                quoted_literal(table),
                privilege.word()
            )
        }
        Statement::OwnerHolds { product, table, privilege } => {
            format!(
                "SELECT has_table_privilege('{}', '{}', '{}')",
                quoted_literal(&crate::authority::owner(*product)),
                quoted_literal(table),
                privilege.word()
            )
        }
        Statement::TableOwner { table } => format!(
            "SELECT pg_get_userbyid(c.relowner) FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace WHERE n.nspname = 'public' AND c.relname = '{}' AND c.relkind = 'r'",
            quoted_literal(table)
        ),
        Statement::DatabaseOwner => String::from("SELECT pg_get_userbyid(datdba) FROM pg_database WHERE datname = current_database()"),
    }
}

/// `name` as a quoted identifier, for the closed names of the protected tables and roles.
fn quoted_identifier(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// `text` as a quoted literal, for the closed names the verification queries read.
fn quoted_literal(text: &str) -> String {
    text.replace('\'', "''")
}
