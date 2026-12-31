//! The sealer's binary (design.md E5): a separate process with its own key, which signs every wall's heads and writes them to the head
//! store the front reads. Its settings come from the environment (`serve::sealing::Settings`); it logs no key. See `serve::sealing`.

use base::ended::ended;
use serve::error_stream::while_written;
use serve::runtime::run_to_end;
use serve::sealing::{Halted, Settings, run};
use std::process::ExitCode;

fn main() -> ExitCode {
    ended(sealed(), &mut std::io::stderr().lock())
}

/// The heads signed until the sealer halts, which it does with a cause alone.
fn sealed() -> Result<(), Halted> {
    let settings = Settings::from_environment()?;
    match run_to_end(None, while_written(run(&settings), Halted::ErrorStream), Halted::Runtime)? {}
}
