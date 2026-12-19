//! What the environment lacks.

use seal::refusal::Refusal;

/// What the environment lacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unconfigured {
    /// `HEAD_STORE_BUCKET` is not set.
    Bucket,
    /// `HEAD_STORE_RETENTION_DAYS` is not set.
    RetentionDays,
    /// `HEAD_STORE_RETENTION_DAYS` is not a whole number of days.
    RetentionDaysNotANumber,
    /// `HEAD_STORE_CA_FILE` is set and its file cannot be read.
    CaFileUnreadable,
    /// `HEAD_STORE_SEALER_KEY_FILE` is not set.
    SealerKey,
    /// `HEAD_STORE_SEALER_KEY_FILE` is set and its file cannot be read.
    SealerKeyUnreadable,
    /// `HEAD_STORE_CREDENTIAL_FILE` is not set.
    CredentialFile,
    /// `HEAD_STORE_CREDENTIAL_FILE` is set and its file cannot be read.
    CredentialFileUnreadable,
    /// The credential file is no `name=value` a line under the names the host program writes, or names one twice.
    CredentialFileMalformed,
    /// The credential file names no `AWS_ACCESS_KEY_ID`.
    AccessKeyId,
    /// The credential file names no `AWS_SECRET_ACCESS_KEY`.
    SecretAccessKey,
    /// The credential file names no `AWS_REGION`.
    Region,
    /// The environment is whole and the store refused to connect, with its own refusal.
    Refused(Refusal),
}
