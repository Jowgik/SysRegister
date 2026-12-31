//! The end of a program's runtime (`serve::runtime`; the outage of 2026-12-29): what the work gave comes back at once while a worker is
//! held by a task that never yields, where the drop of a runtime waits for that worker for ever. Tests use no assert macro (clippy.toml):
//! each returns `Result<(), Failure>`.

use serve::runtime::run_to_end;
use serve::runtime::{Flavour, run_to_end_on};
use std::io::{Error, ErrorKind};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;
use support::failure::{Failure, same};

/// The most the end of the work may take to come back.
const TOLD: Duration = Duration::from_secs(10);

/// A thread stack a program names for itself.
const OWN_STACK: usize = 4_194_304;

/// How the work ends.
#[derive(Clone, Debug)]
enum Work {
    Gives(u64),
    Refuses(ErrorKind),
    Panics,
}

/// How a program's thread ended.
#[derive(Debug, PartialEq, Eq)]
enum End {
    Gave(u64),
    Refused(ErrorKind),
    Panicked,
}

/// The end of a program whose work ends as `work` says once a worker of its runtime is held by a task that never yields. It must come
/// within `TOLD`; the worker is freed only after it is heard or given up.
fn ended(stack: Option<usize>, work: Work) -> Result<End, Failure> {
    let (held, freed) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
    let (told, heard) = mpsc::channel();
    let freeing = Arc::clone(&freed);
    let program = std::thread::spawn(move || {
        let running = std::thread::spawn(move || {
            run_to_end(
                stack,
                async move {
                    let holding = Arc::clone(&held);
                    let _spinning = tokio::spawn(async move {
                        holding.store(true, Ordering::Release);
                        while !freeing.load(Ordering::Acquire) {
                            std::hint::spin_loop();
                        }
                    });
                    while !held.load(Ordering::Acquire) {
                        tokio::task::yield_now().await;
                    }
                    match work {
                        Work::Gives(value) => Ok(value),
                        Work::Refuses(kind) => Err(Error::from(kind)),
                        Work::Panics => std::panic::resume_unwind(Box::new("the work panicked")),
                    }
                },
                |unmade| unmade,
            )
        });
        told.send(match running.join() {
            Ok(Ok(value)) => End::Gave(value),
            Ok(Err(refused)) => End::Refused(refused.kind()),
            Err(_panicked) => End::Panicked,
        })
    });
    let end = heard.recv_timeout(TOLD);
    freed.store(true, Ordering::Release);
    match program.join() {
        Ok(Ok(())) => {}
        Ok(Err(unheard)) => return Err(Failure::unequal("the program's end", "heard", &unheard)),
        Err(_panicked) => return Err(Failure::unequal("the program's thread", "ended", "panicked")),
    }
    end.map_err(|silent| Failure::unequal("the program's end while a worker is held", "told", &silent))
}

/// The value and the refusal of the work each come back while a worker is held, on the runtime's own stack and on one the program names.
#[test]
fn correct_a_worker_that_never_yields_does_not_keep_the_end_of_the_work() -> Result<(), Failure> {
    for stack in [None, Some(OWN_STACK)] {
        same("the value of the work", &ended(stack, Work::Gives(7))?, &End::Gave(7))?;
        same("the refusal of the work", &ended(stack, Work::Refuses(ErrorKind::TimedOut))?, &End::Refused(ErrorKind::TimedOut))?;
    }
    Ok(())
}

/// A panic of the work goes on to its program at once too: the runtime it leaves behind is not waited for either.
#[test]
fn correct_a_worker_that_never_yields_does_not_keep_a_panic_of_the_work() -> Result<(), Failure> {
    same("the panic of the work", &ended(None, Work::Panics)?, &End::Panicked)
}

/// The end of a worker thread whose work ends as `work` says on a current-thread runtime, once a blocking call of that runtime is held: a
/// dropped runtime waits for the call too. It must come within `TOLD`; the call is freed, by the drop of `free`, only after it is heard or
/// given up.
fn ended_on_one_thread(work: Work) -> Result<End, Failure> {
    let (free, freed) = mpsc::channel::<()>();
    let (told, heard) = mpsc::channel();
    let running = std::thread::spawn(move || {
        // Dropped as this thread ends, by its return or its panic, which tells the end.
        let _told = told;
        let work = async move {
            let (holding, held) = tokio::sync::oneshot::channel();
            let _blocking = tokio::task::spawn_blocking(move || (holding.send(()), freed.recv()));
            held.await.map_err(|_unheld| Error::from(ErrorKind::BrokenPipe))?;
            match work {
                Work::Gives(value) => Ok(value),
                Work::Refuses(kind) => Err(Error::from(kind)),
                Work::Panics => std::panic::resume_unwind(Box::new("the work panicked")),
            }
        };
        run_to_end_on(&Flavour::CurrentThread, work, |unmade| unmade)
    });
    let end: Result<(), mpsc::RecvTimeoutError> = heard.recv_timeout(TOLD);
    drop(free);
    let ended = match running.join() {
        Ok(Ok(value)) => End::Gave(value),
        Ok(Err(refused)) => End::Refused(refused.kind()),
        Err(_panicked) => End::Panicked,
    };
    match end {
        Err(mpsc::RecvTimeoutError::Disconnected) => Ok(ended),
        kept => Err(Failure::unequal("the thread's end while a blocking call is held", "told", &kept)),
    }
}

/// The value, the refusal and the panic of the work on a current-thread runtime each come back while a blocking call is held.
#[test]
fn correct_a_blocking_call_that_never_returns_does_not_keep_the_end_of_a_current_thread_runtime() -> Result<(), Failure> {
    same("the value of the work", &ended_on_one_thread(Work::Gives(7))?, &End::Gave(7))?;
    same("the refusal of the work", &ended_on_one_thread(Work::Refuses(ErrorKind::TimedOut))?, &End::Refused(ErrorKind::TimedOut))?;
    same("the panic of the work", &ended_on_one_thread(Work::Panics)?, &End::Panicked)
}
