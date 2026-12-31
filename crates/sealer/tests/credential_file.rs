//! The head store's credential file (defect 73): one `name=value` a line under the five names the host program writes and the
//! sealer reads. The mode and the owner are the host program's to set, so they are no part of this check. No store is reached
//! and no environment is read; each check returns `Result<(), Failure>` (clippy.toml holds no assert).

use base::id;
use sealer::s3::{HeadCredential, Unconfigured};
use std::fmt::Debug;
use std::path::PathBuf;
use support::failure::Failure;

/// The whole file: the three required names and both optional ones, the secret carrying `=` so its line is split at its first.
const WHOLE: &str = "AWS_ACCESS_KEY_ID=AKIAEXAMPLE\nAWS_SECRET_ACCESS_KEY=se/cret+with=equals\nAWS_REGION=ap-northeast-2\nAWS_SESSION_TOKEN=token\nAWS_ENDPOINT_URL=https://store.invalid:9000\n";

fn path() -> PathBuf {
    std::env::temp_dir().join(format!("jowgik-credential-{}.txt", id::issue()))
}

fn file(text: &str) -> Result<PathBuf, Failure> {
    let path = path();
    std::fs::write(&path, text).map_err(|failed| Failure::file(&path, failed))?;
    Ok(path)
}

#[track_caller]
fn same<T: Debug + PartialEq + ?Sized>(what: &'static str, got: &T, want: &T) -> Result<(), Failure> {
    if got == want { Ok(()) } else { Err(Failure::unequal(what, want, got)) }
}

fn refused(text: &str) -> Result<Unconfigured, Failure> {
    let path = file(text)?;
    match HeadCredential::read(&path) {
        Ok(_read) => Err(Failure::missing("refusal of a file it must refuse", text)),
        Err(refusal) => Ok(refusal),
    }
}

#[test]
fn correct_a_whole_file_is_read_with_its_values() -> Result<(), Failure> {
    let path = file(WHOLE)?;
    let credential = HeadCredential::read(&path).map_err(|refusal| Failure::missing("credential in the file", &refusal))?;
    same("the access key id", credential.access_key_id(), "AKIAEXAMPLE")?;
    same("the secret", credential.secret_access_key(), "se/cret+with=equals")?;
    same("the region", credential.region(), "ap-northeast-2")
}

#[test]
fn correct_a_file_without_its_optional_names_is_read() -> Result<(), Failure> {
    let path = file("AWS_ACCESS_KEY_ID=k\nAWS_SECRET_ACCESS_KEY=s\nAWS_REGION=r\n")?;
    let credential = HeadCredential::read(&path).map_err(|refusal| Failure::missing("credential in the file", &refusal))?;
    same("the region", credential.region(), "r")
}

#[test]
fn refused_a_file_without_a_required_name() -> Result<(), Failure> {
    same("no region", &refused("AWS_ACCESS_KEY_ID=k\nAWS_SECRET_ACCESS_KEY=s\n")?, &Unconfigured::Region)?;
    same("no secret", &refused("AWS_ACCESS_KEY_ID=k\nAWS_REGION=r\n")?, &Unconfigured::SecretAccessKey)?;
    same("no id", &refused("AWS_SECRET_ACCESS_KEY=s\nAWS_REGION=r\n")?, &Unconfigured::AccessKeyId)
}

#[test]
fn refused_a_line_that_names_no_known_setting() -> Result<(), Failure> {
    let text = "AWS_ACCESS_KEY_ID=k\nAWS_SECRET_ACCESS_KEY=s\nAWS_REGION=r\nAWS_PROFILE=x\n";
    same("an unknown name", &refused(text)?, &Unconfigured::CredentialFileMalformed)
}

#[test]
fn refused_a_name_given_twice() -> Result<(), Failure> {
    let text = "AWS_ACCESS_KEY_ID=k\nAWS_ACCESS_KEY_ID=k\nAWS_SECRET_ACCESS_KEY=s\nAWS_REGION=r\n";
    same("a repeated name", &refused(text)?, &Unconfigured::CredentialFileMalformed)
}

#[test]
fn refused_a_line_that_is_no_name_and_value() -> Result<(), Failure> {
    let text = "AWS_ACCESS_KEY_ID=k\nAWS_SECRET_ACCESS_KEY=s\nAWS_REGION=r\nnot a line\n";
    same("a line without a value", &refused(text)?, &Unconfigured::CredentialFileMalformed)
}

#[test]
fn refused_a_value_that_is_empty() -> Result<(), Failure> {
    let text = "AWS_ACCESS_KEY_ID=\nAWS_SECRET_ACCESS_KEY=s\nAWS_REGION=r\n";
    same("an empty access key id", &refused(text)?, &Unconfigured::CredentialFileMalformed)
}
