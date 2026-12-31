//! The opening of a store from its settings.

use super::client::https_client;
use super::credential::HeadCredential;
use super::heads::S3Heads;
use super::request_retry::request_retry;
use super::settings::Setting;
use super::trust::Trust;
use super::unconfigured::Unconfigured;
use aws_config::BehaviorVersion;
use aws_config::environment::{EnvironmentVariableCredentialsProvider, EnvironmentVariableRegionProvider};
use aws_sdk_s3::Client;
use ed25519_dalek::VerifyingKey;
use seal::refusal::Refusal;
use std::future::{Ready, ready};
use std::time::Duration;

const SECONDS_A_DAY: u64 = 86_400;

/// How long a head kept `days` days is kept.
///
/// # Errors
/// `CountBeyondRange` when the days do not fit a time span.
pub(super) fn retention_of(days: u32) -> Result<Duration, Refusal> {
    Ok(Duration::from_secs(u64::from(days).checked_mul(SECONDS_A_DAY).ok_or(Refusal::CountBeyondRange)?))
}

impl S3Heads {
    /// A store over `bucket`, which takes only heads signed by `key`, the sealer's public key, each kept `retention_days`
    /// days, trusting `trust`. Endpoint, region and credentials are the environment's: the region and the key come from its
    /// variables alone, so with none set no profile, web identity or instance's metadata supplies one and the first request to
    /// the store fails.
    ///
    /// # Errors
    /// `CountBeyondRange` when the retention does not fit a time span; `PublishUnreachable` when the trust store does not build.
    pub async fn connect(key: VerifyingKey, bucket: String, retention_days: u32, trust: &Trust) -> Result<Self, Refusal> {
        let shared = aws_config::defaults(BehaviorVersion::latest())
            .region(EnvironmentVariableRegionProvider::new())
            .credentials_provider(EnvironmentVariableCredentialsProvider::new())
            .http_client(https_client(trust)?)
            .retry_config(request_retry())
            .load()
            .await;
        // A store with an endpoint of its own is not AWS: its buckets are addressed by path.
        let config = aws_sdk_s3::config::Builder::from(&shared).force_path_style(shared.endpoint_url().is_some()).build();
        Ok(Self::over(Client::from_conf(config), bucket, retention_of(retention_days)?, key))
    }

    /// A store whose bucket and retention are `HEAD_STORE_BUCKET` and `HEAD_STORE_RETENTION_DAYS`, whose credential is the
    /// file `HEAD_STORE_CREDENTIAL_FILE` names. The settings are at hand: the future is ready when made.
    ///
    /// # Errors
    /// `Unconfigured` when a setting is missing or the days are not a number, when `HEAD_STORE_CA_FILE` is set and unreadable,
    /// or when the credential file cannot be read or is not whole; `Unconfigured::Refused` with `connect`'s own refusal when the
    /// store does not connect.
    pub fn from_env(key: VerifyingKey) -> Ready<Result<Self, Unconfigured>> {
        ready(Self::opened(key))
    }

    /// The store `from_env` answers with.
    fn opened(key: VerifyingKey) -> Result<Self, Unconfigured> {
        let settings = crate::s3::settings::HeadStoreSettings::from_environment()?;
        let trust = Trust::from_env()?;
        let credential = HeadCredential::read(settings.credential_file())?;
        let client = credential.client(&trust)?;
        Ok(Self::over(client, settings.bucket().to_owned(), settings.retention(), key))
    }

    /// A store as `from_env` makes it, under the sealer's public key held in the file `HEAD_STORE_SEALER_KEY_FILE` names, its 32
    /// bytes: the store a reader of the heads connects to, which holds the sealer's public key and never its signing key.
    ///
    /// # Errors
    /// `Unset` or `Empty` for the variable; `Unreadable` when its file cannot be read; `NotAKey` with `SealerKeyNotValid` when its
    /// bytes are no key; as `from_env`.
    pub fn read_from_env() -> Ready<Result<Self, Unconfigured>> {
        ready(sealer_key_held().and_then(Self::opened))
    }
}

/// The sealer's public key in the file `HEAD_STORE_SEALER_KEY_FILE` names.
fn sealer_key_held() -> Result<VerifyingKey, Unconfigured> {
    let path = crate::s3::settings::sealer_key_file()?;
    let bytes = std::fs::read(path).map_err(|why| Unconfigured::Unreadable(Setting::SealerKeyFile, why.kind()))?;
    seal::head::sealer_key(&bytes).map_err(|refusal| Unconfigured::NotAKey(Setting::SealerKeyFile, refusal))
}
