//! The `jowgik` binary: arguments in, a body on stdin for `sign-platform`, one JSON value on stdout. A failure exits nonzero with
//! `{"code", "message"}` on stderr; no secret is ever printed.

use serde_json::json;
use std::process::ExitCode;

fn main() -> ExitCode {
    // The first argument is the program's own path, taken and not read; the command's arguments are the ones after it, and a
    // program started with no path has none after it either.
    let mut args = std::env::args();
    let _program = args.next();
    let given: Vec<String> = args.collect();
    match cli::run(&given, std::io::stdin().lock()) {
        Ok(answer) => {
            println!("{answer}");
            ExitCode::SUCCESS
        }
        Err(failure) => {
            eprintln!("{}", json!({"code": failure.code(), "message": failure.message()}));
            ExitCode::FAILURE
        }
    }
}
