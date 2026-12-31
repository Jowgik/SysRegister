//! How a program ends: the code it leaves the system, and its failure told on the stream it is given.

use std::fmt::{Arguments, Debug};
use std::io::Write;
use std::process::ExitCode;

/// The code of a program that failed and whose stream did not take the failure, which is then known by this code alone.
const UNTOLD: u8 = 2;

/// The code of a program that came to `outcome`: success, or its failure told on `stream` with each cause the failure holds.
pub fn ended<E: Debug>(outcome: Result<(), E>, stream: &mut impl Write) -> ExitCode {
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => failed(format_args!("Error: {failure:?}"), stream),
    }
}

/// The code of a program that failed, `line` told on `stream`: 1 once it is told, and 2 when the stream does not take it.
pub fn failed(line: Arguments<'_>, stream: &mut impl Write) -> ExitCode {
    match writeln!(stream, "{line}") {
        Ok(()) => ExitCode::FAILURE,
        Err(_untaken) => ExitCode::from(UNTOLD),
    }
}
