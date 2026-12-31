//! The table list: the committed `tables!` block in `crates/store/src/table.rs` is what the markers under `src` make, every
//! table once, in ascending order of name, and its number reads back to the same table. Tests use no assert macro (clippy.toml):
//! each returns `Result<(), Failure>`.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use store::table::Table;
use store::table_source;
use support::failure::Failure;

/// The schema's 28 tables, the count and the order the seal's blocks table and every migration step are built from.
#[test]
fn correct_the_table_list_is_the_markers_in_name_order() -> Result<(), Failure> {
    let path = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src/table.rs"));
    let source = fs::read_to_string(path).map_err(|unread| Failure::file(path, unread))?;
    let committed = table_source::committed(&source).map_err(|refused| Failure::missing("committed block", &refused))?;
    let rendered = table_source::render().map_err(|refused| Failure::missing("block of the markers", &refused))?;
    if committed != rendered {
        return Err(Failure::unequal("the tables! block, which cargo run -p store --bin tables writes from the markers", &rendered, &committed));
    }
    let names: Vec<&str> = Table::each().map(Table::name).collect();
    if names.len() != 28 {
        return Err(Failure::unequal("the count of tables", &28, &names.len()));
    }
    let mut ascending = names.clone();
    ascending.sort_unstable();
    if names != ascending {
        return Err(Failure::unequal("the tables in ascending order of name", &ascending, &names));
    }
    let mut seen = BTreeSet::new();
    for table in Table::each() {
        if !seen.insert(table.clone().name()) {
            return Err(Failure::missing("name of its own", &table));
        }
        let read = Table::from_number(table.number())?;
        if read != table {
            return Err(Failure::unequal("the table read back from its number", &table, &read));
        }
    }
    Ok(())
}
