//! The names a head-store credential file holds.

use super::settings::Setting;

/// A name of the head-store credential file, one `name=value` a line: the one home of the seven, which the host that writes the file and
/// the engine that reads it both take their names from.
#[derive(Debug, Clone,PartialEq, Eq)]
pub enum CredentialName {
    /// `AWS_ACCESS_KEY_ID`: the key's id.
    AccessKeyId,
    /// `AWS_SECRET_ACCESS_KEY`: the key's secret.
    SecretAccessKey,
    /// `AWS_REGION`: the region the key is used in.
    Region,
    /// `AWS_SESSION_TOKEN`: a temporary key's token.
    SessionToken,
    /// `AWS_ENDPOINT_URL`: the endpoint of a store that is not AWS's.
    Endpoint,
    /// `HEAD_STORE_BUCKET`: the heads' bucket, the name the setting has.
    Bucket,
    /// `AWS_CREDENTIAL_EXPIRATION`: when the key stops working, in Unix seconds.
    Expiration,
}

impl CredentialName {
    /// The name as the file writes it.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::AccessKeyId => "AWS_ACCESS_KEY_ID",
            Self::SecretAccessKey => "AWS_SECRET_ACCESS_KEY",
            Self::Region => "AWS_REGION",
            Self::SessionToken => "AWS_SESSION_TOKEN",
            Self::Endpoint => "AWS_ENDPOINT_URL",
            Self::Bucket => Setting::Bucket.name(),
            Self::Expiration => "AWS_CREDENTIAL_EXPIRATION",
        }
    }

    /// The name the file writes as `text`, none for a text that is no name of it.
    #[must_use]
    pub fn named(text: &str) -> Option<Self> {
        if text == Self::AccessKeyId.name() {
            Some(Self::AccessKeyId)
        } else if text == Self::SecretAccessKey.name() {
            Some(Self::SecretAccessKey)
        } else if text == Self::Region.name() {
            Some(Self::Region)
        } else if text == Self::SessionToken.name() {
            Some(Self::SessionToken)
        } else if text == Self::Endpoint.name() {
            Some(Self::Endpoint)
        } else if text == Self::Bucket.name() {
            Some(Self::Bucket)
        } else if text == Self::Expiration.name() {
            Some(Self::Expiration)
        } else {
            None
        }
    }
}
