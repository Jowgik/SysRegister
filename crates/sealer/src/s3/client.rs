//! The client that reaches a store.

use super::credential::HeadCredential;
use super::request_retry::request_retry;
use super::trust::Trust;
use super::unconfigured::Unconfigured;
use aws_sdk_s3::Client;
use aws_sdk_s3::config::SharedHttpClient;
use aws_smithy_http_client::tls::rustls_provider::CryptoMode;
use aws_smithy_http_client::tls::{Provider, TlsContext};
use seal::refusal::Refusal;

/// An HTTP client that speaks HTTPS over rustls on graviola, trusting `trust`, and plain HTTP to an `http://` endpoint.
///
/// # Errors
/// `TrustStoreNotBuilt` when the trust store does not build.
pub fn https_client(trust: &Trust) -> Result<SharedHttpClient, Refusal> {
    let context = TlsContext::builder().with_trust_store(trust.store()).build().map_err(|_not_built| Refusal::TrustStoreNotBuilt)?;
    Ok(aws_smithy_http_client::Builder::new().tls_provider(Provider::rustls(CryptoMode::Custom(rustls_graviola::default_provider()))).tls_context(context).build_https())
}

impl HeadCredential {
    /// A client over the store at this credential's file, whose session credential is read anew on each SDK credential
    /// refresh; addressed by path when an endpoint of its own names a store that is not AWS.
    pub(super) fn client(self, trust: &Trust) -> Result<Client, Unconfigured> {
        let http = https_client(trust).map_err(Unconfigured::Refused)?;
        let region = aws_sdk_s3::config::Region::new(self.region.clone());
        let endpoint = self.endpoint.clone();
        let mut builder = aws_sdk_s3::config::Builder::new().credentials_provider(self).region(region).http_client(http).retry_config(request_retry());
        if let Some(endpoint) = endpoint.as_deref() {
            builder = builder.endpoint_url(endpoint).force_path_style(true);
        }
        Ok(Client::from_conf(builder.build()))
    }
}
