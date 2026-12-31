//! The front's binary: calls the process entry in this crate's library (`front::run`) on the engine's one runtime (`serve::runtime`), its
//! threads with the front's own stack. The entry reads its settings, resumes against its head store, opens its two databases, prints the
//! address it listens on, and serves every connection through the engine's one listen owner (`serve::listen`).

use base::ended::ended;
use serve::runtime::run_to_end;
use serve::{FRONT_STACK, Stopped};
use std::process::ExitCode;

fn main() -> ExitCode {
    ended(served(), &mut std::io::stderr().lock())
}

/// The front run until it stops.
fn served() -> Result<(), Stopped> {
    run_to_end(Some(FRONT_STACK), front::run(), Stopped::Runtime)
}
