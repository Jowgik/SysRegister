//! The head store's credential.

use super::unconfigured::Unconfigured;
use std::path::Path;

/// The head store's credential, read from the file `HEAD_STORE_CREDENTIAL_FILE` names. Neither the process's environment nor
/// the SDK's default chain supplies a key, so a profile, a web identity or the container's metadata reaches no store. `Debug`
/// names none of its bytes.
pub struct HeadCredential {
    pub(super) access: String,
    pub(super) secret: String,
    pub(super) session: Option<String>,
    pub(super) region: String,
    pub(super) endpoint: Option<String>,
}

impl std::fmt::Debug for HeadCredential {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("HeadCredential(redacted)")
    }
}

impl HeadCredential {
    /// The credential the file at `path` names: `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` and `AWS_REGION` required,
    /// `AWS_SESSION_TOKEN` and `AWS_ENDPOINT_URL` optional, each name at most once, its value not empty and its text to the
    /// line's end.
    ///
    /// # Errors
    /// `CredentialFileUnreadable` when the file cannot be read; `CredentialFileMalformed` for a line that is no `name=value`
    /// under these names, a name given twice or a value that is empty; `AccessKeyId`, `SecretAccessKey` or `Region` for a
    /// required name it lacks.
    pub fn read(path: &Path) -> Result<Self, Unconfigured> {
        let text = std::fs::read_to_string(path).map_err(|_unreadable| Unconfigured::CredentialFileUnreadable)?;
        Self::parse(&text)
    }

    fn parse(text: &str) -> Result<Self, Unconfigured> {
        let mut access = None;
        let mut secret = None;
        let mut region = None;
        let mut session = None;
        let mut endpoint = None;
        for line in text.lines() {
            let (name, value) = line.split_once('=').ok_or(Unconfigured::CredentialFileMalformed)?;
            if value.is_empty() {
                return Err(Unconfigured::CredentialFileMalformed);
            }
            let place = if name == "AWS_ACCESS_KEY_ID" {
                &mut access
            } else if name == "AWS_SECRET_ACCESS_KEY" {
                &mut secret
            } else if name == "AWS_REGION" {
                &mut region
            } else if name == "AWS_SESSION_TOKEN" {
                &mut session
            } else if name == "AWS_ENDPOINT_URL" {
                &mut endpoint
            } else {
                return Err(Unconfigured::CredentialFileMalformed);
            };
            if place.replace(value.to_owned()).is_some() {
                return Err(Unconfigured::CredentialFileMalformed);
            }
        }
        Ok(Self {
            access: access.ok_or(Unconfigured::AccessKeyId)?,
            secret: secret.ok_or(Unconfigured::SecretAccessKey)?,
            region: region.ok_or(Unconfigured::Region)?,
            session,
            endpoint,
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
