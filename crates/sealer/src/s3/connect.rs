//! The opening of a store from its settings.

use super::client::https_client;
use super::credential::HeadCredential;
use super::heads::S3Heads;
use super::trust::Trust;
use super::unconfigured::Unconfigured;
use aws_config::BehaviorVersion;
use aws_sdk_s3::Client;
use ed25519_dalek::VerifyingKey;
use seal::refusal::Refusal;
use std::path::Path;
use std::time::Duration;

const SECONDS_A_DAY: u64 = 86_400;

impl S3Heads {
    /// A store over `bucket`, which takes only heads signed by `key`, the sealer's public key, each kept `retention_days`
    /// days, trusting `trust`. Endpoint, region and credentials are the environment's.
    ///
    /// # Errors
    /// `CountBeyondRange` when the retention does not fit a time span; `PublishUnreachable` when the trust store does not build.
    pub async fn connect(key: VerifyingKey, bucket: String, retention_days: u32, trust: &Trust) -> Result<Self, Refusal> {
        let shared = aws_config::defaults(BehaviorVersion::latest()).http_client(https_client(trust)?).load().await;
        // A store with an endpoint of its own is not AWS: its buckets are addressed by path.
        let config = aws_sdk_s3::config::Builder::from(&shared).force_path_style(shared.endpoint_url().is_some()).build();
        let seconds = u64::from(retention_days).checked_mul(SECONDS_A_DAY).ok_or(Refusal::CountBeyondRange)?;
        Ok(Self::over(Client::from_conf(config), bucket, Duration::from_secs(seconds), key))
    }

    /// A store whose bucket and retention are `HEAD_STORE_BUCKET` and `HEAD_STORE_RETENTION_DAYS`, whose credential is the
    /// file `HEAD_STORE_CREDENTIAL_FILE` names.
    ///
    /// # Errors
    /// `Unconfigured` when a setting is missing or the days are not a number, when `HEAD_STORE_CA_FILE` is set and unreadable,
    /// or when the credential file cannot be read or is not whole; `Unconfigured::Refused` with `connect`'s own refusal when the
    /// store does not connect.
    pub async fn from_env(key: VerifyingKey) -> Result<Self, Unconfigured> {
        let bucket = std::env::var("HEAD_STORE_BUCKET").map_err(|_unset| Unconfigured::Bucket)?;
        let days = std::env::var("HEAD_STORE_RETENTION_DAYS").map_err(|_unset| Unconfigured::RetentionDays)?;
        let days: u32 = days.parse().map_err(|_not_a_number| Unconfigured::RetentionDaysNotANumber)?;
        let trust = Trust::from_env()?;
        let path = std::env::var_os("HEAD_STORE_CREDENTIAL_FILE").ok_or(Unconfigured::CredentialFile)?;
        let credential = HeadCredential::read(Path::new(&path))?;
        let client = credential.client(&trust)?;
        let seconds = u64::from(days).checked_mul(SECONDS_A_DAY).ok_or(Unconfigured::Refused(Refusal::CountBeyondRange))?;
        Ok(Self::over(client, bucket, Duration::from_secs(seconds), key))
    }

    /// A store as `from_env` makes it, under the sealer's public key held in the file `HEAD_STORE_SEALER_KEY_FILE` names, its 32
    /// bytes: the store a reader of the heads connects to, which holds the sealer's public key and never its signing key.
    ///
    /// # Errors
    /// `SealerKey` when the variable is not set; `SealerKeyUnreadable` when its file cannot be read; `Unconfigured::Refused` with
    /// `SealerKeyNotValid` when its bytes are no key; as `from_env`.
    pub async fn read_from_env() -> Result<Self, Unconfigured> {
        let path = std::env::var_os("HEAD_STORE_SEALER_KEY_FILE").ok_or(Unconfigured::SealerKey)?;
        let bytes = std::fs::read(path).map_err(|_unreadable| Unconfigured::SealerKeyUnreadable)?;
        Self::from_env(seal::head::sealer_key(&bytes).map_err(Unconfigured::Refused)?).await
    }
}
