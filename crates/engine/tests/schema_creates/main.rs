//! The creates of the schema come from the store's table markers: the block between the generated markers in
//! `crates/engine/src/schema.rs` is exactly what `store::table_source::render_steps` makes. A marker added, removed or changed
//! without re-rendering is refused here, so the table set and its create steps cannot drift (defects.md row 69). Tests use no
//! assert macro (clippy.toml): each returns `Result<(), Failure>`.

use std::fs;
use std::path::Path;
use store::table_source::{committed_steps, render_steps};
use support::failure::Failure;

#[test]
fn the_committed_create_block_is_the_one_the_markers_render() -> Result<(), Failure> {
    let schema = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/schema.rs");
    let source = fs::read_to_string(&schema).map_err(|failed| Failure::file(&schema, failed))?;
    let committed = committed_steps(&source).map_err(|refused| Failure::unequal("the create steps committed in schema.rs", &"a block between its markers", &refused))?;
    let rendered = render_steps().map_err(|refused| Failure::unequal("the create steps the markers make", &"rendered", &refused))?;
    if committed != rendered {
        return Err(Failure::unequal("the create steps, what the markers make: run cargo run -p store --bin steps", &rendered, &committed));
    }
    Ok(())
}
