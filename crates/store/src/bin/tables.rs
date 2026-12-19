//! Rewrites the `tables!` block in `src/table.rs` from each table's marker: `cargo run -p store --bin tables`.
//! A table is added by writing its marker beside its row type; this writes the block the macro reads.

use std::fs;
use store::table_source::{BEGIN, END, render};

fn main() -> Result<(), String> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/table.rs");
    let text = fs::read_to_string(path).map_err(|why| format!("reading {path}: {why}"))?;
    let (before, rest) = text.split_once(BEGIN).ok_or_else(|| format!("{path}: no {BEGIN} line"))?;
    let (_old, after) = rest.split_once(END).ok_or_else(|| format!("{path}: no {END} line"))?;
    let block = render()?;
    let fixed = format!("{before}{BEGIN}\n{block}{END}{after}");
    fs::write(path, fixed).map_err(|why| format!("writing {path}: {why}"))?;
    println!("tables: wrote the block from the markers");
    Ok(())
}
