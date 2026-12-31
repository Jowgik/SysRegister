//! The lines of a head-store credential file, read once for the engine that uses the credential and the host that keeps it.

use super::credential_name::CredentialName;
use std::num::ParseIntError;
use zeroize::Zeroizing;

/// What a credential file's lines hold: one `name=value` a line, each name at most once, its value not empty and its text to the line's
/// end. Which names a credential needs is its reader's to say. `Debug` names none of its bytes.
pub struct CredentialLines {
    /// `AWS_ACCESS_KEY_ID`.
    pub(super) access: Option<Zeroizing<String>>,
    /// `AWS_SECRET_ACCESS_KEY`.
    pub(super) secret: Option<Zeroizing<String>>,
    /// `AWS_SESSION_TOKEN`.
    pub(super) session: Option<Zeroizing<String>>,
    /// `AWS_REGION`.
    pub(super) region: Option<String>,
    /// `AWS_ENDPOINT_URL`.
    pub(super) endpoint: Option<String>,
    /// `HEAD_STORE_BUCKET`.
    pub(super) bucket: Option<String>,
    /// `AWS_CREDENTIAL_EXPIRATION`, in Unix seconds.
    pub(super) expiration: Option<i64>,
}

impl std::fmt::Debug for CredentialLines {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("CredentialLines(redacted)")
    }
}

/// Why a credential file's lines were not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineRefused {
    /// A line is no `name=value` under the file's names, or its value is empty.
    Malformed,
    /// A second line gives this name.
    Repeated(CredentialName),
    /// The expiration is not a whole number.
    ExpirationNotANumber(ParseIntError),
}

impl CredentialLines {
    /// The access key id when the file holds one.
    #[must_use]
    pub fn access(&self) -> Option<Zeroizing<String>> { self.access.clone() }

    /// The secret access key when the file holds one.
    #[must_use]
    pub fn secret(&self) -> Option<Zeroizing<String>> { self.secret.clone() }

    /// The session token when the file holds one.
    #[must_use]
    pub fn session(&self) -> Option<Zeroizing<String>> { self.session.clone() }

    /// The region when the file holds one.
    #[must_use]
    pub fn region(&self) -> Option<String> { self.region.clone() }

    /// The endpoint when the file holds one.
    #[must_use]
    pub fn endpoint(&self) -> Option<String> { self.endpoint.clone() }

    /// The bucket when the file holds one.
    #[must_use]
    pub fn bucket(&self) -> Option<String> { self.bucket.clone() }

    /// The expiration in Unix seconds when the file holds one.
    #[must_use]
    pub const fn expiration(&self) -> Option<i64> { self.expiration }

    /// The lines of `text`.
    ///
    /// # Errors
    /// The `LineRefused` of the first line that is not read.
    pub fn parse(text: &str) -> Result<Self, LineRefused> {
        let mut lines = Self { access: None, secret: None, session: None, region: None, endpoint: None, bucket: None, expiration: None };
        for line in text.lines() {
            let (name, value) = line.split_once('=').ok_or(LineRefused::Malformed)?;
            if value.is_empty() {
                return Err(LineRefused::Malformed);
            }
            let name = CredentialName::named(name).ok_or(LineRefused::Malformed)?;
            let repeated = match name {
                CredentialName::AccessKeyId => lines.access.replace(Zeroizing::new(value.to_owned())).is_some(),
                CredentialName::SecretAccessKey => lines.secret.replace(Zeroizing::new(value.to_owned())).is_some(),
                CredentialName::SessionToken => lines.session.replace(Zeroizing::new(value.to_owned())).is_some(),
                CredentialName::Region => lines.region.replace(value.to_owned()).is_some(),
                CredentialName::Endpoint => lines.endpoint.replace(value.to_owned()).is_some(),
                CredentialName::Bucket => lines.bucket.replace(value.to_owned()).is_some(),
                CredentialName::Expiration => lines.expiration.replace(value.parse().map_err(LineRefused::ExpirationNotANumber)?).is_some(),
            };
            if repeated {
                return Err(LineRefused::Repeated(name));
            }
        }
        Ok(lines)
    }
}
