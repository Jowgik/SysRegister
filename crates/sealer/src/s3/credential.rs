//! The head store's credential.

use super::credential_lines::CredentialLines;
use super::settings::Setting;
use super::unconfigured::Unconfigured;
use aws_credential_types::Credentials;
use aws_credential_types::provider::error::CredentialsError;
use aws_credential_types::provider::future::ProvideCredentials as CredentialFuture;
use aws_credential_types::provider::{self, ProvideCredentials};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use zeroize::Zeroizing;

/// The head store's credential, read from the file `HEAD_STORE_CREDENTIAL_FILE` names. Neither the process's environment nor
/// the SDK's default chain supplies a key, so a profile, a web identity or the container's metadata reaches no store. `Debug`
/// names none of its bytes, and its key and its session are wiped when it is dropped.
pub struct HeadCredential {
    pub(super) access: Zeroizing<String>,
    pub(super) secret: Zeroizing<String>,
    pub(super) session: Option<Zeroizing<String>>,
    pub(super) region: String,
    pub(super) endpoint: Option<String>,
    pub(super) expiration: Option<i64>,
    path: PathBuf,
}

impl std::fmt::Debug for HeadCredential {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("HeadCredential(redacted)")
    }
}

impl HeadCredential {
    /// The credential the file at `path` names: `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` and `AWS_REGION` required,
    /// `AWS_SESSION_TOKEN`, `AWS_ENDPOINT_URL` and `AWS_CREDENTIAL_EXPIRATION` optional, each name at most once, its value not empty
    /// and its text to the line's end.
    ///
    /// # Errors
    /// `Unreadable` when the file cannot be read; `CredentialFileMalformed` for a line that is no `name=value`
    /// under these names, a name given twice or a value that is empty; `CredentialExpirationNotANumber` for an expiration that
    /// is not a whole number; `AccessKeyId`, `SecretAccessKey` or `Region` for a required name it lacks.
    pub fn read(path: &Path) -> Result<Self, Unconfigured> {
        let text = Zeroizing::new(std::fs::read_to_string(path).map_err(|why| Unconfigured::Unreadable(Setting::CredentialFile, why.kind()))?);
        Self::parse(&text, path)
    }

    fn parse(text: &str, path: &Path) -> Result<Self, Unconfigured> {
        let lines = CredentialLines::parse(text)?;
        Ok(Self {
            access: lines.access.ok_or(Unconfigured::AccessKeyId)?,
            secret: lines.secret.ok_or(Unconfigured::SecretAccessKey)?,
            region: lines.region.ok_or(Unconfigured::Region)?,
            session: lines.session,
            endpoint: lines.endpoint,
            expiration: lines.expiration,
            path: path.to_path_buf(),
        })
    }

    /// The access key id the file names.
    #[must_use]
    pub fn access_key_id(&self) -> &str {
        &self.access
    }

    /// The secret the file names.
    #[must_use]
    pub fn secret_access_key(&self) -> &str {
        &self.secret
    }

    /// The region the key is used in.
    #[must_use]
    pub fn region(&self) -> &str {
        &self.region
    }
}

impl ProvideCredentials for HeadCredential {
    fn provide_credentials<'a>(&'a self) -> CredentialFuture<'a>
    where
        Self: 'a,
    {
        CredentialFuture::ready(self.read_now())
    }
}

impl HeadCredential {
    fn read_now(&self) -> provider::Result {
        let credential = HeadCredential::read(&self.path)
            .map_err(|unconfigured| CredentialsError::provider_error(std::io::Error::other(format!("{unconfigured:?}"))))?;
        let expiration = match credential.expiration {
            Some(seconds) => {
                let seconds = u64::try_from(seconds)
                    .map_err(|_negative| CredentialsError::provider_error(std::io::Error::other("credential expiration is before 1970")))?;
                let at = UNIX_EPOCH
                    .checked_add(Duration::from_secs(seconds))
                    .ok_or_else(|| CredentialsError::provider_error(std::io::Error::other("credential expiration is beyond a system time")))?;
                if at <= SystemTime::now() {
                    return Err(CredentialsError::provider_error(std::io::Error::other("head store session has expired")));
                }
                Some(at)
            }
            None => None,
        };
        // The SDK's own `Credentials` wipes the copies it is given when it is dropped.
        Ok(Credentials::new(credential.access.as_str(), credential.secret.as_str(), credential.session.as_deref().cloned(), expiration, "head-store"))
    }
}
