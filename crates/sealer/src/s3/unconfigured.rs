//! What the environment lacks.

use super::credential_lines::LineRefused;
use super::settings::Setting;
use seal::refusal::Refusal;
use std::env::VarError;
use std::io::ErrorKind;
use std::num::ParseIntError;

/// What the environment lacks. A setting shows as its variable's name, so the message of a stop names what to set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unconfigured {
    /// A setting is not set, or not text.
    Unset(Setting, VarError),
    /// A setting is set to nothing.
    Empty(Setting),
    /// A setting is not a whole number of one or more.
    NotANumber(Setting, ParseIntError),
    /// A setting's file cannot be read.
    Unreadable(Setting, ErrorKind),
    /// A setting's file holds no key.
    NotAKey(Setting, Refusal),
    /// The credential file is no `name=value` a line under the names the host program writes, or names one twice.
    CredentialFileMalformed,
    /// The credential file's `AWS_CREDENTIAL_EXPIRATION` is not a whole number.
    CredentialExpirationNotANumber(ParseIntError),
    /// The credential file names no `AWS_ACCESS_KEY_ID`.
    AccessKeyId,
    /// The credential file names no `AWS_SECRET_ACCESS_KEY`.
    SecretAccessKey,
    /// The credential file names no `AWS_REGION`.
    Region,
    /// The environment is whole and the store refused to connect, with its own refusal.
    Refused(Refusal),
}

impl From<LineRefused> for Unconfigured {
    fn from(refused: LineRefused) -> Self {
        match refused {
            LineRefused::Malformed | LineRefused::Repeated(_) => Self::CredentialFileMalformed,
            LineRefused::ExpirationNotANumber(error) => Self::CredentialExpirationNotANumber(error),
        }
    }
}
