//! The failure every test returns, held to what a reader needs of it: the line that made it, the refusal's own code, the library's error
//! kept whole, and one line of report for each value. A failure that lost one of these would still fail its test and say less.

use base::refusal::Refusal;
use std::error::Error as _;
use std::io::ErrorKind;
use std::path::Path;
use support::failure::{Failure, none, same};

fn refused() -> Result<(), Failure> {
    Err(Refusal::CodeUnknown)?
}

#[test]
fn a_refusal_passed_up_keeps_its_code_and_the_line_that_passed_it() -> Result<(), Failure> {
    match refused() {
        Err(Failure::Refused { at, code, refusal }) => {
            same("the file of the line", at.file(), file!())?;
            same("the line of the ? in `refused`", &at.line(), &11)?;
            same("the refusal's own code", code, Refusal::CodeUnknown.code())?;
            same("the refusal", &format!("{refusal:?}"), &format!("{:?}", Refusal::CodeUnknown))
        }
        other => Err(Failure::missing("refusal", &other)),
    }
}

#[test]
fn a_failure_of_the_system_is_kept_whole_with_its_path() -> Result<(), Failure> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("no-such-file");
    match std::fs::read(&path).map_err(|source| Failure::file(&path, source)) {
        Err(failure @ Failure::File { .. }) => {
            let kind = failure.source().and_then(|source| source.downcast_ref::<std::io::Error>()).map(std::io::Error::kind);
            same("the system's own error", &kind, &Some(ErrorKind::NotFound))
        }
        other => Err(Failure::missing("failure of the file", &other)),
    }
}

#[test]
fn a_report_names_each_value_on_a_line_of_its_own() -> Result<(), Failure> {
    none::<i64>("nothing", &[])?;
    match none("numbers", &[1, 2]) {
        Err(failure) => {
            let report = format!("{failure:?}");
            let (_what, values) = report.split_once('\n').ok_or_else(|| Failure::missing("second line", &report))?;
            same("the lines after the first", values, "1\n2")
        }
        Ok(()) => Err(Failure::missing("failure of two values found", &[1, 2])),
    }
}
