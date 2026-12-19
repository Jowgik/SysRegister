//! One issuer a token key trusts.

use contract::refusal::Refusal;
use contract::token::IssuerBody;
use contract::webhook::Address;

/// One issuer a token key trusts. Its discovery address is public https (`webhook::Address`), so no token key has the front read an address
/// inside our own network.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issuer {
    pub(super) issuer: String,
    pub(super) discovery: Address,
    pub(super) audience: String,
}

impl Issuer {
    /// The issuer a body names.
    ///
    /// # Errors
    /// `IssuerDiscoveryNotHttps` for a discovery address that is not public https.
    pub(super) fn of(body: IssuerBody) -> Result<Self, Refusal> {
        let discovery = Address::parse(&body.discovery).map_err(|_not_public_https| Refusal::IssuerDiscoveryNotHttps)?;
        Ok(Self { issuer: body.issuer, discovery, audience: body.audience })
    }

    /// The issuer's `iss`.
    #[must_use]
    pub fn issuer(&self) -> &str {
        &self.issuer
    }

    /// The https address of the issuer's discovery document, from which its key set is read.
    #[must_use]
    pub fn discovery(&self) -> &str {
        self.discovery.as_str()
    }

    /// The same address, as the documents are read from it.
    pub(super) const fn address(&self) -> &Address {
        &self.discovery
    }

    /// The audience the issuer's ID tokens must name.
    #[must_use]
    pub fn audience(&self) -> &str {
        &self.audience
    }
}
