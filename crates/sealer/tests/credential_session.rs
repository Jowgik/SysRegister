//! A session credential file's expiration line and the file-backed credential provider. Tests use no assert macro (clippy.toml):
//! each returns `Result<(), Failure>`.

use base::id;
use sealer::s3::{HeadCredential, Unconfigured};
use std::fmt::Debug;
use std::path::PathBuf;
use support::failure::Failure;

#[track_caller]
fn same<T: Debug + PartialEq + ?Sized>(what: &'static str, got: &T, want: &T) -> Result<(), Failure> {
    if got == want { Ok(()) } else { Err(Failure::unequal(what, want, got)) }
}

struct File {
    path: PathBuf,
}

impl File {
    fn new(text: &str) -> Result<Self, Failure> {
        let path = std::env::temp_dir().join(format!("sreg-sealer-session-{}", id::issue()));
        std::fs::write(&path, text).map_err(|failed| Failure::file(&path, failed))?;
        Ok(Self { path })
    }
}

impl Drop for File {
    fn drop(&mut self) {
        let _removed = std::fs::remove_file(&self.path);
    }
}

#[test]
fn corrected_a_session_file_reads_its_expiration_and_rejects_a_non_number() -> Result<(), Failure> {
    let good = File::new(
        "AWS_ACCESS_KEY_ID=ASIAEXAMPLE\nAWS_SECRET_ACCESS_KEY=secret\nAWS_SESSION_TOKEN=token\nAWS_REGION=ap-northeast-2\nAWS_CREDENTIAL_EXPIRATION=1800000000\n",
    )?;
    let credential = HeadCredential::read(&good.path).map_err(|refusal| Failure::missing("credential in the file", &refusal))?;
    same("the access key", credential.access_key_id(), "ASIAEXAMPLE")?;
    same("the region", credential.region(), "ap-northeast-2")?;
    let bad = File::new(
        "AWS_ACCESS_KEY_ID=ASIAEXAMPLE\nAWS_SECRET_ACCESS_KEY=secret\nAWS_SESSION_TOKEN=token\nAWS_REGION=ap-northeast-2\nAWS_CREDENTIAL_EXPIRATION=soon\n",
    )?;
    match HeadCredential::read(&bad.path) {
        Err(Unconfigured::CredentialFileMalformed) => Ok(()),
        other => Err(Failure::unequal("the refusal of an expiration that is no number", &Unconfigured::CredentialFileMalformed, &other)),
    }
}

#[test]
fn private_the_file_provider_debug_names_no_path_bytes() -> Result<(), Failure> {
    let file = File::new("AWS_ACCESS_KEY_ID=ASIAEXAMPLE\nAWS_SECRET_ACCESS_KEY=secret\nAWS_REGION=ap-northeast-2\n")?;
    let credential = HeadCredential::read(&file.path).map_err(|refusal| Failure::missing("credential in the file", &refusal))?;
    let debug = format!("{credential:?}");
    same("debug hides the path", &debug.contains("sreg-sealer-session"), &false)?;
    same("debug is redacted", &debug.contains("redacted"), &true)
}
