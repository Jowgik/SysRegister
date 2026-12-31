//! The runtime every program and every worker thread of the engine runs its work on, from its start to its end: the one place a runtime is
//! made.

use std::future::Future;
use std::io::Error;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use tokio::runtime::Builder;

/// The threads a runtime runs its work on.
#[derive(Debug, PartialEq, Eq)]
pub enum Flavour {
    /// Threads of its own beside the caller's.
    MultiThread {
        /// The bytes of each thread's stack; `None` for the runtime's own size.
        stack: Option<usize>,
    },
    /// The caller's thread alone, for the work of one worker thread or of an operator's one-time program.
    CurrentThread,
}

/// `work` run to its end as a program's own, on a runtime of many threads, each with a stack of `stack` bytes, or the runtime's own size
/// when the program names none. It ends as `run_to_end_on` says.
///
/// # Errors
/// As `run_to_end_on`.
pub fn run_to_end<T, E>(stack: Option<usize>, work: impl Future<Output = Result<T, E>>, unmade: fn(Error) -> E) -> Result<T, E> {
    run_to_end_on(&Flavour::MultiThread { stack }, work, unmade)
}

/// `work` run to its end on a runtime of its own, of the flavour the caller names. The runtime is then told to end and is not waited for,
/// whether `work` gave its result or panicked: a dropped runtime waits for every worker and every blocking call, so one held by a task that
/// never yields would keep the program from its exit for ever, and systemd, which restarts it on its exit alone, would leave it as it stood
/// (the outage of 2026-12-29). A program exits at once; what its tasks still did ends with the process. The caller is a thread that runs no
/// runtime: tokio refuses, by a panic, to block a thread that already runs one.
///
/// # Errors
/// `unmade` of what the system said when the runtime cannot be made; the refusal of `work`.
pub fn run_to_end_on<T, E>(flavour: &Flavour, work: impl Future<Output = Result<T, E>>, unmade: fn(Error) -> E) -> Result<T, E> {
    let mut making = match flavour {
        Flavour::MultiThread { stack: None } => Builder::new_multi_thread(),
        Flavour::MultiThread { stack: Some(bytes) } => {
            let mut making = Builder::new_multi_thread();
            let _sized = making.thread_stack_size(*bytes);
            making
        }
        Flavour::CurrentThread => Builder::new_current_thread(),
    };
    let runtime = making.enable_all().build().map_err(unmade)?;
    // Nothing of `work` is read after a panic, which goes on as it came once the runtime is told to end.
    let ended = catch_unwind(AssertUnwindSafe(|| runtime.block_on(work)));
    runtime.shutdown_background();
    match ended {
        Ok(done) => done,
        Err(panicked) => resume_unwind(panicked),
    }
}
