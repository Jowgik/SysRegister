//! The sealer's binary (design.md E5): a separate process with its own key, which signs every wall's heads and writes them to the head
//! store the front reads. Its settings come from the environment (`serve::sealing::Settings`); it logs no key. See `serve::sealing`.

use serve::sealing::{Halted, Settings, run};

fn main() -> Result<(), Halted> {
    let settings = Settings::from_environment()?;
    let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build().map_err(Halted::Runtime)?;
    match runtime.block_on(run(&settings))? {}
}
