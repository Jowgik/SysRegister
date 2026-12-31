//! The checks of an outcome by its exact variant, and the runtime every test runs its future on.

use engine::cause::Cause;
use engine::outcome::{Applied, Outcome, Refused};
use engine::refusal::Refusal;
use std::future::Future;
use support::failure::Failure;

/// Run a test's future on a runtime of its own.
///
/// # Errors
/// The runtime could not be built, or the future's own error.
pub fn run<T>(future: impl Future<Output = Result<T, Failure>>) -> Result<T, Failure> {
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(4).enable_all().build()?;
    runtime.block_on(future)
}

/// The outcome must be an applied command, and the caller keeps nothing of it.
///
/// # Errors
/// Any other outcome, within `what`.
#[track_caller]
pub fn ok(got: Result<Outcome, Refusal>, what: &str) -> Result<(), Failure> {
    applied(got, what).map(|_done| ())
}

/// The outcome must be a recorded refusal with exactly `cause`: recorded in full, or, when the agent's last act was refused by the
/// same operation and cause, by its repeat row (Decided 2026-11-14b, A and B). The caller keeps nothing of it.
///
/// # Errors
/// Any other outcome, or another cause, within `what`.
#[track_caller]
pub fn denied(got: Result<Outcome, Refusal>, cause: &Cause, what: &str) -> Result<(), Failure> {
    match got {
        Ok(Outcome::Repeated(done)) if done.cause() == *cause => Ok(()),
        other => refused(other, cause, what).map(|_done| ()),
    }
}

/// The outcome must be an applied command.
///
/// # Errors
/// Any other outcome, within `what`.
#[track_caller]
pub fn applied(got: Result<Outcome, Refusal>, what: &str) -> Result<Applied, Failure> {
    match got {
        Ok(Outcome::Applied(done)) => Ok(done),
        other => Err(Failure::unequal("the outcome", "Applied", &other).within(what)),
    }
}

/// The outcome must be a recorded refusal with exactly `cause`.
///
/// # Errors
/// Any other outcome, or another cause, within `what`.
#[track_caller]
pub fn refused(got: Result<Outcome, Refusal>, cause: &Cause, what: &str) -> Result<Refused, Failure> {
    match got {
        Ok(Outcome::Refused(done)) if done.cause() == *cause => Ok(done),
        other => Err(Failure::unrefused(cause, &other).within(what)),
    }
}

/// What came of an act, as a check prints it beside what it wants.
#[must_use]
pub fn said(got: &Result<Outcome, Refusal>) -> String {
    match got {
        Ok(Outcome::Applied(_)) => String::from("applied"),
        Ok(Outcome::Refused(done)) => format!("refused, {:?} {}", done.cause(), done.cause().code()),
        Ok(Outcome::Repeated(done)) => format!("refused as a repeat, {:?}", done.cause()),
        Ok(Outcome::Unproven(refusal)) => format!("unproven, {refusal:?}"),
        Err(refusal) => format!("error, {refusal:?}"),
    }
}

/// The outcome, which the check keeps to print, must be an applied command.
///
/// # Errors
/// Any other outcome, within `what`.
#[track_caller]
pub fn was_applied(got: &Result<Outcome, Refusal>, what: &str) -> Result<(), Failure> {
    match got {
        Ok(Outcome::Applied(_)) => Ok(()),
        other => Err(Failure::unequal("the outcome", "Applied", other).within(what)),
    }
}

/// Whether the outcome is an applied command.
#[must_use]
pub const fn is_applied(got: &Result<Outcome, Refusal>) -> bool {
    matches!(got, Ok(Outcome::Applied(_)))
}

/// Whether the outcome is a recorded refusal with exactly `want`: in full, or by its repeat row (Decided 2026-11-14b, A and B).
#[must_use]
pub fn refused_by(got: &Result<Outcome, Refusal>, want: &Cause) -> bool {
    matches!(got, Ok(Outcome::Refused(done)) if done.cause() == *want) || matches!(got, Ok(Outcome::Repeated(done)) if done.cause() == *want)
}
