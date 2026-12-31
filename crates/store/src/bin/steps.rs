//! Rewrites the create-step block in `../engine/src/schema.rs` from the markers: `cargo run -p store --bin steps`.

use base::ended::ended;
use std::io::Write;
use std::process::ExitCode;
use store::table_source::{Refused, write_steps};

fn main() -> ExitCode {
    ended(rewritten(), &mut std::io::stderr().lock())
}

/// The block written, and told on stdout.
fn rewritten() -> Result<(), Refused> {
    write_steps()?;
    writeln!(std::io::stdout().lock(), "steps: wrote the create block from the markers").map_err(Refused::Output)
}
