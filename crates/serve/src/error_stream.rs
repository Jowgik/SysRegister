//! The operator's lines on the error stream, and a program stopped once the stream takes no more of them.

use std::fmt::Arguments;
use std::future::{Future, poll_fn};
use std::io::{ErrorKind, Write as _};
use std::pin::pin;
use std::sync::OnceLock;
use std::task::Poll;
use tokio::sync::Notify;

/// What the system said of the first line the error stream did not take, kept for the program's own loop to stop with
/// (`while_written`).
static LOST: OnceLock<ErrorKind> = OnceLock::new();

/// Wakes the program's loop when `LOST` is kept.
static REFUSED: Notify = Notify::const_new();

/// `line` written on the error stream, with its end of line. The work that names it goes on; a line the stream did not take stops the
/// program that runs under `while_written`, which gives the failure back as its own.
pub fn named(line: Arguments<'_>) {
    if let Err(failed) = writeln!(std::io::stderr().lock(), "{line}") {
        let _first = LOST.get_or_init(|| failed.kind());
        REFUSED.notify_one();
    }
}

/// `work` run to its end, or until a line named on the error stream was not taken.
///
/// # Errors
/// The refusal of `work`; `lost` of what the system said when the stream did not take a line and `work` did not refuse.
pub async fn while_written<T, E>(work: impl Future<Output = Result<T, E>>, lost: fn(ErrorKind) -> E) -> Result<T, E> {
    let mut work = pin!(work);
    let mut refused = pin!(REFUSED.notified());
    poll_fn(|context| {
        let done = work.as_mut().poll(context)?;
        // `LOST` is kept before the wake is sent, so whichever of the two is seen first, the failure is read here.
        let woken = refused.as_mut().poll(context);
        match (LOST.get(), done, woken) {
            (Some(kind), Poll::Ready(_) | Poll::Pending, Poll::Ready(()) | Poll::Pending) => Poll::Ready(Err(lost(*kind))),
            (None, Poll::Ready(value), Poll::Ready(()) | Poll::Pending) => Poll::Ready(Ok(value)),
            (None, Poll::Pending, Poll::Ready(()) | Poll::Pending) => Poll::Pending,
        }
    })
    .await
}
