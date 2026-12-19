//! The front's binary: builds the runtime the server process runs on and calls the process entry in this crate's library
//! (`front::run`), which reads its settings, resumes against its head store, opens its two databases, prints the address it listens
//! on, and serves every connection through the engine's one listen owner (`serve::listen`).

use serve::Stopped;

fn main() -> Result<(), Stopped> {
    let runtime = tokio::runtime::Builder::new_multi_thread().thread_stack_size(32 * 1024 * 1024).enable_all().build().map_err(Stopped::Runtime)?;
    runtime.block_on(front::run())
}
