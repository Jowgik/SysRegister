//! The one source of the table list and of its create steps: each table's row type carries a `crate::schema!` marker with its
//! ident, number, name, doc and, when a schema step makes the table, that step, and this module reads every marker under `src`
//! into the `tables!` block in `table.rs` and the create-step block in `crates/engine/src/schema.rs`. Adding a table adds one
//! marker line to the table's own module and edits no list; a table whose create step is not a `Table` of `table.rs` (the
//! seal's blocks, held as `Unsealed`) carries a `crate::step!` marker instead, the step part without the table part.
//!
//! The blocks stay in committed source, so the compile proof's scanner reads them as it reads any `tables!` list. `render` and
//! `render_steps` write the blocks from the markers (the `tables` and `steps` binaries), and the `table_list` and
//! `schema_creates` tests fail when a committed block and the markers differ.

mod collecting;
mod committed;
pub mod create;
mod escaping;
pub mod marker;
mod parsing;
pub mod refused;
mod steps_block;
pub mod table;
mod tables_block;

pub use committed::{BEGIN, END, STEPS_BEGIN, STEPS_END, committed, committed_steps};
pub use create::Create;
pub use marker::{Kind, Marker};
pub use refused::Refused;
pub use steps_block::render_steps;
pub use table::Table;
pub use tables_block::render;

use std::path::PathBuf;

/// Rewrite the create-step block in `../engine/src/schema.rs` from the markers.
///
/// # Errors
/// `File` when the file cannot be read or written; `LineMissing` when it holds no block; the refusals of `render_steps`.
pub fn write_steps() -> Result<(), Refused> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../engine/src/schema.rs");
    let text = std::fs::read_to_string(path).map_err(|why| Refused::File(PathBuf::from(path), why))?;
    let (before, rest) = text.split_once(STEPS_BEGIN).ok_or(Refused::LineMissing(STEPS_BEGIN))?;
    let (_old, after) = rest.split_once(STEPS_END).ok_or(Refused::LineMissing(STEPS_END))?;
    let block = render_steps()?;
    let fixed = format!("{before}{STEPS_BEGIN}\n{block}{STEPS_END}{after}");
    std::fs::write(path, fixed).map_err(|why| Refused::File(PathBuf::from(path), why))
}

/// Rewrite the `tables!` block in `src/table.rs` from each table's marker.
///
/// # Errors
/// `File` when the file cannot be read or written; `LineMissing` when it holds no block; the refusals of `render`.
pub fn write_tables() -> Result<(), Refused> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/table.rs");
    let text = std::fs::read_to_string(path).map_err(|why| Refused::File(PathBuf::from(path), why))?;
    let (before, rest) = text.split_once(BEGIN).ok_or(Refused::LineMissing(BEGIN))?;
    let (_old, after) = rest.split_once(END).ok_or(Refused::LineMissing(END))?;
    let block = render()?;
    let fixed = format!("{before}{BEGIN}\n{block}{END}{after}");
    std::fs::write(path, fixed).map_err(|why| Refused::File(PathBuf::from(path), why))
}
