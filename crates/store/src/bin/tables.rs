//! Rewrites the `tables!` block in `src/table.rs` from each table's marker: `cargo run -p store --bin tables`.

use base::ended::ended;
use std::io::Write;
use std::process::ExitCode;
use store::table_source::{Refused, write_tables};

fn main() -> ExitCode {
    ended(rewritten(), &mut std::io::stderr().lock())
}

/// The block written, and told on stdout.
fn rewritten() -> Result<(), Refused> {
    write_tables()?;
    writeln!(std::io::stdout().lock(), "tables: wrote the block from the markers").map_err(Refused::Output)
}
