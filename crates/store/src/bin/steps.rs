//! Rewrites the create-step block in `../engine/src/schema.rs` from the markers: `cargo run -p store --bin steps`.
//! The creates come from each table's marker; the block the markers make is what the `schema_creates` test checks.

use std::fs;
use store::table_source::{STEPS_BEGIN, STEPS_END, render_steps};

fn main() -> Result<(), String> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../engine/src/schema.rs");
    let text = fs::read_to_string(path).map_err(|why| format!("reading {path}: {why}"))?;
    let (before, rest) = text.split_once(STEPS_BEGIN).ok_or_else(|| format!("{path}: no {STEPS_BEGIN} line"))?;
    let (_old, after) = rest.split_once(STEPS_END).ok_or_else(|| format!("{path}: no {STEPS_END} line"))?;
    let block = render_steps()?;
    let fixed = format!("{before}{STEPS_BEGIN}\n{block}{STEPS_END}{after}");
    fs::write(path, fixed).map_err(|why| format!("writing {path}: {why}"))?;
    println!("steps: wrote the create block from the markers");
    Ok(())
}
