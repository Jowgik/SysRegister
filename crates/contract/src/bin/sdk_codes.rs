//! Writes the tables of the TypeScript and Python SDKs and of the console that the engine's types own, run at the repository's root: the
//! refusal codes from the one enum of codes, the definitions file's words from the types that read the file, the writer of a grant's
//! scope from the engine's one layout of a clause, and the console's roles and tags of a key from the engine's listing of each. With
//! `check` it writes nothing and refuses the first committed table that is not the text its types make.

use base::ended::ended;
use contract::{key_words, sdk_codes, sdk_scope, sdk_words};
use std::io::Error;
use std::process::ExitCode;

/// Writes the table at `path`.
fn write(path: &str, made: &str) -> Result<(), Error> {
    std::fs::write(path, made)
}

/// The committed table at `path` is `made`.
fn check(path: &str, made: &str) -> Result<(), Error> {
    if std::fs::read_to_string(path)? == made {
        return Ok(());
    }
    Err(Error::other(format!("{path} is stale: run the program sdk-codes at the repository's root and commit what it writes")))
}

fn main() -> ExitCode {
    ended(made(), &mut std::io::stderr().lock())
}

/// Every table written, or with `check` every committed table compared with what its types make.
fn made() -> Result<(), Error> {
    let act = match std::env::args().nth(1).as_deref() {
        None => write,
        Some("check") => check,
        Some(other) => return Err(Error::other(format!("sdk-codes takes check or nothing, not {other}"))),
    };
    act(sdk_codes::TYPESCRIPT, &sdk_codes::typescript())?;
    act(sdk_codes::PYTHON, &sdk_codes::python())?;
    act(sdk_words::TYPESCRIPT, &sdk_words::typescript()?)?;
    act(sdk_words::PYTHON, &sdk_words::python()?)?;
    act(sdk_scope::TYPESCRIPT, &sdk_scope::typescript()?)?;
    act(sdk_scope::PYTHON, &sdk_scope::python()?)?;
    act(key_words::CONSOLE, &key_words::console())
}
