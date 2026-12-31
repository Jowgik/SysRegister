//! The reading of a token key's settings, and their writing as the platform wall keeps them.

use super::terms::Terms;
use crate::token::TokenKey;
use base::id::{self, Uuid};
use contract::refusal::Refusal;
use contract::token::{AppUsersBody, TokenKeyBody};
use contract::wire;

impl Terms {
    /// The terms `settings` states for the token key `publishable`.
    ///
    /// # Errors
    /// The abstract unit's refusal of an id; `IssuerDiscoveryNotHttps`.
    pub(super) fn of(settings: AppUsersBody, publishable: Uuid) -> Result<Self, Refusal> {
        let key = TokenKey::of(TokenKeyBody { publishable: publishable.to_string(), origins: settings.origins.clone(), issuers: settings.issuers.clone(), role: settings.role.clone() })?;
        let mut roles = vec![key.role()];
        for role in &settings.more_roles {
            roles.push(id::parse(role)?);
        }
        let (issuer_fact, subject_fact) = (id::parse(&settings.issuer_fact)?, id::parse(&settings.subject_fact)?);
        let token_fact = settings.token_fact.as_deref().map(id::parse).transpose()?;
        Ok(Self { settings, key, issuer_fact, subject_fact, token_fact, roles })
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

#[cfg(test)]
mod tests {
    use super::Terms;
    use base::id;
    use serde_json::json;
    use support::failure::{Failure, same};

    /// Settings the platform wall kept before `tokenFact` was a field read as a token key that keeps no token, settings that name it read
    /// as they were written, and a `tokenFact` that is no id is refused.
    #[test]
    fn compatible_settings_kept_before_the_token_fact_read_as_keeping_no_token() -> Result<(), Failure> {
        let (issuer_fact, subject_fact, token_fact, role) = (id::issue(), id::issue(), id::issue(), id::issue());
        let before = json!({
            "origins": ["https://app.example"],
            "issuers": [{"issuer": "https://issuer.example", "discovery": "https://issuer.example/.well-known/openid-configuration", "audience": "app-client"}],
            "kind": "Customer",
            "issuerFact": issuer_fact.to_string(),
            "subjectFact": subject_fact.to_string(),
            "role": role.to_string(),
            "moreRoles": [],
        });
        let naming = |held: &str| {
            let mut settings = before.clone();
            if let Some(fields) = settings.as_object_mut() {
                let _none = fields.insert(String::from("tokenFact"), json!(held));
            }
            settings.to_string()
        };
        let cases = [("kept before the field", before.to_string(), None), ("naming the fact", naming(&token_fact.to_string()), Some(token_fact))];
        for (what, settings, want) in cases {
            let read = Terms::read(settings.as_bytes(), id::issue()).map_err(|refused| Failure::from(refused).within(what))?;
            let written = read.written().map_err(|refused| Failure::from(refused).within(what))?;
            let again = Terms::read(&written, id::issue()).map_err(|refused| Failure::from(refused).within(what))?;
            same(what, &read.token_fact, &want)?;
            same(what, &again.token_fact, &want)?;
        }
        match Terms::read(naming("no id").as_bytes(), id::issue()) {
            Ok(read) => Err(Failure::missing("refusal of a tokenFact that is no id", &read.token_fact)),
            Err(_refused) => Ok(()),
        }
    }
}
