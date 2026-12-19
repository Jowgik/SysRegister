//! The table list: the committed `tables!` block in `crates/store/src/table.rs` is what the markers under `src` make, every
//! table once, in ascending order of name, and its number reads back to the same table. Tests use no assert macro (clippy.toml):
//! each returns `Result<(), String>`.

use std::collections::BTreeSet;
use std::fs;
use store::table::Table;
use store::table_source;

/// The schema's 28 tables, the count and the order the seal's blocks table and every migration step are built from.
#[test]
fn correct_the_table_list_is_the_markers_in_name_order() -> Result<(), String> {
    let source = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/table.rs")).map_err(|why| format!("reading table.rs: {why}"))?;
    let committed = table_source::committed(&source)?;
    let rendered = table_source::render()?;
    if committed != rendered {
        return Err(String::from("the tables! block is not what the markers make: run cargo run -p store --bin tables"));
    }
    let names: Vec<&str> = Table::each().map(Table::name).collect();
    if names.len() != 28 {
        return Err(format!("the table count is {} and not 28", names.len()));
    }
    let mut ascending = names.clone();
    ascending.sort_unstable();
    if names != ascending {
        return Err(format!("the tables are not in ascending order of name: {names:?}"));
    }
    let mut seen = BTreeSet::new();
    for table in Table::each() {
        if !seen.insert(table.clone().name()) {
            return Err(format!("two tables share the name {}", table.name()));
        }
        if Table::from_number(table.number()).map_err(|why| format!("{why:?}"))? != table {
            return Err(format!("the number {} does not read back as {}", table.number(), table.name()));
        }
    }
    Ok(())
}
