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
mod steps_block;
pub mod table;
mod tables_block;

pub use committed::{BEGIN, END, STEPS_BEGIN, STEPS_END, committed, committed_steps};
pub use create::Create;
pub use marker::{Kind, Marker};
pub use steps_block::render_steps;
pub use table::Table;
pub use tables_block::render;
