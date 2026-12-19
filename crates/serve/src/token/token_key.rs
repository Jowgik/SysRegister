//! A token key.

use super::issuer::Issuer;
use base::id::{self, Uuid};
use contract::refusal::Refusal;
use contract::token::TokenKeyBody;

/// A token key: its publishable id, the origins a sign-in may come from, the issuers it trusts and the role a first sign-in joins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenKey {
    pub(super) publishable: Uuid,
    pub(super) origins: Vec<String>,
    pub(super) issuers: Vec<Issuer>,
    pub(super) role: Uuid,
}

impl TokenKey {
    /// The token key a body holds.
    ///
    /// # Errors
    /// The abstract unit's refusal of an id; `IssuerDiscoveryNotHttps`.
    pub fn of(body: TokenKeyBody) -> Result<Self, Refusal> {
        let mut issuers = Vec::new();
        for issuer in body.issuers {
            issuers.push(Issuer::of(issuer)?);
        }
        Ok(Self { publishable: id::parse(&body.publishable)?, origins: body.origins, issuers, role: id::parse(&body.role)? })
    }

    /// The publishable id.
    #[must_use]
    pub const fn publishable(&self) -> Uuid {
        self.publishable
    }

    /// The role (a grant node of the wall) a user's first sign-in joins.
    #[must_use]
    pub const fn role(&self) -> Uuid {
        self.role
    }
}
