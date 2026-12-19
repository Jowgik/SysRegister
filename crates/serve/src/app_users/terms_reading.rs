//! The reading of a token key's settings, and their writing as the platform wall keeps them.

use super::terms::Terms;
use crate::token::TokenKey;
use base::id::{self, Uuid};
use contract::refusal::Refusal;
use contract::token::{AppUsersBody, IssuerBody, TokenKeyBody};
use contract::wire;

impl Terms {
    /// The terms `settings` states for the token key `publishable`.
    ///
    /// # Errors
    /// The abstract unit's refusal of an id; `IssuerDiscoveryNotHttps`.
    pub(super) fn of(settings: AppUsersBody, publishable: Uuid) -> Result<Self, Refusal> {
        let issuers = settings.issuers.iter().map(|each| IssuerBody { issuer: each.issuer.clone(), discovery: each.discovery.clone(), audience: each.audience.clone() }).collect();
        let key = TokenKey::of(TokenKeyBody { publishable: publishable.to_string(), origins: settings.origins.clone(), issuers, role: settings.role.clone() })?;
        let mut roles = vec![key.role()];
        for role in &settings.more_roles {
            roles.push(id::parse(role)?);
        }
        let (issuer_fact, subject_fact) = (id::parse(&settings.issuer_fact)?, id::parse(&settings.subject_fact)?);
        Ok(Self { settings, key, issuer_fact, subject_fact, roles })
    }

    /// The terms a body or the platform wall's fact holds, in the contract's own form: the one reading of both.
    ///
    /// # Errors
    /// `BodyNotJson`; as `of`.
    pub(crate) fn read(bytes: &[u8], publishable: Uuid) -> Result<Self, Refusal> {
        Self::of(wire::json(bytes)?, publishable)
    }

    /// The settings in the contract's own form, as `read` reads them back.
    ///
    /// # Errors
    /// `BodyNotJson` when they cannot be written.
    pub(crate) fn written(&self) -> Result<Vec<u8>, Refusal> {
        serde_json::to_vec(&self.settings).map_err(|_unwritten| Refusal::BodyNotJson)
    }
}
