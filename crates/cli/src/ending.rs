//! How a run of either binary ends: its answer on stdout, or its failure on stderr.

use crate::Failure;
use base::ended::{ended, failed};
use serde_json::{Value, json};
use std::fmt::Display;
use std::io::Write as _;
use std::process::ExitCode;

/// The outcome told: the answer as one JSON value on stdout, or `{"code", "message"}` on stderr with an exit that is not 0. An answer
/// stdout does not take is the program's own failure, with the write's cause; a failure stderr does not take is told by the exit code
/// alone (`base::ended`).
#[must_use]
pub fn end(outcome: Result<Value, Failure>) -> ExitCode {
    match outcome {
        Ok(answer) => ended(written(&answer), &mut std::io::stderr().lock()),
        Err(failure) => failed(format_args!("{}", json!({"code": failure.code(), "message": failure.message()})), &mut std::io::stderr().lock()),
    }
}

/// `answer` on stdout, with its end of line.
fn written(answer: &impl Display) -> Result<(), std::io::Error> {
    let mut out = std::io::stdout().lock();
    writeln!(out, "{answer}")?;
    out.flush()
}
