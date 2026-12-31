//! Typed head-store settings read once from the environment.

use super::connect::retention_of;
use super::unconfigured::Unconfigured;
use std::env::VarError;
use std::num::NonZeroU32;
use std::path::PathBuf;
use std::time::Duration;

/// A head-store setting, each by its one environment name, which is what `Debug` shows.
#[derive(Clone, PartialEq, Eq)]
pub enum Setting {
    /// `HEAD_STORE_BUCKET`: the heads' bucket.
    Bucket,
    /// `HEAD_STORE_RETENTION_DAYS`: days each head is kept.
    RetentionDays,
    /// `HEAD_STORE_CREDENTIAL_FILE`: the session credential file.
    CredentialFile,
    /// `HEAD_STORE_CA_FILE`: an optional CA PEM file.
    CaFile,
    /// `HEAD_STORE_SEALER_KEY_FILE`: the reader's sealer public key file.
    SealerKeyFile,
}

impl Setting {
    /// The variable's one name.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Bucket => "HEAD_STORE_BUCKET",
            Self::RetentionDays => "HEAD_STORE_RETENTION_DAYS",
            Self::CredentialFile => "HEAD_STORE_CREDENTIAL_FILE",
            Self::CaFile => "HEAD_STORE_CA_FILE",
            Self::SealerKeyFile => "HEAD_STORE_SEALER_KEY_FILE",
        }
    }

    fn text(&self) -> Result<String, Unconfigured> {
        let value = std::env::var(self.name()).map_err(|why| Unconfigured::Unset(self.clone(), why))?;
        if value.is_empty() { Err(Unconfigured::Empty(self.clone())) } else { Ok(value) }
    }

    fn path(&self) -> Result<PathBuf, Unconfigured> {
        match std::env::var_os(self.name()) {
            Some(value) if value.is_empty() => Err(Unconfigured::Empty(self.clone())),
            Some(value) => Ok(PathBuf::from(value)),
            None => Err(Unconfigured::Unset(self.clone(), VarError::NotPresent)),
        }
    }
}

impl std::fmt::Debug for Setting {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// The store's parsed settings: bucket, retention and credential file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeadStoreSettings {
    bucket: String,
    retention: Duration,
    credential_file: PathBuf,
}

impl HeadStoreSettings {
    /// Parse the store settings once.
    ///
    /// # Errors
    /// `Unset`, `Empty` or `NotANumber` naming the setting; a retention of no days keeps no head and is `NotANumber`;
    /// `Unconfigured::Refused` as `retention_of`.
    pub fn from_environment() -> Result<Self, Unconfigured> {
        let bucket = Setting::Bucket.text()?;
        let days: NonZeroU32 = Setting::RetentionDays.text()?.parse().map_err(|why| Unconfigured::NotANumber(Setting::RetentionDays, why))?;
        let retention = retention_of(days.get()).map_err(Unconfigured::Refused)?;
        let credential_file = Setting::CredentialFile.path()?;
        Ok(Self { bucket, retention, credential_file })
    }

    /// The heads' bucket.
    #[must_use]
    pub fn bucket(&self) -> &str {
        &self.bucket
    }

    /// How long each head is kept.
    #[must_use]
    pub const fn retention(&self) -> Duration {
        self.retention
    }

    /// The session credential file path.
    #[must_use]
    pub fn credential_file(&self) -> &PathBuf {
        &self.credential_file
    }
}

/// The optional CA PEM path named by `HEAD_STORE_CA_FILE`.
/// # Errors
/// An unreadable file is the trust reader's to refuse; a missing variable is no CA file.
#[must_use]
pub fn ca_file() -> Option<PathBuf> {
    std::env::var_os(Setting::CaFile.name()).map(PathBuf::from)
}

/// The sealer public key file named by `HEAD_STORE_SEALER_KEY_FILE`.
/// # Errors
/// `Unset` or `Empty` naming the setting.
pub fn sealer_key_file() -> Result<PathBuf, Unconfigured> {
    Setting::SealerKeyFile.path()
}
