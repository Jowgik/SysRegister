//! The creates of the schema come from the store's table markers: the block between the generated markers in
//! `crates/engine/src/schema.rs` is exactly what `store::table_source::render_steps` makes. A marker added, removed or changed
//! without re-rendering is refused here, so the table set and its create steps cannot drift (defects.md row 69). Tests use no
//! assert macro (clippy.toml): each returns `Result<(), String>`.

use std::fs;
use store::table_source::{committed_steps, render_steps};

#[test]
fn the_committed_create_block_is_the_one_the_markers_render() -> Result<(), String> {
    let source = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/schema.rs")).map_err(|why| format!("reading schema.rs: {why}"))?;
    let committed = committed_steps(&source)?;
    let rendered = render_steps()?;
    if committed != rendered {
        return Err(String::from("the create steps are not what the markers make: run cargo run -p store --bin steps"));
    }
    Ok(())
}
