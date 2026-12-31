//! The `sreg` binary (ADR 0021): arguments in, what a person is to do on stderr, one JSON value on stdout. A failure exits nonzero with
//! `{"code", "message"}` on stderr. A key's secret is printed once, in the answer of the verb that made it.

use std::process::ExitCode;

/// The command run and its answer written.
fn main() -> ExitCode {
    // The first argument is the program's own path, taken and not read, as the `jowgik` binary takes it.
    let mut args = std::env::args();
    let _program = args.next();
    let given: Vec<String> = args.collect();
    cli::end(cli::sreg(&given, &mut std::io::stdin().lock(), &mut std::io::stderr()))
}
